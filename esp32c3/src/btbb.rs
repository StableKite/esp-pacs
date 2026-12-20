#[repr(C)]
#[cfg_attr(feature = "impl-register-debug", derive(Debug))]
#[doc = "Register block"]
pub struct RegisterBlock {
    _reserved0: [u8; 0x04],
    power_ctrl: POWER_CTRL,
    rx_config: RX_CONFIG,
    _reserved2: [u8; 0x14],
    dpo_a: DPO_A,
    dpo_b: DPO_B,
    dpo_c: DPO_C,
    _reserved5: [u8; 0x0c],
    dpo_d: DPO_D,
    _reserved6: [u8; 0x10],
    link_config: LINK_CONFIG,
    rx_timing: RX_TIMING,
    _reserved8: [u8; 0x10],
    corr_a: CORR_A,
    corr_b: CORR_B,
    _reserved10: [u8; 0x44],
    channel_power: CHANNEL_POWER,
    _reserved11: [u8; 0x078c],
    gain_target: GAIN_TARGET,
    gain_ref: GAIN_REF,
    gain_limit: GAIN_LIMIT,
    gain_hold: GAIN_HOLD,
    gain_levels: GAIN_LEVELS,
    gain_ctrl: GAIN_CTRL,
    gain_a: GAIN_A,
    gain_b: GAIN_B,
    _reserved19: [u8; 0x08],
    cca_config: CCA_CONFIG,
    _reserved20: [u8; 0x1c],
    search_ctrl: SEARCH_CTRL,
    _reserved21: [u8; 0x08],
    gain_peak: GAIN_PEAK,
    gain_track: GAIN_TRACK,
    gain_window: GAIN_WINDOW,
    rx_detect: RX_DETECT,
    rx_restart: RX_RESTART,
    rx_threshold: RX_THRESHOLD,
    rx_rssi: RX_RSSI,
    rx_target: RX_TARGET,
}
impl RegisterBlock {
    #[doc = "0x04 - Bluetooth channel power sampling"]
    #[inline(always)]
    pub const fn power_ctrl(&self) -> &POWER_CTRL {
        &self.power_ctrl
    }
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
    #[doc = "0xb0 - Bluetooth channel power readout"]
    #[inline(always)]
    pub const fn channel_power(&self) -> &CHANNEL_POWER {
        &self.channel_power
    }
    #[doc = "0x840 - Receiver gain target"]
    #[inline(always)]
    pub const fn gain_target(&self) -> &GAIN_TARGET {
        &self.gain_target
    }
    #[doc = "0x844 - Receiver gain ref"]
    #[inline(always)]
    pub const fn gain_ref(&self) -> &GAIN_REF {
        &self.gain_ref
    }
    #[doc = "0x848 - Receiver gain limit"]
    #[inline(always)]
    pub const fn gain_limit(&self) -> &GAIN_LIMIT {
        &self.gain_limit
    }
    #[doc = "0x84c - Receiver gain hold"]
    #[inline(always)]
    pub const fn gain_hold(&self) -> &GAIN_HOLD {
        &self.gain_hold
    }
    #[doc = "0x850 - Receiver gain levels"]
    #[inline(always)]
    pub const fn gain_levels(&self) -> &GAIN_LEVELS {
        &self.gain_levels
    }
    #[doc = "0x854 - Receiver gain ctrl"]
    #[inline(always)]
    pub const fn gain_ctrl(&self) -> &GAIN_CTRL {
        &self.gain_ctrl
    }
    #[doc = "0x858 - Receiver gain a"]
    #[inline(always)]
    pub const fn gain_a(&self) -> &GAIN_A {
        &self.gain_a
    }
    #[doc = "0x85c - Receiver gain b"]
    #[inline(always)]
    pub const fn gain_b(&self) -> &GAIN_B {
        &self.gain_b
    }
    #[doc = "0x868 - Bluetooth clear channel assessment"]
    #[inline(always)]
    pub const fn cca_config(&self) -> &CCA_CONFIG {
        &self.cca_config
    }
    #[doc = "0x888 - Receiver search ctrl"]
    #[inline(always)]
    pub const fn search_ctrl(&self) -> &SEARCH_CTRL {
        &self.search_ctrl
    }
    #[doc = "0x894 - Receiver gain peak"]
    #[inline(always)]
    pub const fn gain_peak(&self) -> &GAIN_PEAK {
        &self.gain_peak
    }
    #[doc = "0x898 - Receiver gain track"]
    #[inline(always)]
    pub const fn gain_track(&self) -> &GAIN_TRACK {
        &self.gain_track
    }
    #[doc = "0x89c - Receiver gain window"]
    #[inline(always)]
    pub const fn gain_window(&self) -> &GAIN_WINDOW {
        &self.gain_window
    }
    #[doc = "0x8a0 - Receiver rx detect"]
    #[inline(always)]
    pub const fn rx_detect(&self) -> &RX_DETECT {
        &self.rx_detect
    }
    #[doc = "0x8a4 - Receiver rx restart"]
    #[inline(always)]
    pub const fn rx_restart(&self) -> &RX_RESTART {
        &self.rx_restart
    }
    #[doc = "0x8a8 - Receiver rx threshold"]
    #[inline(always)]
    pub const fn rx_threshold(&self) -> &RX_THRESHOLD {
        &self.rx_threshold
    }
    #[doc = "0x8ac - Receiver rx rssi"]
    #[inline(always)]
    pub const fn rx_rssi(&self) -> &RX_RSSI {
        &self.rx_rssi
    }
    #[doc = "0x8b0 - Receiver rx target"]
    #[inline(always)]
    pub const fn rx_target(&self) -> &RX_TARGET {
        &self.rx_target
    }
}
#[doc = "POWER_CTRL (rw) register accessor: Bluetooth channel power sampling\n\nYou can [`read`](crate::Reg::read) this register and get [`power_ctrl::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`power_ctrl::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@power_ctrl`] module"]
pub type POWER_CTRL = crate::Reg<power_ctrl::POWER_CTRL_SPEC>;
#[doc = "Bluetooth channel power sampling"]
pub mod power_ctrl;
#[doc = "CHANNEL_POWER (r) register accessor: Bluetooth channel power readout\n\nYou can [`read`](crate::Reg::read) this register and get [`channel_power::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@channel_power`] module"]
pub type CHANNEL_POWER = crate::Reg<channel_power::CHANNEL_POWER_SPEC>;
#[doc = "Bluetooth channel power readout"]
pub mod channel_power;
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
#[doc = "GAIN_TARGET (rw) register accessor: Receiver gain target\n\nYou can [`read`](crate::Reg::read) this register and get [`gain_target::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gain_target::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gain_target`] module"]
pub type GAIN_TARGET = crate::Reg<gain_target::GAIN_TARGET_SPEC>;
#[doc = "Receiver gain target"]
pub mod gain_target;
#[doc = "GAIN_REF (rw) register accessor: Receiver gain ref\n\nYou can [`read`](crate::Reg::read) this register and get [`gain_ref::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gain_ref::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gain_ref`] module"]
pub type GAIN_REF = crate::Reg<gain_ref::GAIN_REF_SPEC>;
#[doc = "Receiver gain ref"]
pub mod gain_ref;
#[doc = "GAIN_LIMIT (rw) register accessor: Receiver gain limit\n\nYou can [`read`](crate::Reg::read) this register and get [`gain_limit::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gain_limit::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gain_limit`] module"]
pub type GAIN_LIMIT = crate::Reg<gain_limit::GAIN_LIMIT_SPEC>;
#[doc = "Receiver gain limit"]
pub mod gain_limit;
#[doc = "GAIN_HOLD (rw) register accessor: Receiver gain hold\n\nYou can [`read`](crate::Reg::read) this register and get [`gain_hold::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gain_hold::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gain_hold`] module"]
pub type GAIN_HOLD = crate::Reg<gain_hold::GAIN_HOLD_SPEC>;
#[doc = "Receiver gain hold"]
pub mod gain_hold;
#[doc = "GAIN_LEVELS (rw) register accessor: Receiver gain levels\n\nYou can [`read`](crate::Reg::read) this register and get [`gain_levels::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gain_levels::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gain_levels`] module"]
pub type GAIN_LEVELS = crate::Reg<gain_levels::GAIN_LEVELS_SPEC>;
#[doc = "Receiver gain levels"]
pub mod gain_levels;
#[doc = "GAIN_CTRL (rw) register accessor: Receiver gain ctrl\n\nYou can [`read`](crate::Reg::read) this register and get [`gain_ctrl::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gain_ctrl::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gain_ctrl`] module"]
pub type GAIN_CTRL = crate::Reg<gain_ctrl::GAIN_CTRL_SPEC>;
#[doc = "Receiver gain ctrl"]
pub mod gain_ctrl;
#[doc = "GAIN_A (rw) register accessor: Receiver gain a\n\nYou can [`read`](crate::Reg::read) this register and get [`gain_a::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gain_a::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gain_a`] module"]
pub type GAIN_A = crate::Reg<gain_a::GAIN_A_SPEC>;
#[doc = "Receiver gain a"]
pub mod gain_a;
#[doc = "GAIN_B (rw) register accessor: Receiver gain b\n\nYou can [`read`](crate::Reg::read) this register and get [`gain_b::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gain_b::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gain_b`] module"]
pub type GAIN_B = crate::Reg<gain_b::GAIN_B_SPEC>;
#[doc = "Receiver gain b"]
pub mod gain_b;
#[doc = "SEARCH_CTRL (rw) register accessor: Receiver search ctrl\n\nYou can [`read`](crate::Reg::read) this register and get [`search_ctrl::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`search_ctrl::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@search_ctrl`] module"]
pub type SEARCH_CTRL = crate::Reg<search_ctrl::SEARCH_CTRL_SPEC>;
#[doc = "Receiver search ctrl"]
pub mod search_ctrl;
#[doc = "GAIN_PEAK (rw) register accessor: Receiver gain peak\n\nYou can [`read`](crate::Reg::read) this register and get [`gain_peak::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gain_peak::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gain_peak`] module"]
pub type GAIN_PEAK = crate::Reg<gain_peak::GAIN_PEAK_SPEC>;
#[doc = "Receiver gain peak"]
pub mod gain_peak;
#[doc = "GAIN_TRACK (rw) register accessor: Receiver gain track\n\nYou can [`read`](crate::Reg::read) this register and get [`gain_track::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gain_track::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gain_track`] module"]
pub type GAIN_TRACK = crate::Reg<gain_track::GAIN_TRACK_SPEC>;
#[doc = "Receiver gain track"]
pub mod gain_track;
#[doc = "GAIN_WINDOW (rw) register accessor: Receiver gain window\n\nYou can [`read`](crate::Reg::read) this register and get [`gain_window::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gain_window::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gain_window`] module"]
pub type GAIN_WINDOW = crate::Reg<gain_window::GAIN_WINDOW_SPEC>;
#[doc = "Receiver gain window"]
pub mod gain_window;
#[doc = "RX_DETECT (rw) register accessor: Receiver rx detect\n\nYou can [`read`](crate::Reg::read) this register and get [`rx_detect::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rx_detect::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rx_detect`] module"]
pub type RX_DETECT = crate::Reg<rx_detect::RX_DETECT_SPEC>;
#[doc = "Receiver rx detect"]
pub mod rx_detect;
#[doc = "RX_RESTART (rw) register accessor: Receiver rx restart\n\nYou can [`read`](crate::Reg::read) this register and get [`rx_restart::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rx_restart::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rx_restart`] module"]
pub type RX_RESTART = crate::Reg<rx_restart::RX_RESTART_SPEC>;
#[doc = "Receiver rx restart"]
pub mod rx_restart;
#[doc = "RX_THRESHOLD (rw) register accessor: Receiver rx threshold\n\nYou can [`read`](crate::Reg::read) this register and get [`rx_threshold::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rx_threshold::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rx_threshold`] module"]
pub type RX_THRESHOLD = crate::Reg<rx_threshold::RX_THRESHOLD_SPEC>;
#[doc = "Receiver rx threshold"]
pub mod rx_threshold;
#[doc = "RX_RSSI (rw) register accessor: Receiver rx rssi\n\nYou can [`read`](crate::Reg::read) this register and get [`rx_rssi::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rx_rssi::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rx_rssi`] module"]
pub type RX_RSSI = crate::Reg<rx_rssi::RX_RSSI_SPEC>;
#[doc = "Receiver rx rssi"]
pub mod rx_rssi;
#[doc = "RX_TARGET (rw) register accessor: Receiver rx target\n\nYou can [`read`](crate::Reg::read) this register and get [`rx_target::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rx_target::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rx_target`] module"]
pub type RX_TARGET = crate::Reg<rx_target::RX_TARGET_SPEC>;
#[doc = "Receiver rx target"]
pub mod rx_target;
