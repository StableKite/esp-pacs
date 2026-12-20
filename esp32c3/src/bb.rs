#[repr(C)]
#[cfg_attr(feature = "impl-register-debug", derive(Debug))]
#[doc = "Register block"]
pub struct RegisterBlock {
    _reserved0: [u8; 0x54],
    bbpd_ctrl: BBPD_CTRL,
    cca_ctrl: CCA_CTRL,
    cca_a: CCA_A,
    cca_b: CCA_B,
}
impl RegisterBlock {
    #[doc = "0x54 - Baseband control register"]
    #[inline(always)]
    pub const fn bbpd_ctrl(&self) -> &BBPD_CTRL {
        &self.bbpd_ctrl
    }
    #[doc = "0x58 - Channel assessment control"]
    #[inline(always)]
    pub const fn cca_ctrl(&self) -> &CCA_CTRL {
        &self.cca_ctrl
    }
    #[doc = "0x5c - First channel assessment count and status"]
    #[inline(always)]
    pub const fn cca_a(&self) -> &CCA_A {
        &self.cca_a
    }
    #[doc = "0x60 - Second channel assessment count"]
    #[inline(always)]
    pub const fn cca_b(&self) -> &CCA_B {
        &self.cca_b
    }
}
#[doc = "BBPD_CTRL (rw) register accessor: Baseband control register\n\nYou can [`read`](crate::Reg::read) this register and get [`bbpd_ctrl::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`bbpd_ctrl::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@bbpd_ctrl`] module"]
pub type BBPD_CTRL = crate::Reg<bbpd_ctrl::BBPD_CTRL_SPEC>;
#[doc = "Baseband control register"]
pub mod bbpd_ctrl;
#[doc = "CCA_CTRL (rw) register accessor: Channel assessment control\n\nYou can [`read`](crate::Reg::read) this register and get [`cca_ctrl::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cca_ctrl::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cca_ctrl`] module"]
pub type CCA_CTRL = crate::Reg<cca_ctrl::CCA_CTRL_SPEC>;
#[doc = "Channel assessment control"]
pub mod cca_ctrl;
#[doc = "CCA_A (r) register accessor: First channel assessment count and status\n\nYou can [`read`](crate::Reg::read) this register and get [`cca_a::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cca_a`] module"]
pub type CCA_A = crate::Reg<cca_a::CCA_A_SPEC>;
#[doc = "First channel assessment count and status"]
pub mod cca_a;
#[doc = "CCA_B (r) register accessor: Second channel assessment count\n\nYou can [`read`](crate::Reg::read) this register and get [`cca_b::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cca_b`] module"]
pub type CCA_B = crate::Reg<cca_b::CCA_B_SPEC>;
#[doc = "Second channel assessment count"]
pub mod cca_b;
