#[repr(C)]
#[cfg_attr(feature = "impl-register-debug", derive(Debug))]
#[doc = "Register block"]
pub struct RegisterBlock {
    _reserved0: [u8; 0x08],
    rx_config: RX_CONFIG,
    _reserved1: [u8; 0x40],
    link_config: LINK_CONFIG,
    rx_timing: RX_TIMING,
    _reserved3: [u8; 0x0814],
    cca_config: CCA_CONFIG,
}
impl RegisterBlock {
    #[doc = "0x08 - Receiver configuration"]
    #[inline(always)]
    pub const fn rx_config(&self) -> &RX_CONFIG {
        &self.rx_config
    }
    #[doc = "0x4c - Bluetooth link configuration"]
    #[inline(always)]
    pub const fn link_config(&self) -> &LINK_CONFIG {
        &self.link_config
    }
    #[doc = "0x50 - Receiver timing configuration"]
    #[inline(always)]
    pub const fn rx_timing(&self) -> &RX_TIMING {
        &self.rx_timing
    }
    #[doc = "0x868 - Bluetooth clear channel assessment"]
    #[inline(always)]
    pub const fn cca_config(&self) -> &CCA_CONFIG {
        &self.cca_config
    }
}
#[doc = "RX_CONFIG (rw) register accessor: Receiver configuration\n\nYou can [`read`](crate::Reg::read) this register and get [`rx_config::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rx_config::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rx_config`] module"]
pub type RX_CONFIG = crate::Reg<rx_config::RX_CONFIG_SPEC>;
#[doc = "Receiver configuration"]
pub mod rx_config;
#[doc = "LINK_CONFIG (rw) register accessor: Bluetooth link configuration\n\nYou can [`read`](crate::Reg::read) this register and get [`link_config::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`link_config::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@link_config`] module"]
pub type LINK_CONFIG = crate::Reg<link_config::LINK_CONFIG_SPEC>;
#[doc = "Bluetooth link configuration"]
pub mod link_config;
#[doc = "RX_TIMING (rw) register accessor: Receiver timing configuration\n\nYou can [`read`](crate::Reg::read) this register and get [`rx_timing::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rx_timing::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rx_timing`] module"]
pub type RX_TIMING = crate::Reg<rx_timing::RX_TIMING_SPEC>;
#[doc = "Receiver timing configuration"]
pub mod rx_timing;
#[doc = "CCA_CONFIG (rw) register accessor: Bluetooth clear channel assessment\n\nYou can [`read`](crate::Reg::read) this register and get [`cca_config::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cca_config::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cca_config`] module"]
pub type CCA_CONFIG = crate::Reg<cca_config::CCA_CONFIG_SPEC>;
#[doc = "Bluetooth clear channel assessment"]
pub mod cca_config;
