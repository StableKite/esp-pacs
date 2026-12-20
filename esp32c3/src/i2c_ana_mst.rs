#[repr(C)]
#[cfg_attr(feature = "impl-register-debug", derive(Debug))]
#[doc = "Register block"]
pub struct RegisterBlock {
    i2c_ctrl: [I2C_CTRL; 2],
    _reserved1: [u8; 0x38],
    ana_conf0: ANA_CONF0,
    ana_config: ANA_CONFIG,
    ana_config2: ANA_CONFIG2,
    _reserved4: [u8; 0x04],
    sar_ctrl: SAR_CTRL,
    sar_timing: SAR_TIMING,
    sar_wait: SAR_WAIT,
    sar_pattern: SAR_PATTERN,
    sar_mux: SAR_MUX,
    _reserved9: [u8; 0x1c],
    sar_result: [SAR_RESULT; 8],
}
impl RegisterBlock {
    #[doc = "0x00..0x08 - Analog I2C master command and status"]
    #[inline(always)]
    pub const fn i2c_ctrl(&self, n: usize) -> &I2C_CTRL {
        &self.i2c_ctrl[n]
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x00..0x08 - Analog I2C master command and status"]
    #[inline(always)]
    pub fn i2c_ctrl_iter(&self) -> impl Iterator<Item = &I2C_CTRL> {
        self.i2c_ctrl.iter()
    }
    #[doc = "0x40 - ANA_CONF0 register"]
    #[inline(always)]
    pub const fn ana_conf0(&self) -> &ANA_CONF0 {
        &self.ana_conf0
    }
    #[doc = "0x44 - ANA_CONFIG register"]
    #[inline(always)]
    pub const fn ana_config(&self) -> &ANA_CONFIG {
        &self.ana_config
    }
    #[doc = "0x48 - ANA_CONFIG2 register"]
    #[inline(always)]
    pub const fn ana_config2(&self) -> &ANA_CONFIG2 {
        &self.ana_config2
    }
    #[doc = "0x50 - Modem SAR conversion control and status"]
    #[inline(always)]
    pub const fn sar_ctrl(&self) -> &SAR_CTRL {
        &self.sar_ctrl
    }
    #[doc = "0x54 - Modem SAR timing"]
    #[inline(always)]
    pub const fn sar_timing(&self) -> &SAR_TIMING {
        &self.sar_timing
    }
    #[doc = "0x58 - Modem SAR settling parameters"]
    #[inline(always)]
    pub const fn sar_wait(&self) -> &SAR_WAIT {
        &self.sar_wait
    }
    #[doc = "0x5c - Modem SAR sequence and software control"]
    #[inline(always)]
    pub const fn sar_pattern(&self) -> &SAR_PATTERN {
        &self.sar_pattern
    }
    #[doc = "0x60 - Modem SAR input selection"]
    #[inline(always)]
    pub const fn sar_mux(&self) -> &SAR_MUX {
        &self.sar_mux
    }
    #[doc = "0x80..0xa0 - Modem SAR conversion samples"]
    #[inline(always)]
    pub const fn sar_result(&self, n: usize) -> &SAR_RESULT {
        &self.sar_result[n]
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x80..0xa0 - Modem SAR conversion samples"]
    #[inline(always)]
    pub fn sar_result_iter(&self) -> impl Iterator<Item = &SAR_RESULT> {
        self.sar_result.iter()
    }
}
#[doc = "I2C_CTRL (rw) register accessor: Analog I2C master command and status\n\nYou can [`read`](crate::Reg::read) this register and get [`i2c_ctrl::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`i2c_ctrl::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@i2c_ctrl`] module"]
pub type I2C_CTRL = crate::Reg<i2c_ctrl::I2C_CTRL_SPEC>;
#[doc = "Analog I2C master command and status"]
pub mod i2c_ctrl;
#[doc = "ANA_CONF0 (rw) register accessor: ANA_CONF0 register\n\nYou can [`read`](crate::Reg::read) this register and get [`ana_conf0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ana_conf0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ana_conf0`] module"]
pub type ANA_CONF0 = crate::Reg<ana_conf0::ANA_CONF0_SPEC>;
#[doc = "ANA_CONF0 register"]
pub mod ana_conf0;
#[doc = "ANA_CONFIG (rw) register accessor: ANA_CONFIG register\n\nYou can [`read`](crate::Reg::read) this register and get [`ana_config::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ana_config::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ana_config`] module"]
pub type ANA_CONFIG = crate::Reg<ana_config::ANA_CONFIG_SPEC>;
#[doc = "ANA_CONFIG register"]
pub mod ana_config;
#[doc = "ANA_CONFIG2 (rw) register accessor: ANA_CONFIG2 register\n\nYou can [`read`](crate::Reg::read) this register and get [`ana_config2::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ana_config2::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ana_config2`] module"]
pub type ANA_CONFIG2 = crate::Reg<ana_config2::ANA_CONFIG2_SPEC>;
#[doc = "ANA_CONFIG2 register"]
pub mod ana_config2;
#[doc = "SAR_CTRL (rw) register accessor: Modem SAR conversion control and status\n\nYou can [`read`](crate::Reg::read) this register and get [`sar_ctrl::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`sar_ctrl::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@sar_ctrl`] module"]
pub type SAR_CTRL = crate::Reg<sar_ctrl::SAR_CTRL_SPEC>;
#[doc = "Modem SAR conversion control and status"]
pub mod sar_ctrl;
#[doc = "SAR_TIMING (rw) register accessor: Modem SAR timing\n\nYou can [`read`](crate::Reg::read) this register and get [`sar_timing::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`sar_timing::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@sar_timing`] module"]
pub type SAR_TIMING = crate::Reg<sar_timing::SAR_TIMING_SPEC>;
#[doc = "Modem SAR timing"]
pub mod sar_timing;
#[doc = "SAR_WAIT (rw) register accessor: Modem SAR settling parameters\n\nYou can [`read`](crate::Reg::read) this register and get [`sar_wait::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`sar_wait::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@sar_wait`] module"]
pub type SAR_WAIT = crate::Reg<sar_wait::SAR_WAIT_SPEC>;
#[doc = "Modem SAR settling parameters"]
pub mod sar_wait;
#[doc = "SAR_PATTERN (rw) register accessor: Modem SAR sequence and software control\n\nYou can [`read`](crate::Reg::read) this register and get [`sar_pattern::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`sar_pattern::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@sar_pattern`] module"]
pub type SAR_PATTERN = crate::Reg<sar_pattern::SAR_PATTERN_SPEC>;
#[doc = "Modem SAR sequence and software control"]
pub mod sar_pattern;
#[doc = "SAR_MUX (rw) register accessor: Modem SAR input selection\n\nYou can [`read`](crate::Reg::read) this register and get [`sar_mux::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`sar_mux::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@sar_mux`] module"]
pub type SAR_MUX = crate::Reg<sar_mux::SAR_MUX_SPEC>;
#[doc = "Modem SAR input selection"]
pub mod sar_mux;
#[doc = "SAR_RESULT (r) register accessor: Modem SAR conversion samples\n\nYou can [`read`](crate::Reg::read) this register and get [`sar_result::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@sar_result`] module"]
pub type SAR_RESULT = crate::Reg<sar_result::SAR_RESULT_SPEC>;
#[doc = "Modem SAR conversion samples"]
pub mod sar_result;
