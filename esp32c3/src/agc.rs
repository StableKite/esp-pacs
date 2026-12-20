#[repr(C)]
#[cfg_attr(feature = "impl-register-debug", derive(Debug))]
#[doc = "Register block"]
pub struct RegisterBlock {
    _reserved0: [u8; 0x10],
    wifi_sense_a: WIFI_SENSE_A,
    wifi_sense_b: WIFI_SENSE_B,
    _reserved2: [u8; 0x04],
    wifi_threshold: WIFI_THRESHOLD,
    _reserved3: [u8; 0x0c],
    gain_index: GAIN_INDEX,
    wifi_agc_mode: WIFI_AGC_MODE,
    wifi_sync: WIFI_SYNC,
    _reserved6: [u8; 0x0c],
    wifi_cck_a: WIFI_CCK_A,
    _reserved7: [u8; 0x10],
    restart_ctrl: RESTART_CTRL,
    wifi_agc_a: WIFI_AGC_A,
    _reserved9: [u8; 0x1c],
    detect: DETECT,
    target: TARGET,
    restart: RESTART,
    _reserved12: [u8; 0x04],
    noise_floor: NOISE_FLOOR,
    restart_limit: RESTART_LIMIT,
    gain_ctrl: GAIN_CTRL,
    _reserved15: [u8; 0x0c],
    gain_table: GAIN_TABLE,
    _reserved16: [u8; 0x24],
    wifi_sense_c: WIFI_SENSE_C,
    gain_ref: GAIN_REF,
    _reserved18: [u8; 0x30],
    wifi_cck_b: WIFI_CCK_B,
    _reserved19: [u8; 0x1c],
    wifi_cck_c: WIFI_CCK_C,
    _reserved20: [u8; 0x0c],
    wifi_agc_b: WIFI_AGC_B,
    _reserved21: [u8; 0x04],
    wifi_level: WIFI_LEVEL,
    _reserved22: [u8; 0x04],
    window: WINDOW,
    _reserved23: [u8; 0x58],
    rssi: RSSI,
    peak: PEAK,
    _reserved25: [u8; 0x0258],
    wifi_bb: WIFI_BB,
    _reserved26: [u8; 0x0400],
    wifi_cck_d: WIFI_CCK_D,
    _reserved27: [u8; 0x58],
    wifi_rate_a: WIFI_RATE_A,
    _reserved28: [u8; 0x18],
    wifi_rate_b: WIFI_RATE_B,
}
impl RegisterBlock {
    #[doc = "0x10 - Wi-Fi receive configuration at 0x10"]
    #[inline(always)]
    pub const fn wifi_sense_a(&self) -> &WIFI_SENSE_A {
        &self.wifi_sense_a
    }
    #[doc = "0x14 - Wi-Fi receive configuration at 0x14"]
    #[inline(always)]
    pub const fn wifi_sense_b(&self) -> &WIFI_SENSE_B {
        &self.wifi_sense_b
    }
    #[doc = "0x1c - Wi-Fi AGC threshold"]
    #[inline(always)]
    pub const fn wifi_threshold(&self) -> &WIFI_THRESHOLD {
        &self.wifi_threshold
    }
    #[doc = "0x2c - Receiver gain selection"]
    #[inline(always)]
    pub const fn gain_index(&self) -> &GAIN_INDEX {
        &self.gain_index
    }
    #[doc = "0x30 - Wi-Fi automatic gain control mode"]
    #[inline(always)]
    pub const fn wifi_agc_mode(&self) -> &WIFI_AGC_MODE {
        &self.wifi_agc_mode
    }
    #[doc = "0x34 - Wi-Fi AGC control"]
    #[inline(always)]
    pub const fn wifi_sync(&self) -> &WIFI_SYNC {
        &self.wifi_sync
    }
    #[doc = "0x44 - Wi-Fi receive configuration at 0x44"]
    #[inline(always)]
    pub const fn wifi_cck_a(&self) -> &WIFI_CCK_A {
        &self.wifi_cck_a
    }
    #[doc = "0x58 - Receiver restart ctrl"]
    #[inline(always)]
    pub const fn restart_ctrl(&self) -> &RESTART_CTRL {
        &self.restart_ctrl
    }
    #[doc = "0x5c - Wi-Fi receive configuration at 0x5c"]
    #[inline(always)]
    pub const fn wifi_agc_a(&self) -> &WIFI_AGC_A {
        &self.wifi_agc_a
    }
    #[doc = "0x7c - Receiver detect"]
    #[inline(always)]
    pub const fn detect(&self) -> &DETECT {
        &self.detect
    }
    #[doc = "0x80 - Receiver target"]
    #[inline(always)]
    pub const fn target(&self) -> &TARGET {
        &self.target
    }
    #[doc = "0x84 - Receiver restart"]
    #[inline(always)]
    pub const fn restart(&self) -> &RESTART {
        &self.restart
    }
    #[doc = "0x8c - Receiver noise floor estimate"]
    #[inline(always)]
    pub const fn noise_floor(&self) -> &NOISE_FLOOR {
        &self.noise_floor
    }
    #[doc = "0x90 - Receiver restart limit"]
    #[inline(always)]
    pub const fn restart_limit(&self) -> &RESTART_LIMIT {
        &self.restart_limit
    }
    #[doc = "0x94 - Receiver gain ctrl"]
    #[inline(always)]
    pub const fn gain_ctrl(&self) -> &GAIN_CTRL {
        &self.gain_ctrl
    }
    #[doc = "0xa4 - Receiver gain table"]
    #[inline(always)]
    pub const fn gain_table(&self) -> &GAIN_TABLE {
        &self.gain_table
    }
    #[doc = "0xcc - Wi-Fi receive configuration at 0xcc"]
    #[inline(always)]
    pub const fn wifi_sense_c(&self) -> &WIFI_SENSE_C {
        &self.wifi_sense_c
    }
    #[doc = "0xd0 - Receiver gain ref"]
    #[inline(always)]
    pub const fn gain_ref(&self) -> &GAIN_REF {
        &self.gain_ref
    }
    #[doc = "0x104 - Wi-Fi receive configuration at 0x104"]
    #[inline(always)]
    pub const fn wifi_cck_b(&self) -> &WIFI_CCK_B {
        &self.wifi_cck_b
    }
    #[doc = "0x124 - Wi-Fi receive configuration at 0x124"]
    #[inline(always)]
    pub const fn wifi_cck_c(&self) -> &WIFI_CCK_C {
        &self.wifi_cck_c
    }
    #[doc = "0x134 - Wi-Fi receive configuration at 0x134"]
    #[inline(always)]
    pub const fn wifi_agc_b(&self) -> &WIFI_AGC_B {
        &self.wifi_agc_b
    }
    #[doc = "0x13c - Wi-Fi receive configuration at 0x13c"]
    #[inline(always)]
    pub const fn wifi_level(&self) -> &WIFI_LEVEL {
        &self.wifi_level
    }
    #[doc = "0x144 - Receiver window"]
    #[inline(always)]
    pub const fn window(&self) -> &WINDOW {
        &self.window
    }
    #[doc = "0x1a0 - Receiver rssi"]
    #[inline(always)]
    pub const fn rssi(&self) -> &RSSI {
        &self.rssi
    }
    #[doc = "0x1a4 - Receiver peak"]
    #[inline(always)]
    pub const fn peak(&self) -> &PEAK {
        &self.peak
    }
    #[doc = "0x400 - Wi-Fi baseband settings"]
    #[inline(always)]
    pub const fn wifi_bb(&self) -> &WIFI_BB {
        &self.wifi_bb
    }
    #[doc = "0x804 - Wi-Fi receive configuration at 0x804"]
    #[inline(always)]
    pub const fn wifi_cck_d(&self) -> &WIFI_CCK_D {
        &self.wifi_cck_d
    }
    #[doc = "0x860 - Wi-Fi receive configuration at 0x860"]
    #[inline(always)]
    pub const fn wifi_rate_a(&self) -> &WIFI_RATE_A {
        &self.wifi_rate_a
    }
    #[doc = "0x87c - Wi-Fi receive configuration at 0x87c"]
    #[inline(always)]
    pub const fn wifi_rate_b(&self) -> &WIFI_RATE_B {
        &self.wifi_rate_b
    }
}
#[doc = "NOISE_FLOOR (r) register accessor: Receiver noise floor estimate\n\nYou can [`read`](crate::Reg::read) this register and get [`noise_floor::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@noise_floor`] module"]
pub type NOISE_FLOOR = crate::Reg<noise_floor::NOISE_FLOOR_SPEC>;
#[doc = "Receiver noise floor estimate"]
pub mod noise_floor;
#[doc = "WIFI_SENSE_A (rw) register accessor: Wi-Fi receive configuration at 0x10\n\nYou can [`read`](crate::Reg::read) this register and get [`wifi_sense_a::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wifi_sense_a::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@wifi_sense_a`] module"]
pub type WIFI_SENSE_A = crate::Reg<wifi_sense_a::WIFI_SENSE_A_SPEC>;
#[doc = "Wi-Fi receive configuration at 0x10"]
pub mod wifi_sense_a;
#[doc = "WIFI_SENSE_B (rw) register accessor: Wi-Fi receive configuration at 0x14\n\nYou can [`read`](crate::Reg::read) this register and get [`wifi_sense_b::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wifi_sense_b::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@wifi_sense_b`] module"]
pub type WIFI_SENSE_B = crate::Reg<wifi_sense_b::WIFI_SENSE_B_SPEC>;
#[doc = "Wi-Fi receive configuration at 0x14"]
pub mod wifi_sense_b;
#[doc = "WIFI_CCK_A (rw) register accessor: Wi-Fi receive configuration at 0x44\n\nYou can [`read`](crate::Reg::read) this register and get [`wifi_cck_a::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wifi_cck_a::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@wifi_cck_a`] module"]
pub type WIFI_CCK_A = crate::Reg<wifi_cck_a::WIFI_CCK_A_SPEC>;
#[doc = "Wi-Fi receive configuration at 0x44"]
pub mod wifi_cck_a;
#[doc = "WIFI_AGC_A (rw) register accessor: Wi-Fi receive configuration at 0x5c\n\nYou can [`read`](crate::Reg::read) this register and get [`wifi_agc_a::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wifi_agc_a::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@wifi_agc_a`] module"]
pub type WIFI_AGC_A = crate::Reg<wifi_agc_a::WIFI_AGC_A_SPEC>;
#[doc = "Wi-Fi receive configuration at 0x5c"]
pub mod wifi_agc_a;
#[doc = "WIFI_SENSE_C (rw) register accessor: Wi-Fi receive configuration at 0xcc\n\nYou can [`read`](crate::Reg::read) this register and get [`wifi_sense_c::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wifi_sense_c::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@wifi_sense_c`] module"]
pub type WIFI_SENSE_C = crate::Reg<wifi_sense_c::WIFI_SENSE_C_SPEC>;
#[doc = "Wi-Fi receive configuration at 0xcc"]
pub mod wifi_sense_c;
#[doc = "WIFI_CCK_B (rw) register accessor: Wi-Fi receive configuration at 0x104\n\nYou can [`read`](crate::Reg::read) this register and get [`wifi_cck_b::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wifi_cck_b::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@wifi_cck_b`] module"]
pub type WIFI_CCK_B = crate::Reg<wifi_cck_b::WIFI_CCK_B_SPEC>;
#[doc = "Wi-Fi receive configuration at 0x104"]
pub mod wifi_cck_b;
#[doc = "WIFI_CCK_C (rw) register accessor: Wi-Fi receive configuration at 0x124\n\nYou can [`read`](crate::Reg::read) this register and get [`wifi_cck_c::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wifi_cck_c::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@wifi_cck_c`] module"]
pub type WIFI_CCK_C = crate::Reg<wifi_cck_c::WIFI_CCK_C_SPEC>;
#[doc = "Wi-Fi receive configuration at 0x124"]
pub mod wifi_cck_c;
#[doc = "WIFI_AGC_B (rw) register accessor: Wi-Fi receive configuration at 0x134\n\nYou can [`read`](crate::Reg::read) this register and get [`wifi_agc_b::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wifi_agc_b::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@wifi_agc_b`] module"]
pub type WIFI_AGC_B = crate::Reg<wifi_agc_b::WIFI_AGC_B_SPEC>;
#[doc = "Wi-Fi receive configuration at 0x134"]
pub mod wifi_agc_b;
#[doc = "WIFI_CCK_D (rw) register accessor: Wi-Fi receive configuration at 0x804\n\nYou can [`read`](crate::Reg::read) this register and get [`wifi_cck_d::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wifi_cck_d::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@wifi_cck_d`] module"]
pub type WIFI_CCK_D = crate::Reg<wifi_cck_d::WIFI_CCK_D_SPEC>;
#[doc = "Wi-Fi receive configuration at 0x804"]
pub mod wifi_cck_d;
#[doc = "WIFI_LEVEL (rw) register accessor: Wi-Fi receive configuration at 0x13c\n\nYou can [`read`](crate::Reg::read) this register and get [`wifi_level::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wifi_level::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@wifi_level`] module"]
pub type WIFI_LEVEL = crate::Reg<wifi_level::WIFI_LEVEL_SPEC>;
#[doc = "Wi-Fi receive configuration at 0x13c"]
pub mod wifi_level;
#[doc = "WIFI_RATE_A (rw) register accessor: Wi-Fi receive configuration at 0x860\n\nYou can [`read`](crate::Reg::read) this register and get [`wifi_rate_a::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wifi_rate_a::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@wifi_rate_a`] module"]
pub type WIFI_RATE_A = crate::Reg<wifi_rate_a::WIFI_RATE_A_SPEC>;
#[doc = "Wi-Fi receive configuration at 0x860"]
pub mod wifi_rate_a;
#[doc = "WIFI_RATE_B (rw) register accessor: Wi-Fi receive configuration at 0x87c\n\nYou can [`read`](crate::Reg::read) this register and get [`wifi_rate_b::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wifi_rate_b::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@wifi_rate_b`] module"]
pub type WIFI_RATE_B = crate::Reg<wifi_rate_b::WIFI_RATE_B_SPEC>;
#[doc = "Wi-Fi receive configuration at 0x87c"]
pub mod wifi_rate_b;
#[doc = "WIFI_BB (rw) register accessor: Wi-Fi baseband settings\n\nYou can [`read`](crate::Reg::read) this register and get [`wifi_bb::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wifi_bb::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@wifi_bb`] module"]
pub type WIFI_BB = crate::Reg<wifi_bb::WIFI_BB_SPEC>;
#[doc = "Wi-Fi baseband settings"]
pub mod wifi_bb;
#[doc = "WIFI_THRESHOLD (rw) register accessor: Wi-Fi AGC threshold\n\nYou can [`read`](crate::Reg::read) this register and get [`wifi_threshold::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wifi_threshold::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@wifi_threshold`] module"]
pub type WIFI_THRESHOLD = crate::Reg<wifi_threshold::WIFI_THRESHOLD_SPEC>;
#[doc = "Wi-Fi AGC threshold"]
pub mod wifi_threshold;
#[doc = "WIFI_SYNC (rw) register accessor: Wi-Fi AGC control\n\nYou can [`read`](crate::Reg::read) this register and get [`wifi_sync::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wifi_sync::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@wifi_sync`] module"]
pub type WIFI_SYNC = crate::Reg<wifi_sync::WIFI_SYNC_SPEC>;
#[doc = "Wi-Fi AGC control"]
pub mod wifi_sync;
#[doc = "RESTART_CTRL (rw) register accessor: Receiver restart ctrl\n\nYou can [`read`](crate::Reg::read) this register and get [`restart_ctrl::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`restart_ctrl::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@restart_ctrl`] module"]
pub type RESTART_CTRL = crate::Reg<restart_ctrl::RESTART_CTRL_SPEC>;
#[doc = "Receiver restart ctrl"]
pub mod restart_ctrl;
#[doc = "DETECT (rw) register accessor: Receiver detect\n\nYou can [`read`](crate::Reg::read) this register and get [`detect::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`detect::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@detect`] module"]
pub type DETECT = crate::Reg<detect::DETECT_SPEC>;
#[doc = "Receiver detect"]
pub mod detect;
#[doc = "GAIN_INDEX (rw) register accessor: Receiver gain selection\n\nYou can [`read`](crate::Reg::read) this register and get [`gain_index::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gain_index::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gain_index`] module"]
pub type GAIN_INDEX = crate::Reg<gain_index::GAIN_INDEX_SPEC>;
#[doc = "Receiver gain selection"]
pub mod gain_index;
#[doc = "WIFI_AGC_MODE (rw) register accessor: Wi-Fi automatic gain control mode\n\nYou can [`read`](crate::Reg::read) this register and get [`wifi_agc_mode::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wifi_agc_mode::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@wifi_agc_mode`] module"]
pub type WIFI_AGC_MODE = crate::Reg<wifi_agc_mode::WIFI_AGC_MODE_SPEC>;
#[doc = "Wi-Fi automatic gain control mode"]
pub mod wifi_agc_mode;
#[doc = "TARGET (rw) register accessor: Receiver target\n\nYou can [`read`](crate::Reg::read) this register and get [`target::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`target::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@target`] module"]
pub type TARGET = crate::Reg<target::TARGET_SPEC>;
#[doc = "Receiver target"]
pub mod target;
#[doc = "RESTART (rw) register accessor: Receiver restart\n\nYou can [`read`](crate::Reg::read) this register and get [`restart::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`restart::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@restart`] module"]
pub type RESTART = crate::Reg<restart::RESTART_SPEC>;
#[doc = "Receiver restart"]
pub mod restart;
#[doc = "RESTART_LIMIT (rw) register accessor: Receiver restart limit\n\nYou can [`read`](crate::Reg::read) this register and get [`restart_limit::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`restart_limit::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@restart_limit`] module"]
pub type RESTART_LIMIT = crate::Reg<restart_limit::RESTART_LIMIT_SPEC>;
#[doc = "Receiver restart limit"]
pub mod restart_limit;
#[doc = "GAIN_CTRL (rw) register accessor: Receiver gain ctrl\n\nYou can [`read`](crate::Reg::read) this register and get [`gain_ctrl::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gain_ctrl::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gain_ctrl`] module"]
pub type GAIN_CTRL = crate::Reg<gain_ctrl::GAIN_CTRL_SPEC>;
#[doc = "Receiver gain ctrl"]
pub mod gain_ctrl;
#[doc = "GAIN_TABLE (rw) register accessor: Receiver gain table\n\nYou can [`read`](crate::Reg::read) this register and get [`gain_table::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gain_table::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gain_table`] module"]
pub type GAIN_TABLE = crate::Reg<gain_table::GAIN_TABLE_SPEC>;
#[doc = "Receiver gain table"]
pub mod gain_table;
#[doc = "GAIN_REF (rw) register accessor: Receiver gain ref\n\nYou can [`read`](crate::Reg::read) this register and get [`gain_ref::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gain_ref::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gain_ref`] module"]
pub type GAIN_REF = crate::Reg<gain_ref::GAIN_REF_SPEC>;
#[doc = "Receiver gain ref"]
pub mod gain_ref;
#[doc = "WINDOW (rw) register accessor: Receiver window\n\nYou can [`read`](crate::Reg::read) this register and get [`window::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`window::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@window`] module"]
pub type WINDOW = crate::Reg<window::WINDOW_SPEC>;
#[doc = "Receiver window"]
pub mod window;
#[doc = "RSSI (rw) register accessor: Receiver rssi\n\nYou can [`read`](crate::Reg::read) this register and get [`rssi::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rssi::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rssi`] module"]
pub type RSSI = crate::Reg<rssi::RSSI_SPEC>;
#[doc = "Receiver rssi"]
pub mod rssi;
#[doc = "PEAK (rw) register accessor: Receiver peak\n\nYou can [`read`](crate::Reg::read) this register and get [`peak::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`peak::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@peak`] module"]
pub type PEAK = crate::Reg<peak::PEAK_SPEC>;
#[doc = "Receiver peak"]
pub mod peak;
