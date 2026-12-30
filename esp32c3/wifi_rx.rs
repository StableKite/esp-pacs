//! A Wi-Fi RX list can refer only to static slots in C3 data RAM.
//! No address from the caller is written to a DMA register.
#![forbid(unsafe_code)]

use core::sync::atomic::{fence, AtomicU32, Ordering};

use crate::wifi::{rx_dma_end, rx_dma_list::rx_descr_base, rx_dma_region, rx_dma_start};

const BASE: usize = 0x3fc8_0000;
const END: usize = 0x3fce_0000;
const LIMIT: u32 = 4092;
const GUARD: u32 = 0x57c3_a56c;

/// Known initial word for post-stop comparisons, including zero writes.
pub const PROBE_WORD: u32 = 0xa53c_d268;

/// Fixed lengths for receive tests. All fit in the static page and leave
/// the final guard outside the usable range.
#[derive(Clone, Copy)]
pub enum RxLength {
    /// Capacity 4092, length 0.
    Empty,
    /// Capacity and initial length 4092.
    Full,
    /// Capacity and initial length 2212.
    Compact,
}

/// One descriptor and its private receive buffer. Keep the last word as a
/// guard.
#[repr(C, align(16))]
pub struct Slot {
    flags: AtomicU32,
    data: AtomicU32,
    next: AtomicU32,
    guard: AtomicU32,
    page: [AtomicU32; 1024],
}

impl Slot {
    /// Move storage into the slot. The descriptor cannot outlive its buffer.
    pub const fn new(page: [AtomicU32; 1024]) -> Self {
        Self {
            flags: AtomicU32::new(0),
            data: AtomicU32::new(0),
            next: AtomicU32::new(0),
            guard: AtomicU32::new(0),
            page,
        }
    }

    /// The caller can inspect the descriptor but cannot change its pointers.
    pub fn descriptor(&self) -> [u32; 3] {
        [&self.flags, &self.data, &self.next].map(|v| v.load(Ordering::Acquire))
    }

    /// Inspect a word after RX has stopped or DMA has passed the slot.
    pub fn word(&self, index: usize) -> Option<u32> {
        self.page[..1023]
            .get(index)
            .map(|w| w.load(Ordering::Acquire))
    }

    /// Clear the payload after the receiver has stopped. Leave both guards
    /// and all descriptor fields untouched.
    pub fn clear_payload(&self) {
        for word in &self.page[..1023] {
            word.store(0, Ordering::Relaxed);
        }
        fence(Ordering::Release);
    }

    pub fn guards_intact(&self) -> bool {
        self.guard.load(Ordering::Acquire) == GUARD
            && self.page[1023].load(Ordering::Acquire) == GUARD
    }

    fn in_ram(&self) -> bool {
        (BASE..=END - core::mem::size_of::<Self>()).contains(&(self as *const Self as usize))
            && self.data.load(Ordering::Acquire) == self.page.as_ptr() as u32
            && self.guards_intact()
            && self.page[553].load(Ordering::Acquire) == PROBE_WORD
    }

    /// Recycle an inactive compact descriptor onto a terminated list.
    /// The caller must first observe DMA progress beyond this slot. A
    /// valid static successor and a null tail are required. No page data
    /// is copied. Invalidate the RX status before publishing the link.
    pub fn append_compact(&'static self, successor: &'static Self, tail: &'static Self) -> bool {
        if core::ptr::eq(self, tail)
            || core::ptr::eq(self, successor)
            || !self.in_ram()
            || !successor.in_ram()
            || !tail.in_ram()
            || self.next.load(Ordering::Acquire) != successor as *const Self as u32
            || tail.next.load(Ordering::Acquire) != 0
        {
            return false;
        }
        let flags = self.flags.load(Ordering::Acquire);
        let len = (flags >> 12) & 0xfff;
        if flags & 0xff00_0fff != 0xc000_08a4 || len > 2212 || len == 0 || len & 3 != 0 {
            return false;
        }
        self.next.store(0, Ordering::Relaxed);
        self.page[11].store(u32::MAX, Ordering::Relaxed);
        self.flags.store(0x808a_48a4, Ordering::Release);
        fence(Ordering::SeqCst);
        tail.next
            .store(self as *const Self as u32, Ordering::Release);
        fence(Ordering::SeqCst);
        true
    }

    fn prepare(&self, next: u32, probe: Option<RxLength>) {
        self.guard.store(GUARD, Ordering::Relaxed);
        self.page[1023].store(GUARD, Ordering::Relaxed);
        self.data
            .store(self.page.as_ptr() as u32, Ordering::Relaxed);
        self.next.store(next, Ordering::Relaxed);
        if probe.is_some() {
            for word in &self.page[..1023] {
                word.store(PROBE_WORD, Ordering::Relaxed);
            }
        }
        let fields = match probe {
            None | Some(RxLength::Empty) => LIMIT,
            Some(RxLength::Full) => LIMIT | (LIMIT << 12),
            Some(RxLength::Compact) => 2212 | (2212 << 12),
        };
        self.flags.store((1 << 31) | fields, Ordering::Release);
    }
}

impl rx_descr_base::W {
    /// With RX stopped, prepare a null-terminated list, then publish its head.
    /// A rejected list leaves a zero base. No buffer is borrowed from the
    /// stack.
    pub fn slots(&mut self, list: &'static [Slot]) -> &mut Self {
        self.publish(list, None)
    }

    /// With RX stopped, fill each page with PROBE_WORD before handing the
    /// descriptor to DMA. The caller must check the unused suffix after
    /// stopping RX when using a shorter length.
    pub fn measured_slots(&mut self, list: &'static [Slot], length: RxLength) -> &mut Self {
        self.publish(list, Some(length))
    }

    /// Resume at a prepared compact tail only if DMA has exhausted the
    /// preceding list. A failed check leaves the base unchanged.
    pub fn resume_compact(&mut self, slot: &'static Slot) -> &mut Self {
        if slot.in_ram()
            && slot.flags.load(Ordering::Acquire) == 0x808a_48a4
            && slot.next.load(Ordering::Acquire) == 0
        {
            fence(Ordering::SeqCst);
            self.bits = slot as *const Slot as u32;
        }
        self
    }

    fn publish(&mut self, list: &'static [Slot], probe: Option<RxLength>) -> &mut Self {
        self.bits = 0;
        let base = list.as_ptr() as usize;
        if list.is_empty()
            || !(BASE..END).contains(&base)
            || core::mem::size_of_val(list) > END - base
        {
            return self;
        }
        let mut next = 0;
        for slot in list.iter().rev() {
            slot.prepare(next, probe);
            next = slot as *const Slot as u32;
        }
        fence(Ordering::SeqCst);
        self.bits = next;
        self
    }
}

macro_rules! window {
    ($register:ident, $mask:expr, $value:expr) => {
        impl $register::W {
            /// Select the C3 DRAM window while preserving the other fields.
            pub fn dram(&mut self) -> &mut Self {
                self.bits = (self.bits & !$mask) | ($value & $mask);
                self
            }

            /// Restore the field from a prior read of the same register.
            pub fn restore(&mut self, saved: &$register::R) -> &mut Self {
                self.bits = (self.bits & !$mask) | (saved.bits() & $mask);
                self
            }
        }
    };
}

window!(rx_dma_region, 0xfff0_0000, BASE as u32);
window!(rx_dma_start, 0x000f_ffff, BASE as u32);
window!(rx_dma_end, 0x000f_ffff, END as u32);

impl crate::nrx::rx_setup::W {
    /// Apply the C3 Wi-Fi receive setting while RX is gated.
    pub fn wifi(&mut self) -> &mut Self {
        self.bits = 0x1704_33af;
        self
    }

    /// Restore the value from a prior read of this register.
    pub fn restore(&mut self, saved: &crate::nrx::rx_setup::R) -> &mut Self {
        self.bits = saved.bits();
        self
    }
}

/// A nonzero individual Wi-Fi address, in frame byte order.
#[derive(Clone, Copy)]
pub struct IndividualAddress {
    low: u32,
    high: u16,
}

impl IndividualAddress {
    /// Reject group addresses (including broadcast) and the all-zero address.
    pub fn new(bytes: [u8; 6]) -> Option<Self> {
        if bytes[0] & 1 != 0 || bytes == [0; 6] {
            return None;
        }
        let [a, b, c, d, e, f] = bytes;
        Some(Self {
            low: u32::from_le_bytes([a, b, c, d]),
            high: u16::from_le_bytes([e, f]),
        })
    }
}

// Program both halves with the filter disabled. Enable the exact mask last.
impl crate::wifi::filter_bank::addr_low::W {
    /// First four octets, with the first in bits 0..7.
    pub fn individual(&mut self, address: IndividualAddress) -> &mut Self {
        self.bits = address.low;
        self
    }

    pub fn broadcast(&mut self) -> &mut Self {
        self.bits = u32::MAX;
        self
    }
}

impl crate::wifi::filter_bank::addr_high::W {
    /// Last two octets. Preserve the upper half on a read-modify-write.
    pub fn individual(&mut self, address: IndividualAddress) -> &mut Self {
        self.bits = (self.bits & 0xffff_0000) | u32::from(address.high);
        self
    }

    pub fn broadcast(&mut self) -> &mut Self {
        self.bits = 0xffff;
        self
    }
}

impl crate::wifi::filter_bank::mask_low::W {
    pub fn exact(&mut self) -> &mut Self {
        self.bits = u32::MAX;
        self
    }
}

impl crate::wifi::filter_bank::mask_high::W {
    pub fn exact_disabled(&mut self) -> &mut Self {
        self.bits = 0xffff;
        self
    }
}

#[cfg(test)]
#[test]
fn individual_address_octets() {
    assert!(IndividualAddress::new([0; 6]).is_none());
    assert!(IndividualAddress::new([0xff; 6]).is_none());
    for i in 0..6 {
        for byte in 0..=u8::MAX {
            let mut raw = [2, 1, 2, 3, 4, 5];
            raw[i] = byte;
            let result = IndividualAddress::new(raw);
            assert_eq!(result.is_some(), raw[0] & 1 == 0);
            if let Some(address) = result {
                let [a, b, c, d] = address.low.to_le_bytes();
                let [e, f] = address.high.to_le_bytes();
                assert_eq!([a, b, c, d, e, f], raw);
            }
        }
    }
}
