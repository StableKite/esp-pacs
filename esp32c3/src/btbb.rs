#[repr(C)]
#[cfg_attr(feature = "impl-register-debug", derive(Debug))]
#[doc = "Register block"]
pub struct RegisterBlock {
    _reserved0: [u8; 0x08],
    rx_config: RX_CONFIG,
    _reserved1: [u8; 0x14],
    dpo_a: DPO_A,
    dpo_b: DPO_B,
    dpo_c: DPO_C,
    _reserved4: [u8; 0x0c],
    dpo_d: DPO_D,
    _reserved5: [u8; 0x10],
    link_config: LINK_CONFIG,
    rx_timing: RX_TIMING,
    _reserved7: [u8; 0x10],
    corr_a: CORR_A,
    corr_b: CORR_B,
    _reserved9: [u8; 0x07fc],
    cca_config: CCA_CONFIG,
}
impl RegisterBlock {
    #[doc = "0x08 - Receiver configuration"]
    #[inline(always)]
    pub const fn rx_config(&self) -> &RX_CONFIG {
        &self.rx_config
    }
    #[doc = "0x20 - Bluetooth receive DPO settings"]
    #[inline(always)]
    pub const fn dpo_a(&self) -> &DPO_A {
        &self.dpo_a
    }
    #[doc = "0x24 - Bluetooth receive DPO settings"]
    #[inline(always)]
    pub const fn dpo_b(&self) -> &DPO_B {
        &self.dpo_b
    }
    #[doc = "0x28 - Bluetooth receive DPO settings"]
    #[inline(always)]
    pub const fn dpo_c(&self) -> &DPO_C {
        &self.dpo_c
    }
    #[doc = "0x38 - Bluetooth receive DPO settings"]
    #[inline(always)]
    pub const fn dpo_d(&self) -> &DPO_D {
        &self.dpo_d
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
    #[doc = "0x64 - Bluetooth RX correlation settings A"]
    #[inline(always)]
    pub const fn corr_a(&self) -> &CORR_A {
        &self.corr_a
    }
    #[doc = "0x68 - Bluetooth RX correlation settings B"]
    #[inline(always)]
    pub const fn corr_b(&self) -> &CORR_B {
        &self.corr_b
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
#[doc = "DPO_A (rw) register accessor: Bluetooth receive DPO settings\n\nYou can [`read`](crate::Reg::read) this register and get [`dpo_a::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dpo_a::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dpo_a`] module"]
pub type DPO_A = crate::Reg<dpo_a::DPO_A_SPEC>;
#[doc = "Bluetooth receive DPO settings"]
pub mod dpo_a;
#[doc = "DPO_B (rw) register accessor: Bluetooth receive DPO settings\n\nYou can [`read`](crate::Reg::read) this register and get [`dpo_b::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dpo_b::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dpo_b`] module"]
pub type DPO_B = crate::Reg<dpo_b::DPO_B_SPEC>;
#[doc = "Bluetooth receive DPO settings"]
pub mod dpo_b;
#[doc = "DPO_C (rw) register accessor: Bluetooth receive DPO settings\n\nYou can [`read`](crate::Reg::read) this register and get [`dpo_c::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dpo_c::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dpo_c`] module"]
pub type DPO_C = crate::Reg<dpo_c::DPO_C_SPEC>;
#[doc = "Bluetooth receive DPO settings"]
pub mod dpo_c;
#[doc = "DPO_D (rw) register accessor: Bluetooth receive DPO settings\n\nYou can [`read`](crate::Reg::read) this register and get [`dpo_d::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dpo_d::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dpo_d`] module"]
pub type DPO_D = crate::Reg<dpo_d::DPO_D_SPEC>;
#[doc = "Bluetooth receive DPO settings"]
pub mod dpo_d;
#[doc = "LINK_CONFIG (rw) register accessor: Bluetooth link configuration\n\nYou can [`read`](crate::Reg::read) this register and get [`link_config::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`link_config::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@link_config`] module"]
pub type LINK_CONFIG = crate::Reg<link_config::LINK_CONFIG_SPEC>;
#[doc = "Bluetooth link configuration"]
pub mod link_config;
#[doc = "RX_TIMING (rw) register accessor: Receiver timing configuration\n\nYou can [`read`](crate::Reg::read) this register and get [`rx_timing::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rx_timing::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rx_timing`] module"]
pub type RX_TIMING = crate::Reg<rx_timing::RX_TIMING_SPEC>;
#[doc = "Receiver timing configuration"]
pub mod rx_timing;
#[doc = "CORR_A (rw) register accessor: Bluetooth RX correlation settings A\n\nYou can [`read`](crate::Reg::read) this register and get [`corr_a::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`corr_a::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@corr_a`] module"]
pub type CORR_A = crate::Reg<corr_a::CORR_A_SPEC>;
#[doc = "Bluetooth RX correlation settings A"]
pub mod corr_a;
#[doc = "CORR_B (rw) register accessor: Bluetooth RX correlation settings B\n\nYou can [`read`](crate::Reg::read) this register and get [`corr_b::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`corr_b::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@corr_b`] module"]
pub type CORR_B = crate::Reg<corr_b::CORR_B_SPEC>;
#[doc = "Bluetooth RX correlation settings B"]
pub mod corr_b;
#[doc = "CCA_CONFIG (rw) register accessor: Bluetooth clear channel assessment\n\nYou can [`read`](crate::Reg::read) this register and get [`cca_config::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cca_config::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cca_config`] module"]
pub type CCA_CONFIG = crate::Reg<cca_config::CCA_CONFIG_SPEC>;
#[doc = "Bluetooth clear channel assessment"]
pub mod cca_config;
