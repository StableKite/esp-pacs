#[repr(C)]
#[cfg_attr(feature = "impl-register-debug", derive(Debug))]
#[doc = "Register block"]
pub struct RegisterBlock {
    tx_table: TX_TABLE,
    _reserved1: [u8; 0x10],
    bt_dig_gain: [BT_DIG_GAIN; 4],
    tx_dig_gain: [TX_DIG_GAIN; 4],
    _reserved3: [u8; 0x0c],
    tone: TONE,
    tone_second: TONE_SECOND,
    pwdet_ctrl: PWDET_CTRL,
    tone_third: TONE_THIRD,
    tone_step: TONE_STEP,
    _reserved8: [u8; 0x28],
    rx_cfg: RX_CFG,
    _reserved9: [u8; 0x0c],
    path_reset: PATH_RESET,
    gen_ctrl: GEN_CTRL,
    _reserved11: [u8; 0x37],
    mem_ctrl: MEM_CTRL,
    mem_data: MEM_DATA,
    mem_status: [MEM_STATUS; 4],
    pbus_range: [PBUS_RANGE; 6],
    _reserved15: [u8; 0x04],
    bt_rx: BT_RX,
    bt_filter: BT_FILTER,
    pbus_ctrl: PBUS_CTRL,
    _reserved18: [u8; 0x04],
    pa_ctrl: PA_CTRL,
    rf_gate: RF_GATE,
    _reserved20: [u8; 0x04],
    pbus_rd: [PBUS_RD; 4],
    _reserved21: [u8; 0x18],
    iq_mode: IQ_MODE,
    iq_ctrl: IQ_CTRL,
    _reserved23: [u8; 0x14],
    iq_sum: [IQ_SUM; 3],
    _reserved24: [u8; 0x0c],
    iq_status: IQ_STATUS,
    _reserved25: [u8; 0x6c],
    tone_ctrl: TONE_CTRL,
}
impl RegisterBlock {
    #[doc = "0x00 - Transmit gain memory selection"]
    #[inline(always)]
    pub const fn tx_table(&self) -> &TX_TABLE {
        &self.tx_table
    }
    #[doc = "0x14..0x24 - Bluetooth transmit digital gains"]
    #[inline(always)]
    pub const fn bt_dig_gain(&self, n: usize) -> &BT_DIG_GAIN {
        &self.bt_dig_gain[n]
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x14..0x24 - Bluetooth transmit digital gains"]
    #[inline(always)]
    pub fn bt_dig_gain_iter(&self) -> impl Iterator<Item = &BT_DIG_GAIN> {
        self.bt_dig_gain.iter()
    }
    #[doc = "0x24..0x34 - Wi-Fi transmit digital gains"]
    #[inline(always)]
    pub const fn tx_dig_gain(&self, n: usize) -> &TX_DIG_GAIN {
        &self.tx_dig_gain[n]
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x24..0x34 - Wi-Fi transmit digital gains"]
    #[inline(always)]
    pub fn tx_dig_gain_iter(&self) -> impl Iterator<Item = &TX_DIG_GAIN> {
        self.tx_dig_gain.iter()
    }
    #[doc = "0x40 - First transmit calibration tone"]
    #[inline(always)]
    pub const fn tone(&self) -> &TONE {
        &self.tone
    }
    #[doc = "0x44 - Second calibration tone state"]
    #[inline(always)]
    pub const fn tone_second(&self) -> &TONE_SECOND {
        &self.tone_second
    }
    #[doc = "0x48 - Power detector control"]
    #[inline(always)]
    pub const fn pwdet_ctrl(&self) -> &PWDET_CTRL {
        &self.pwdet_ctrl
    }
    #[doc = "0x4c - Third calibration tone state"]
    #[inline(always)]
    pub const fn tone_third(&self) -> &TONE_THIRD {
        &self.tone_third
    }
    #[doc = "0x50 - Extra phase increment bits"]
    #[inline(always)]
    pub const fn tone_step(&self) -> &TONE_STEP {
        &self.tone_step
    }
    #[doc = "0x7c - Receiver calibration configuration"]
    #[inline(always)]
    pub const fn rx_cfg(&self) -> &RX_CFG {
        &self.rx_cfg
    }
    #[doc = "0x8c - Front end digital path reset"]
    #[inline(always)]
    pub const fn path_reset(&self) -> &PATH_RESET {
        &self.path_reset
    }
    #[doc = "0x90 - FE General Control Register"]
    #[inline(always)]
    pub const fn gen_ctrl(&self) -> &GEN_CTRL {
        &self.gen_ctrl
    }
    #[doc = "0xc8 - Gain and parallel bus memory access"]
    #[inline(always)]
    pub const fn mem_ctrl(&self) -> &MEM_CTRL {
        &self.mem_ctrl
    }
    #[doc = "0xcc - Gain and parallel bus memory write data"]
    #[inline(always)]
    pub const fn mem_data(&self) -> &MEM_DATA {
        &self.mem_data
    }
    #[doc = "0xd0..0xe0 - Front end memory status"]
    #[inline(always)]
    pub const fn mem_status(&self, n: usize) -> &MEM_STATUS {
        &self.mem_status[n]
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0xd0..0xe0 - Front end memory status"]
    #[inline(always)]
    pub fn mem_status_iter(&self) -> impl Iterator<Item = &MEM_STATUS> {
        self.mem_status.iter()
    }
    #[doc = "0xe0..0xf8 - Parallel bus sequence boundaries"]
    #[inline(always)]
    pub const fn pbus_range(&self, n: usize) -> &PBUS_RANGE {
        &self.pbus_range[n]
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0xe0..0xf8 - Parallel bus sequence boundaries"]
    #[inline(always)]
    pub fn pbus_range_iter(&self) -> impl Iterator<Item = &PBUS_RANGE> {
        self.pbus_range.iter()
    }
    #[doc = "0xfc - Bluetooth receiver front end"]
    #[inline(always)]
    pub const fn bt_rx(&self) -> &BT_RX {
        &self.bt_rx
    }
    #[doc = "0x100 - Front end filter"]
    #[inline(always)]
    pub const fn bt_filter(&self) -> &BT_FILTER {
        &self.bt_filter
    }
    #[doc = "0x104 - Analog parallel bus commands"]
    #[inline(always)]
    pub const fn pbus_ctrl(&self) -> &PBUS_CTRL {
        &self.pbus_ctrl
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
    #[doc = "0x118..0x128 - Parallel bus readback"]
    #[inline(always)]
    pub const fn pbus_rd(&self, n: usize) -> &PBUS_RD {
        &self.pbus_rd[n]
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x118..0x128 - Parallel bus readback"]
    #[inline(always)]
    pub fn pbus_rd_iter(&self) -> impl Iterator<Item = &PBUS_RD> {
        self.pbus_rd.iter()
    }
    #[doc = "0x140 - IQ estimator input"]
    #[inline(always)]
    pub const fn iq_mode(&self) -> &IQ_MODE {
        &self.iq_mode
    }
    #[doc = "0x144 - IQ estimator acquisition"]
    #[inline(always)]
    pub const fn iq_ctrl(&self) -> &IQ_CTRL {
        &self.iq_ctrl
    }
    #[doc = "0x15c..0x168 - IQ accumulator readback"]
    #[inline(always)]
    pub const fn iq_sum(&self, n: usize) -> &IQ_SUM {
        &self.iq_sum[n]
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x15c..0x168 - IQ accumulator readback"]
    #[inline(always)]
    pub fn iq_sum_iter(&self) -> impl Iterator<Item = &IQ_SUM> {
        self.iq_sum.iter()
    }
    #[doc = "0x174 - IQ estimator status"]
    #[inline(always)]
    pub const fn iq_status(&self) -> &IQ_STATUS {
        &self.iq_status
    }
    #[doc = "0x1e4 - Transmit calibration tone control"]
    #[inline(always)]
    pub const fn tone_ctrl(&self) -> &TONE_CTRL {
        &self.tone_ctrl
    }
}
#[doc = "BT_FILTER (rw) register accessor: Front end filter\n\nYou can [`read`](crate::Reg::read) this register and get [`bt_filter::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`bt_filter::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@bt_filter`] module"]
pub type BT_FILTER = crate::Reg<bt_filter::BT_FILTER_SPEC>;
#[doc = "Front end filter"]
pub mod bt_filter;
#[doc = "MEM_CTRL (rw) register accessor: Gain and parallel bus memory access\n\nYou can [`read`](crate::Reg::read) this register and get [`mem_ctrl::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`mem_ctrl::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mem_ctrl`] module"]
pub type MEM_CTRL = crate::Reg<mem_ctrl::MEM_CTRL_SPEC>;
#[doc = "Gain and parallel bus memory access"]
pub mod mem_ctrl;
#[doc = "MEM_DATA (rw) register accessor: Gain and parallel bus memory write data\n\nYou can [`read`](crate::Reg::read) this register and get [`mem_data::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`mem_data::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mem_data`] module"]
pub type MEM_DATA = crate::Reg<mem_data::MEM_DATA_SPEC>;
#[doc = "Gain and parallel bus memory write data"]
pub mod mem_data;
#[doc = "MEM_STATUS (r) register accessor: Front end memory status\n\nYou can [`read`](crate::Reg::read) this register and get [`mem_status::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mem_status`] module"]
pub type MEM_STATUS = crate::Reg<mem_status::MEM_STATUS_SPEC>;
#[doc = "Front end memory status"]
pub mod mem_status;
#[doc = "PBUS_RANGE (rw) register accessor: Parallel bus sequence boundaries\n\nYou can [`read`](crate::Reg::read) this register and get [`pbus_range::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pbus_range::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pbus_range`] module"]
pub type PBUS_RANGE = crate::Reg<pbus_range::PBUS_RANGE_SPEC>;
#[doc = "Parallel bus sequence boundaries"]
pub mod pbus_range;
#[doc = "BT_RX (rw) register accessor: Bluetooth receiver front end\n\nYou can [`read`](crate::Reg::read) this register and get [`bt_rx::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`bt_rx::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@bt_rx`] module"]
pub type BT_RX = crate::Reg<bt_rx::BT_RX_SPEC>;
#[doc = "Bluetooth receiver front end"]
pub mod bt_rx;
#[doc = "TX_TABLE (rw) register accessor: Transmit gain memory selection\n\nYou can [`read`](crate::Reg::read) this register and get [`tx_table::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tx_table::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tx_table`] module"]
pub type TX_TABLE = crate::Reg<tx_table::TX_TABLE_SPEC>;
#[doc = "Transmit gain memory selection"]
pub mod tx_table;
#[doc = "TONE (rw) register accessor: First transmit calibration tone\n\nYou can [`read`](crate::Reg::read) this register and get [`tone::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tone::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tone`] module"]
pub type TONE = crate::Reg<tone::TONE_SPEC>;
#[doc = "First transmit calibration tone"]
pub mod tone;
#[doc = "TONE_SECOND (r) register accessor: Second calibration tone state\n\nYou can [`read`](crate::Reg::read) this register and get [`tone_second::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tone_second`] module"]
pub type TONE_SECOND = crate::Reg<tone_second::TONE_SECOND_SPEC>;
#[doc = "Second calibration tone state"]
pub mod tone_second;
#[doc = "TONE_THIRD (r) register accessor: Third calibration tone state\n\nYou can [`read`](crate::Reg::read) this register and get [`tone_third::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tone_third`] module"]
pub type TONE_THIRD = crate::Reg<tone_third::TONE_THIRD_SPEC>;
#[doc = "Third calibration tone state"]
pub mod tone_third;
#[doc = "TONE_STEP (rw) register accessor: Extra phase increment bits\n\nYou can [`read`](crate::Reg::read) this register and get [`tone_step::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tone_step::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tone_step`] module"]
pub type TONE_STEP = crate::Reg<tone_step::TONE_STEP_SPEC>;
#[doc = "Extra phase increment bits"]
pub mod tone_step;
#[doc = "TONE_CTRL (rw) register accessor: Transmit calibration tone control\n\nYou can [`read`](crate::Reg::read) this register and get [`tone_ctrl::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tone_ctrl::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tone_ctrl`] module"]
pub type TONE_CTRL = crate::Reg<tone_ctrl::TONE_CTRL_SPEC>;
#[doc = "Transmit calibration tone control"]
pub mod tone_ctrl;
#[doc = "BT_DIG_GAIN (rw) register accessor: Bluetooth transmit digital gains\n\nYou can [`read`](crate::Reg::read) this register and get [`bt_dig_gain::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`bt_dig_gain::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@bt_dig_gain`] module"]
pub type BT_DIG_GAIN = crate::Reg<bt_dig_gain::BT_DIG_GAIN_SPEC>;
#[doc = "Bluetooth transmit digital gains"]
pub mod bt_dig_gain;
#[doc = "TX_DIG_GAIN (rw) register accessor: Wi-Fi transmit digital gains\n\nYou can [`read`](crate::Reg::read) this register and get [`tx_dig_gain::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tx_dig_gain::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tx_dig_gain`] module"]
pub type TX_DIG_GAIN = crate::Reg<tx_dig_gain::TX_DIG_GAIN_SPEC>;
#[doc = "Wi-Fi transmit digital gains"]
pub mod tx_dig_gain;
#[doc = "PWDET_CTRL (rw) register accessor: Power detector control\n\nYou can [`read`](crate::Reg::read) this register and get [`pwdet_ctrl::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pwdet_ctrl::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pwdet_ctrl`] module"]
pub type PWDET_CTRL = crate::Reg<pwdet_ctrl::PWDET_CTRL_SPEC>;
#[doc = "Power detector control"]
pub mod pwdet_ctrl;
#[doc = "RX_CFG (rw) register accessor: Receiver calibration configuration\n\nYou can [`read`](crate::Reg::read) this register and get [`rx_cfg::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rx_cfg::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rx_cfg`] module"]
pub type RX_CFG = crate::Reg<rx_cfg::RX_CFG_SPEC>;
#[doc = "Receiver calibration configuration"]
pub mod rx_cfg;
#[doc = "PATH_RESET (rw) register accessor: Front end digital path reset\n\nYou can [`read`](crate::Reg::read) this register and get [`path_reset::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`path_reset::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@path_reset`] module"]
pub type PATH_RESET = crate::Reg<path_reset::PATH_RESET_SPEC>;
#[doc = "Front end digital path reset"]
pub mod path_reset;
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
#[doc = "PBUS_CTRL (rw) register accessor: Analog parallel bus commands\n\nYou can [`read`](crate::Reg::read) this register and get [`pbus_ctrl::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pbus_ctrl::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pbus_ctrl`] module"]
pub type PBUS_CTRL = crate::Reg<pbus_ctrl::PBUS_CTRL_SPEC>;
#[doc = "Analog parallel bus commands"]
pub mod pbus_ctrl;
#[doc = "PBUS_RD (r) register accessor: Parallel bus readback\n\nYou can [`read`](crate::Reg::read) this register and get [`pbus_rd::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pbus_rd`] module"]
pub type PBUS_RD = crate::Reg<pbus_rd::PBUS_RD_SPEC>;
#[doc = "Parallel bus readback"]
pub mod pbus_rd;
#[doc = "IQ_MODE (rw) register accessor: IQ estimator input\n\nYou can [`read`](crate::Reg::read) this register and get [`iq_mode::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`iq_mode::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@iq_mode`] module"]
pub type IQ_MODE = crate::Reg<iq_mode::IQ_MODE_SPEC>;
#[doc = "IQ estimator input"]
pub mod iq_mode;
#[doc = "IQ_CTRL (rw) register accessor: IQ estimator acquisition\n\nYou can [`read`](crate::Reg::read) this register and get [`iq_ctrl::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`iq_ctrl::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@iq_ctrl`] module"]
pub type IQ_CTRL = crate::Reg<iq_ctrl::IQ_CTRL_SPEC>;
#[doc = "IQ estimator acquisition"]
pub mod iq_ctrl;
#[doc = "IQ_SUM (r) register accessor: IQ accumulator readback\n\nYou can [`read`](crate::Reg::read) this register and get [`iq_sum::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@iq_sum`] module"]
pub type IQ_SUM = crate::Reg<iq_sum::IQ_SUM_SPEC>;
#[doc = "IQ accumulator readback"]
pub mod iq_sum;
#[doc = "IQ_STATUS (r) register accessor: IQ estimator status\n\nYou can [`read`](crate::Reg::read) this register and get [`iq_status::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@iq_status`] module"]
pub type IQ_STATUS = crate::Reg<iq_status::IQ_STATUS_SPEC>;
#[doc = "IQ estimator status"]
pub mod iq_status;
