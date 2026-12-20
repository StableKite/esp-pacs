#[repr(C)]
#[cfg_attr(feature = "impl-register-debug", derive(Debug))]
#[doc = "Register block"]
pub struct RegisterBlock {
    _reserved0: [u8; 0x48],
    pwdet_ctrl: PWDET_CTRL,
    _reserved1: [u8; 0x44],
    gen_ctrl: GEN_CTRL,
    _reserved2: [u8; 0x7b],
    pa_ctrl: PA_CTRL,
    rf_gate: RF_GATE,
}
impl RegisterBlock {
    #[doc = "0x48 - Power detector control"]
    #[inline(always)]
    pub const fn pwdet_ctrl(&self) -> &PWDET_CTRL {
        &self.pwdet_ctrl
    }
    #[doc = "0x90 - FE General Control Register"]
    #[inline(always)]
    pub const fn gen_ctrl(&self) -> &GEN_CTRL {
        &self.gen_ctrl
    }
    #[doc = "0x10c - Power amplifier path controls"]
    #[inline(always)]
    pub const fn pa_ctrl(&self) -> &PA_CTRL {
        &self.pa_ctrl
    }
    #[doc = "0x110 - RF front end overrides"]
    #[inline(always)]
    pub const fn rf_gate(&self) -> &RF_GATE {
        &self.rf_gate
    }
}
#[doc = "PWDET_CTRL (rw) register accessor: Power detector control\n\nYou can [`read`](crate::Reg::read) this register and get [`pwdet_ctrl::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pwdet_ctrl::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pwdet_ctrl`] module"]
pub type PWDET_CTRL = crate::Reg<pwdet_ctrl::PWDET_CTRL_SPEC>;
#[doc = "Power detector control"]
pub mod pwdet_ctrl;
#[doc = "GEN_CTRL (rw) register accessor: FE General Control Register\n\nYou can [`read`](crate::Reg::read) this register and get [`gen_ctrl::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gen_ctrl::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gen_ctrl`] module"]
pub type GEN_CTRL = crate::Reg<gen_ctrl::GEN_CTRL_SPEC>;
#[doc = "FE General Control Register"]
pub mod gen_ctrl;
#[doc = "PA_CTRL (rw) register accessor: Power amplifier path controls\n\nYou can [`read`](crate::Reg::read) this register and get [`pa_ctrl::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pa_ctrl::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pa_ctrl`] module"]
pub type PA_CTRL = crate::Reg<pa_ctrl::PA_CTRL_SPEC>;
#[doc = "Power amplifier path controls"]
pub mod pa_ctrl;
#[doc = "RF_GATE (rw) register accessor: RF front end overrides\n\nYou can [`read`](crate::Reg::read) this register and get [`rf_gate::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rf_gate::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rf_gate`] module"]
pub type RF_GATE = crate::Reg<rf_gate::RF_GATE_SPEC>;
#[doc = "RF front end overrides"]
pub mod rf_gate;
