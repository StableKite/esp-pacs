#[repr(C)]
#[cfg_attr(feature = "impl-register-debug", derive(Debug))]
#[doc = "Register block"]
pub struct RegisterBlock {
    _reserved0: [u8; 0x24],
    rx_desc: RX_DESC,
    _reserved1: [u8; 0x01e8],
    rx_desc_base: RX_DESC_BASE,
    _reserved2: [u8; 0x38],
    rx_buf_base: [RX_BUF_BASE; 9],
    _reserved3: [u8; 0x54],
    em_active: EM_ACTIVE,
    _reserved4: [u8; 0x08],
    rx_update: RX_UPDATE,
}
impl RegisterBlock {
    #[doc = "0x24 - Current receive descriptor"]
    #[inline(always)]
    pub const fn rx_desc(&self) -> &RX_DESC {
        &self.rx_desc
    }
    #[doc = "0x210 - Receive descriptor exchange memory mapping"]
    #[inline(always)]
    pub const fn rx_desc_base(&self) -> &RX_DESC_BASE {
        &self.rx_desc_base
    }
    #[doc = "0x24c..0x270 - Receive buffer exchange memory mapping"]
    #[inline(always)]
    pub const fn rx_buf_base(&self, n: usize) -> &RX_BUF_BASE {
        &self.rx_buf_base[n]
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x24c..0x270 - Receive buffer exchange memory mapping"]
    #[inline(always)]
    pub fn rx_buf_base_iter(&self) -> impl Iterator<Item = &RX_BUF_BASE> {
        self.rx_buf_base.iter()
    }
    #[doc = "0x2c4 - Exchange memory mapping enables"]
    #[inline(always)]
    pub const fn em_active(&self) -> &EM_ACTIVE {
        &self.em_active
    }
    #[doc = "0x2d0 - Receive descriptor update"]
    #[inline(always)]
    pub const fn rx_update(&self) -> &RX_UPDATE {
        &self.rx_update
    }
}
#[doc = "RX_DESC (rw) register accessor: Current receive descriptor\n\nYou can [`read`](crate::Reg::read) this register and get [`rx_desc::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rx_desc::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rx_desc`] module"]
pub type RX_DESC = crate::Reg<rx_desc::RX_DESC_SPEC>;
#[doc = "Current receive descriptor"]
pub mod rx_desc;
#[doc = "RX_DESC_BASE (rw) register accessor: Receive descriptor exchange memory mapping\n\nYou can [`read`](crate::Reg::read) this register and get [`rx_desc_base::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rx_desc_base::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rx_desc_base`] module"]
pub type RX_DESC_BASE = crate::Reg<rx_desc_base::RX_DESC_BASE_SPEC>;
#[doc = "Receive descriptor exchange memory mapping"]
pub mod rx_desc_base;
#[doc = "RX_BUF_BASE (rw) register accessor: Receive buffer exchange memory mapping\n\nYou can [`read`](crate::Reg::read) this register and get [`rx_buf_base::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rx_buf_base::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rx_buf_base`] module"]
pub type RX_BUF_BASE = crate::Reg<rx_buf_base::RX_BUF_BASE_SPEC>;
#[doc = "Receive buffer exchange memory mapping"]
pub mod rx_buf_base;
#[doc = "EM_ACTIVE (rw) register accessor: Exchange memory mapping enables\n\nYou can [`read`](crate::Reg::read) this register and get [`em_active::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`em_active::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@em_active`] module"]
pub type EM_ACTIVE = crate::Reg<em_active::EM_ACTIVE_SPEC>;
#[doc = "Exchange memory mapping enables"]
pub mod em_active;
#[doc = "RX_UPDATE (r) register accessor: Receive descriptor update\n\nYou can [`read`](crate::Reg::read) this register and get [`rx_update::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rx_update`] module"]
pub type RX_UPDATE = crate::Reg<rx_update::RX_UPDATE_SPEC>;
#[doc = "Receive descriptor update"]
pub mod rx_update;
