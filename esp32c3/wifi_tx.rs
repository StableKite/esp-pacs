//! One non-aggregated transmit descriptor in ESP32-C3 internal RAM.
//! The buffer is part of the descriptor allocation. A register writer
//! cannot be given a raw address or a pointer to a stack allocation.
#![forbid(unsafe_code)]

use crate::wifi::{
    duration, plcp1, plcp2,
    tx_slot_config::{config, plcp0},
};
use core::sync::atomic::{fence, AtomicU32, Ordering};

const BASE: usize = 0x3fc8_0000;
const END: usize = 0x3fce_0000;
const GUARD: u32 = 0x5c71_f94b;
const CAPACITY: usize = 1540;

/// Basic rates for a legacy 20 MHz link.
#[derive(Clone, Copy)]
pub enum BasicRate {
    Dsss1,
    Ofdm6,
}

impl BasicRate {
    fn code(self) -> u8 {
        match self {
            Self::Dsss1 => 0,
            Self::Ofdm6 => 11,
        }
    }
}

/// Non-HT rate from the Espressif PHY rate table for a 20 MHz link.
#[derive(Clone, Copy)]
pub struct LegacyRate(u8);

impl LegacyRate {
    /// Code 4 is reserved. Short preambles start at 2 Mbps.
    pub const fn from_code(code: u8) -> Option<Self> {
        match code {
            0..=3 | 5..=15 => Some(Self(code)),
            _ => None,
        }
    }
}

#[repr(C, align(16))]
pub struct Slot {
    flags: AtomicU32,
    data: AtomicU32,
    next: AtomicU32,
    first_guard: AtomicU32,
    bytes: [AtomicU32; CAPACITY / 4],
    last_guard: AtomicU32,
}

impl Slot {
    pub const fn new(bytes: [AtomicU32; CAPACITY / 4]) -> Self {
        Self {
            flags: AtomicU32::new(0),
            data: AtomicU32::new(0),
            next: AtomicU32::new(0),
            first_guard: AtomicU32::new(0),
            bytes,
            last_guard: AtomicU32::new(0),
        }
    }

    /// The caller must own an idle slot. Reserve and clear four bytes
    /// after the MPDU for the FCS, including across word boundaries.
    pub fn prepare(&'static self, mpdu: &[u8]) -> bool {
        if !(24..=CAPACITY - 4).contains(&mpdu.len()) || !self.in_ram() {
            return false;
        }
        let n = (mpdu.len() + 4) as u32;
        self.flags.store(0, Ordering::Release);
        self.data
            .store(self.bytes.as_ptr() as u32, Ordering::Relaxed);
        self.next.store(0, Ordering::Relaxed);
        self.first_guard.store(GUARD, Ordering::Relaxed);
        self.last_guard.store(GUARD, Ordering::Relaxed);
        let words = mpdu.chunks_exact(4);
        let tail = words.remainder();
        for (dst, src) in self.bytes.iter().zip(words) {
            let word = [src[0], src[1], src[2], src[3]];
            dst.store(u32::from_le_bytes(word), Ordering::Relaxed);
        }
        if !tail.is_empty() {
            let mut word = [0; 4];
            word[..tail.len()].copy_from_slice(tail);
            self.bytes[mpdu.len() / 4].store(u32::from_le_bytes(word), Ordering::Relaxed);
        }
        self.bytes[mpdu.len().div_ceil(4)].store(0, Ordering::Relaxed);
        self.flags
            .store(0xc000_0000 | n << 12 | n, Ordering::Release);
        fence(Ordering::SeqCst);
        true
    }

    /// Reuse a completed non-aggregated QoS data frame. The queue must be
    /// stopped and the previous completion acknowledged before this call.
    /// The frame length, response policy and sequence control must match.
    pub fn retry(&'static self, len: usize, sequence_control: u16) -> bool {
        if self.length().map(|n| n as usize - 4) != Some(len)
            || len < 26
            || self.bytes[5].load(Ordering::Acquire) >> 16 != u32::from(sequence_control)
            || self.bytes[6].load(Ordering::Acquire) & 0x60 != 0
        {
            return false;
        }
        let first = self.bytes[0].load(Ordering::Acquire);
        if first & 0xffff != 0x0188 {
            return false;
        }
        self.bytes[0].store(first | (1 << 11), Ordering::Release);
        fence(Ordering::SeqCst);
        true
    }

    fn in_ram(&self) -> bool {
        (BASE..=END - core::mem::size_of::<Self>()).contains(&(self as *const Self as usize))
    }

    pub fn descriptor(&self) -> [u32; 3] {
        [&self.flags, &self.data, &self.next].map(|v| v.load(Ordering::Acquire))
    }

    pub fn word(&self, index: usize) -> Option<u32> {
        self.bytes.get(index).map(|w| w.load(Ordering::Acquire))
    }

    pub fn guards_intact(&self) -> bool {
        self.first_guard.load(Ordering::Acquire) == GUARD
            && self.last_guard.load(Ordering::Acquire) == GUARD
    }

    fn length(&self) -> Option<u32> {
        let [flags, data, next] = self.descriptor();
        let n = flags & 0xfff;
        (self.in_ram()
            && self.guards_intact()
            && data == self.bytes.as_ptr() as u32
            && next == 0
            && (28..=CAPACITY as u32).contains(&n)
            && flags == 0xc000_0000 | n << 12 | n)
            .then_some(n)
    }

    /// Clear the buffer only after the hardware has been stopped.
    pub fn clear(&self) {
        self.flags.store(0, Ordering::Release);
        for word in &self.bytes {
            word.store(0, Ordering::Relaxed);
        }
        fence(Ordering::SeqCst);
    }
}

impl plcp0::W {
    /// Select only the two legacy TX options, without changing the address,
    /// response policy or queue state.
    pub fn legacy_options(&mut self, bit21: bool, bit22: bool) -> &mut Self {
        self.bits =
            (self.bits & !0x0060_0000) | (u32::from(bit21) << 21) | (u32::from(bit22) << 22);
        self
    }

    /// Bind an idle queue. Neither valid nor enabled is set here.
    /// A rejected descriptor leaves the register cleared.
    pub fn frame(&mut self, slot: &'static Slot, ack: bool) -> &mut Self {
        self.bits = 0;
        if slot.length().is_some() {
            fence(Ordering::SeqCst);
            self.bits = (slot as *const Slot as u32 & 0x000f_ffff) | (u32::from(ack) << 24);
        }
        self
    }
}

impl plcp1::W {
    /// Legacy rate, interface zero, no encryption.
    pub fn legacy(&mut self, slot: &'static Slot, rate: BasicRate) -> &mut Self {
        self.legacy_data(slot, LegacyRate(rate.code()))
    }

    /// Set a data rate independently of the expected basic response rate.
    pub fn legacy_data(&mut self, slot: &'static Slot, rate: LegacyRate) -> &mut Self {
        self.bits = slot.length().map_or(0, |n| n | (u32::from(rate.0) << 12));
        self
    }
}

impl plcp2::W {
    /// Select interface zero and set the expected response rate.
    pub fn response(&mut self, rate: BasicRate) -> &mut Self {
        self.legacy_response(LegacyRate(rate.code()))
    }

    /// Set the response rate without changing the data rate in PLCP1.
    pub fn legacy_response(&mut self, rate: LegacyRate) -> &mut Self {
        self.bits = (self.bits & !0x3000_3fc0) | 0x0040_0020 | (u32::from(rate.0) << 6);
        self
    }
}

impl config::W {
    /// Leave the register unchanged if any field would overflow.
    pub fn access(&mut self, timeout: u16, backoff: u16, aifsn: u8) -> &mut Self {
        if timeout <= 4095 && backoff <= 1023 && aifsn <= 15 {
            self.bits = (self.bits & !0x0f3f_ffff)
                | u32::from(timeout)
                | (u32::from(backoff) << 12)
                | (u32::from(aifsn) << 24);
        }
        self
    }
}

impl duration::W {
    pub fn reservation(&mut self, us: u16) -> &mut Self {
        self.bits = u32::from(us) * 0x0001_0001;
        self
    }
}
