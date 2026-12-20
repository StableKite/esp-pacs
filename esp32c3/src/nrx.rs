#[repr(C)]
#[cfg_attr(feature = "impl-register-debug", derive(Debug))]
#[doc = "Register block"]
pub struct RegisterBlock {
    _reserved0: [u8; 0x48],
    rx_setup: RX_SETUP,
    _reserved1: [u8; 0x88],
    nrxpd_ctrl: NRXPD_CTRL,
}
impl RegisterBlock {
    #[doc = "0x48 - Baseband receive configuration"]
    #[inline(always)]
    pub const fn rx_setup(&self) -> &RX_SETUP {
        &self.rx_setup
    }
    #[doc = "0xd4 - NRX Power Down Control Register"]
    #[inline(always)]
    pub const fn nrxpd_ctrl(&self) -> &NRXPD_CTRL {
        &self.nrxpd_ctrl
    }
}
#[doc = "RX_SETUP (rw) register accessor: Baseband receive configuration\n\nYou can [`read`](crate::Reg::read) this register and get [`rx_setup::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rx_setup::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rx_setup`] module"]
pub type RX_SETUP = crate::Reg<rx_setup::RX_SETUP_SPEC>;
#[doc = "Baseband receive configuration"]
pub mod rx_setup;
#[doc = "NRXPD_CTRL (rw) register accessor: NRX Power Down Control Register\n\nYou can [`read`](crate::Reg::read) this register and get [`nrxpd_ctrl::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`nrxpd_ctrl::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@nrxpd_ctrl`] module"]
pub type NRXPD_CTRL = crate::Reg<nrxpd_ctrl::NRXPD_CTRL_SPEC>;
#[doc = "NRX Power Down Control Register"]
pub mod nrxpd_ctrl;
