#[repr(C)]
#[cfg_attr(feature = "impl-register-debug", derive(Debug))]
#[doc = "Register block"]
pub struct RegisterBlock {
    i2c_ctrl: [I2C_CTRL; 2],
    _reserved1: [u8; 0x38],
    ana_conf0: ANA_CONF0,
    ana_config: ANA_CONFIG,
    ana_config2: ANA_CONFIG2,
    txdc_ctrl: TXDC_CTRL,
    sar_ctrl: SAR_CTRL,
    sar_timing: SAR_TIMING,
    sar_wait: SAR_WAIT,
    sar_pattern: SAR_PATTERN,
    sar_mux: SAR_MUX,
    _reserved10: [u8; 0x1c],
    sar_result: [SAR_RESULT; 8],
    _reserved11: [u8; 0x20],
    freq_rdata: FREQ_RDATA,
    freq_ctrl: FREQ_CTRL,
    freq_values: FREQ_VALUES,
    _reserved14: [u8; 0x04],
    freq_sel_a: FREQ_SEL_A,
    _reserved15: [u8; 0x04],
    freq_addr: [FREQ_ADDR; 4],
    _reserved16: [u8; 0x18],
    freq_master: FREQ_MASTER,
    _reserved17: [u8; 0x18],
    freq_sel_b: FREQ_SEL_B,
    _reserved18: [u8; 0x08],
    freq_mem_sel: [FREQ_MEM_SEL; 2],
    rf_init: RF_INIT,
    _reserved20: [u8; 0x14],
    freq_wdata: FREQ_WDATA,
    _reserved21: [u8; 0x04],
    freq_channel: FREQ_CHANNEL,
    _reserved22: [u8; 0x10],
    freq_skip: FREQ_SKIP,
    freq_state: FREQ_STATE,
    _reserved24: [u8; 0x04],
    freq_last: FREQ_LAST,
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
    #[doc = "0x4c - Transmit DC offset measurement"]
    #[inline(always)]
    pub const fn txdc_ctrl(&self) -> &TXDC_CTRL {
        &self.txdc_ctrl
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
    #[doc = "0xc0 - RF frequency table read data"]
    #[inline(always)]
    pub const fn freq_rdata(&self) -> &FREQ_RDATA {
        &self.freq_rdata
    }
    #[doc = "0xc4 - RF frequency table and sequence control"]
    #[inline(always)]
    pub const fn freq_ctrl(&self) -> &FREQ_CTRL {
        &self.freq_ctrl
    }
    #[doc = "0xc8 - RF sequence constant data bytes"]
    #[inline(always)]
    pub const fn freq_values(&self) -> &FREQ_VALUES {
        &self.freq_values
    }
    #[doc = "0xd0 - RF sequence data source nibbles A"]
    #[inline(always)]
    pub const fn freq_sel_a(&self) -> &FREQ_SEL_A {
        &self.freq_sel_a
    }
    #[doc = "0xd8..0xe8 - RF sequence analog bus addresses"]
    #[inline(always)]
    pub const fn freq_addr(&self, n: usize) -> &FREQ_ADDR {
        &self.freq_addr[n]
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0xd8..0xe8 - RF sequence analog bus addresses"]
    #[inline(always)]
    pub fn freq_addr_iter(&self) -> impl Iterator<Item = &FREQ_ADDR> {
        self.freq_addr.iter()
    }
    #[doc = "0x100 - RF sequence master selection nibbles"]
    #[inline(always)]
    pub const fn freq_master(&self) -> &FREQ_MASTER {
        &self.freq_master
    }
    #[doc = "0x11c - RF sequence data source nibbles B"]
    #[inline(always)]
    pub const fn freq_sel_b(&self) -> &FREQ_SEL_B {
        &self.freq_sel_b
    }
    #[doc = "0x128..0x130 - RF sequence table source selection"]
    #[inline(always)]
    pub const fn freq_mem_sel(&self, n: usize) -> &FREQ_MEM_SEL {
        &self.freq_mem_sel[n]
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x128..0x130 - RF sequence table source selection"]
    #[inline(always)]
    pub fn freq_mem_sel_iter(&self) -> impl Iterator<Item = &FREQ_MEM_SEL> {
        self.freq_mem_sel.iter()
    }
    #[doc = "0x130 - Analog RF initialization"]
    #[inline(always)]
    pub const fn rf_init(&self) -> &RF_INIT {
        &self.rf_init
    }
    #[doc = "0x148 - RF frequency table write data"]
    #[inline(always)]
    pub const fn freq_wdata(&self) -> &FREQ_WDATA {
        &self.freq_wdata
    }
    #[doc = "0x150 - Software RF frequency selection"]
    #[inline(always)]
    pub const fn freq_channel(&self) -> &FREQ_CHANNEL {
        &self.freq_channel
    }
    #[doc = "0x164 - RF sequence skip mask"]
    #[inline(always)]
    pub const fn freq_skip(&self) -> &FREQ_SKIP {
        &self.freq_skip
    }
    #[doc = "0x168 - RF sequence status"]
    #[inline(always)]
    pub const fn freq_state(&self) -> &FREQ_STATE {
        &self.freq_state
    }
    #[doc = "0x170 - Last RF channel selected"]
    #[inline(always)]
    pub const fn freq_last(&self) -> &FREQ_LAST {
        &self.freq_last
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
#[doc = "TXDC_CTRL (rw) register accessor: Transmit DC offset measurement\n\nYou can [`read`](crate::Reg::read) this register and get [`txdc_ctrl::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`txdc_ctrl::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@txdc_ctrl`] module"]
pub type TXDC_CTRL = crate::Reg<txdc_ctrl::TXDC_CTRL_SPEC>;
#[doc = "Transmit DC offset measurement"]
pub mod txdc_ctrl;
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
#[doc = "FREQ_RDATA (r) register accessor: RF frequency table read data\n\nYou can [`read`](crate::Reg::read) this register and get [`freq_rdata::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@freq_rdata`] module"]
pub type FREQ_RDATA = crate::Reg<freq_rdata::FREQ_RDATA_SPEC>;
#[doc = "RF frequency table read data"]
pub mod freq_rdata;
#[doc = "FREQ_CTRL (rw) register accessor: RF frequency table and sequence control\n\nYou can [`read`](crate::Reg::read) this register and get [`freq_ctrl::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`freq_ctrl::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@freq_ctrl`] module"]
pub type FREQ_CTRL = crate::Reg<freq_ctrl::FREQ_CTRL_SPEC>;
#[doc = "RF frequency table and sequence control"]
pub mod freq_ctrl;
#[doc = "FREQ_VALUES (rw) register accessor: RF sequence constant data bytes\n\nYou can [`read`](crate::Reg::read) this register and get [`freq_values::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`freq_values::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@freq_values`] module"]
pub type FREQ_VALUES = crate::Reg<freq_values::FREQ_VALUES_SPEC>;
#[doc = "RF sequence constant data bytes"]
pub mod freq_values;
#[doc = "FREQ_SEL_A (rw) register accessor: RF sequence data source nibbles A\n\nYou can [`read`](crate::Reg::read) this register and get [`freq_sel_a::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`freq_sel_a::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@freq_sel_a`] module"]
pub type FREQ_SEL_A = crate::Reg<freq_sel_a::FREQ_SEL_A_SPEC>;
#[doc = "RF sequence data source nibbles A"]
pub mod freq_sel_a;
#[doc = "FREQ_ADDR (rw) register accessor: RF sequence analog bus addresses\n\nYou can [`read`](crate::Reg::read) this register and get [`freq_addr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`freq_addr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@freq_addr`] module"]
pub type FREQ_ADDR = crate::Reg<freq_addr::FREQ_ADDR_SPEC>;
#[doc = "RF sequence analog bus addresses"]
pub mod freq_addr;
#[doc = "FREQ_MASTER (rw) register accessor: RF sequence master selection nibbles\n\nYou can [`read`](crate::Reg::read) this register and get [`freq_master::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`freq_master::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@freq_master`] module"]
pub type FREQ_MASTER = crate::Reg<freq_master::FREQ_MASTER_SPEC>;
#[doc = "RF sequence master selection nibbles"]
pub mod freq_master;
#[doc = "FREQ_SEL_B (rw) register accessor: RF sequence data source nibbles B\n\nYou can [`read`](crate::Reg::read) this register and get [`freq_sel_b::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`freq_sel_b::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@freq_sel_b`] module"]
pub type FREQ_SEL_B = crate::Reg<freq_sel_b::FREQ_SEL_B_SPEC>;
#[doc = "RF sequence data source nibbles B"]
pub mod freq_sel_b;
#[doc = "FREQ_MEM_SEL (rw) register accessor: RF sequence table source selection\n\nYou can [`read`](crate::Reg::read) this register and get [`freq_mem_sel::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`freq_mem_sel::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@freq_mem_sel`] module"]
pub type FREQ_MEM_SEL = crate::Reg<freq_mem_sel::FREQ_MEM_SEL_SPEC>;
#[doc = "RF sequence table source selection"]
pub mod freq_mem_sel;
#[doc = "RF_INIT (rw) register accessor: Analog RF initialization\n\nYou can [`read`](crate::Reg::read) this register and get [`rf_init::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rf_init::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rf_init`] module"]
pub type RF_INIT = crate::Reg<rf_init::RF_INIT_SPEC>;
#[doc = "Analog RF initialization"]
pub mod rf_init;
#[doc = "FREQ_WDATA (rw) register accessor: RF frequency table write data\n\nYou can [`read`](crate::Reg::read) this register and get [`freq_wdata::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`freq_wdata::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@freq_wdata`] module"]
pub type FREQ_WDATA = crate::Reg<freq_wdata::FREQ_WDATA_SPEC>;
#[doc = "RF frequency table write data"]
pub mod freq_wdata;
#[doc = "FREQ_CHANNEL (rw) register accessor: Software RF frequency selection\n\nYou can [`read`](crate::Reg::read) this register and get [`freq_channel::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`freq_channel::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@freq_channel`] module"]
pub type FREQ_CHANNEL = crate::Reg<freq_channel::FREQ_CHANNEL_SPEC>;
#[doc = "Software RF frequency selection"]
pub mod freq_channel;
#[doc = "FREQ_SKIP (rw) register accessor: RF sequence skip mask\n\nYou can [`read`](crate::Reg::read) this register and get [`freq_skip::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`freq_skip::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@freq_skip`] module"]
pub type FREQ_SKIP = crate::Reg<freq_skip::FREQ_SKIP_SPEC>;
#[doc = "RF sequence skip mask"]
pub mod freq_skip;
#[doc = "FREQ_STATE (r) register accessor: RF sequence status\n\nYou can [`read`](crate::Reg::read) this register and get [`freq_state::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@freq_state`] module"]
pub type FREQ_STATE = crate::Reg<freq_state::FREQ_STATE_SPEC>;
#[doc = "RF sequence status"]
pub mod freq_state;
#[doc = "FREQ_LAST (r) register accessor: Last RF channel selected\n\nYou can [`read`](crate::Reg::read) this register and get [`freq_last::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@freq_last`] module"]
pub type FREQ_LAST = crate::Reg<freq_last::FREQ_LAST_SPEC>;
#[doc = "Last RF channel selected"]
pub mod freq_last;
