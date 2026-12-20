#[repr(C)]
#[cfg_attr(feature = "impl-register-debug", derive(Debug))]
#[doc = "Register block"]
pub struct RegisterBlock {
    link_ctrl: LINK_CTRL,
    link_version: LINK_VERSION,
    _reserved2: [u8; 0x04],
    int_ena: INT_ENA,
    int_st: INT_ST,
    _reserved4: [u8; 0x04],
    int_ack: INT_ACK,
    native_clk: NATIVE_CLK,
    fine_clk: FINE_CLK,
    rx_desc: RX_DESC,
    _reserved8: [u8; 0x20],
    coex_link: COEX_LINK,
    _reserved9: [u8; 0x14],
    error_status: ERROR_STATUS,
    _reserved10: [u8; 0x0c],
    radio_ctrl: RADIO_CTRL,
    radio_mode: RADIO_MODE,
    radio_table: RADIO_TABLE,
    _reserved13: [u8; 0x04],
    radio_window: RADIO_WINDOW,
    _reserved14: [u8; 0x0c],
    radio_delay: RADIO_DELAY,
    _reserved15: [u8; 0x3c],
    scan_ctrl: SCAN_CTRL,
    _reserved16: [u8; 0x0c],
    event_timing: EVENT_TIMING,
    _reserved17: [u8; 0x08],
    timer_hs: TIMER_HS,
    timer_hus: TIMER_HUS,
    _reserved19: [u8; 0x0c],
    event_start: EVENT_START,
    _reserved20: [u8; 0x1c],
    rx_limits: RX_LIMITS,
    _reserved21: [u8; 0x0c],
    device_list: DEVICE_LIST,
    device_cursor: DEVICE_CURSOR,
    peer_list: PEER_LIST,
    peer_cursor: PEER_CURSOR,
    _reserved25: [u8; 0x08],
    rx_ctrl: RX_CTRL,
    _reserved26: [u8; 0x04],
    coex_le: COEX_LE,
    _reserved27: [u8; 0x1c],
    resolve_list: RESOLVE_LIST,
    resolve_cursor: RESOLVE_CURSOR,
    _reserved29: [u8; 0x8c],
    event_base: EVENT_BASE,
    control_base: CONTROL_BASE,
    list_base: LIST_BASE,
    rx_desc_base: RX_DESC_BASE,
    em_mid: [EM_MID; 14],
    rx_buf_base: [RX_BUF_BASE; 9],
    em_upper: [EM_UPPER; 12],
    _reserved36: [u8; 0x24],
    em_active: EM_ACTIVE,
    _reserved37: [u8; 0x04],
    em_error: EM_ERROR,
    rx_update: RX_UPDATE,
    em_ctrl: EM_CTRL,
    irq_fifo: IRQ_FIFO,
    _reserved41: [u8; 0x0254],
    coex_bt: COEX_BT,
}
impl RegisterBlock {
    #[doc = "0x00 - Bluetooth link layer control"]
    #[inline(always)]
    pub const fn link_ctrl(&self) -> &LINK_CTRL {
        &self.link_ctrl
    }
    #[doc = "0x04 - Bluetooth link layer hardware revision"]
    #[inline(always)]
    pub const fn link_version(&self) -> &LINK_VERSION {
        &self.link_version
    }
    #[doc = "0x0c - Link layer interrupt enables"]
    #[inline(always)]
    pub const fn int_ena(&self) -> &INT_ENA {
        &self.int_ena
    }
    #[doc = "0x10 - Link layer interrupt status"]
    #[inline(always)]
    pub const fn int_st(&self) -> &INT_ST {
        &self.int_st
    }
    #[doc = "0x18 - Link layer interrupt acknowledgement"]
    #[inline(always)]
    pub const fn int_ack(&self) -> &INT_ACK {
        &self.int_ack
    }
    #[doc = "0x1c - Native clock capture"]
    #[inline(always)]
    pub const fn native_clk(&self) -> &NATIVE_CLK {
        &self.native_clk
    }
    #[doc = "0x20 - Native clock phase"]
    #[inline(always)]
    pub const fn fine_clk(&self) -> &FINE_CLK {
        &self.fine_clk
    }
    #[doc = "0x24 - Current receive descriptor"]
    #[inline(always)]
    pub const fn rx_desc(&self) -> &RX_DESC {
        &self.rx_desc
    }
    #[doc = "0x48 - Link priority configuration"]
    #[inline(always)]
    pub const fn coex_link(&self) -> &COEX_LINK {
        &self.coex_link
    }
    #[doc = "0x60 - Controller error status"]
    #[inline(always)]
    pub const fn error_status(&self) -> &ERROR_STATUS {
        &self.error_status
    }
    #[doc = "0x70 - Radio interface control"]
    #[inline(always)]
    pub const fn radio_ctrl(&self) -> &RADIO_CTRL {
        &self.radio_ctrl
    }
    #[doc = "0x74 - Radio interface configuration"]
    #[inline(always)]
    pub const fn radio_mode(&self) -> &RADIO_MODE {
        &self.radio_mode
    }
    #[doc = "0x78 - Radio channel table configuration"]
    #[inline(always)]
    pub const fn radio_table(&self) -> &RADIO_TABLE {
        &self.radio_table
    }
    #[doc = "0x80 - Radio timing for 1M"]
    #[inline(always)]
    pub const fn radio_window(&self) -> &RADIO_WINDOW {
        &self.radio_window
    }
    #[doc = "0x90 - Radio delay for 1M"]
    #[inline(always)]
    pub const fn radio_delay(&self) -> &RADIO_DELAY {
        &self.radio_delay
    }
    #[doc = "0xd0 - Scan configuration"]
    #[inline(always)]
    pub const fn scan_ctrl(&self) -> &SCAN_CTRL {
        &self.scan_ctrl
    }
    #[doc = "0xe0 - Event timing configuration"]
    #[inline(always)]
    pub const fn event_timing(&self) -> &EVENT_TIMING {
        &self.event_timing
    }
    #[doc = "0xec - Fine timer deadline in half slots"]
    #[inline(always)]
    pub const fn timer_hs(&self) -> &TIMER_HS {
        &self.timer_hs
    }
    #[doc = "0xf0 - Fine timer deadline within a half slot"]
    #[inline(always)]
    pub const fn timer_hus(&self) -> &TIMER_HUS {
        &self.timer_hus
    }
    #[doc = "0x100 - Submit an event table entry"]
    #[inline(always)]
    pub const fn event_start(&self) -> &EVENT_START {
        &self.event_start
    }
    #[doc = "0x120 - Receive parameters"]
    #[inline(always)]
    pub const fn rx_limits(&self) -> &RX_LIMITS {
        &self.rx_limits
    }
    #[doc = "0x130 - Device address list"]
    #[inline(always)]
    pub const fn device_list(&self) -> &DEVICE_LIST {
        &self.device_list
    }
    #[doc = "0x134 - Device address list cursor"]
    #[inline(always)]
    pub const fn device_cursor(&self) -> &DEVICE_CURSOR {
        &self.device_cursor
    }
    #[doc = "0x138 - Peer address list"]
    #[inline(always)]
    pub const fn peer_list(&self) -> &PEER_LIST {
        &self.peer_list
    }
    #[doc = "0x13c - Peer address list cursor"]
    #[inline(always)]
    pub const fn peer_cursor(&self) -> &PEER_CURSOR {
        &self.peer_cursor
    }
    #[doc = "0x148 - Receive configuration"]
    #[inline(always)]
    pub const fn rx_ctrl(&self) -> &RX_CTRL {
        &self.rx_ctrl
    }
    #[doc = "0x150 - Low energy coexistence interface"]
    #[inline(always)]
    pub const fn coex_le(&self) -> &COEX_LE {
        &self.coex_le
    }
    #[doc = "0x170 - Resolving list"]
    #[inline(always)]
    pub const fn resolve_list(&self) -> &RESOLVE_LIST {
        &self.resolve_list
    }
    #[doc = "0x174 - Resolving list cursor"]
    #[inline(always)]
    pub const fn resolve_cursor(&self) -> &RESOLVE_CURSOR {
        &self.resolve_cursor
    }
    #[doc = "0x204 - Event table exchange memory mapping"]
    #[inline(always)]
    pub const fn event_base(&self) -> &EVENT_BASE {
        &self.event_base
    }
    #[doc = "0x208 - Link control structures exchange memory mapping"]
    #[inline(always)]
    pub const fn control_base(&self) -> &CONTROL_BASE {
        &self.control_base
    }
    #[doc = "0x20c - Device address lists exchange memory mapping"]
    #[inline(always)]
    pub const fn list_base(&self) -> &LIST_BASE {
        &self.list_base
    }
    #[doc = "0x210 - Receive descriptor exchange memory mapping"]
    #[inline(always)]
    pub const fn rx_desc_base(&self) -> &RX_DESC_BASE {
        &self.rx_desc_base
    }
    #[doc = "0x214..0x24c - Exchange memory mapping for entries 4 through 17"]
    #[inline(always)]
    pub const fn em_mid(&self, n: usize) -> &EM_MID {
        &self.em_mid[n]
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x214..0x24c - Exchange memory mapping for entries 4 through 17"]
    #[inline(always)]
    pub fn em_mid_iter(&self) -> impl Iterator<Item = &EM_MID> {
        self.em_mid.iter()
    }
    #[doc = "0x24c..0x270 - Receive buffer exchange memory mapping"]
    #[inline(always)]
    pub const fn rx_buf_base(&self, n: usize) -> &RX_BUF_BASE {
        &self.rx_buf_base[n]
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x24c..0x270 - Receive buffer exchange memory mapping"]
    #[inline(always)]
    pub fn rx_buf_base_iter(&self) -> impl Iterator<Item = &RX_BUF_BASE> {
        self.rx_buf_base.iter()
    }
    #[doc = "0x270..0x2a0 - Exchange memory mapping for entries 27 through 38"]
    #[inline(always)]
    pub const fn em_upper(&self, n: usize) -> &EM_UPPER {
        &self.em_upper[n]
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x270..0x2a0 - Exchange memory mapping for entries 27 through 38"]
    #[inline(always)]
    pub fn em_upper_iter(&self) -> impl Iterator<Item = &EM_UPPER> {
        self.em_upper.iter()
    }
    #[doc = "0x2c4 - Exchange memory mapping enables"]
    #[inline(always)]
    pub const fn em_active(&self) -> &EM_ACTIVE {
        &self.em_active
    }
    #[doc = "0x2cc - Exchange memory access error"]
    #[inline(always)]
    pub const fn em_error(&self) -> &EM_ERROR {
        &self.em_error
    }
    #[doc = "0x2d0 - Receive descriptor update"]
    #[inline(always)]
    pub const fn rx_update(&self) -> &RX_UPDATE {
        &self.rx_update
    }
    #[doc = "0x2d4 - Exchange memory configuration"]
    #[inline(always)]
    pub const fn em_ctrl(&self) -> &EM_CTRL {
        &self.em_ctrl
    }
    #[doc = "0x2d8 - Link layer interrupt FIFO"]
    #[inline(always)]
    pub const fn irq_fifo(&self) -> &IRQ_FIFO {
        &self.irq_fifo
    }
    #[doc = "0x530 - Bluetooth coexistence interface"]
    #[inline(always)]
    pub const fn coex_bt(&self) -> &COEX_BT {
        &self.coex_bt
    }
}
#[doc = "LINK_CTRL (rw) register accessor: Bluetooth link layer control\n\nYou can [`read`](crate::Reg::read) this register and get [`link_ctrl::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`link_ctrl::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@link_ctrl`] module"]
pub type LINK_CTRL = crate::Reg<link_ctrl::LINK_CTRL_SPEC>;
#[doc = "Bluetooth link layer control"]
pub mod link_ctrl;
#[doc = "LINK_VERSION (r) register accessor: Bluetooth link layer hardware revision\n\nYou can [`read`](crate::Reg::read) this register and get [`link_version::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@link_version`] module"]
pub type LINK_VERSION = crate::Reg<link_version::LINK_VERSION_SPEC>;
#[doc = "Bluetooth link layer hardware revision"]
pub mod link_version;
#[doc = "INT_ENA (rw) register accessor: Link layer interrupt enables\n\nYou can [`read`](crate::Reg::read) this register and get [`int_ena::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`int_ena::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@int_ena`] module"]
pub type INT_ENA = crate::Reg<int_ena::INT_ENA_SPEC>;
#[doc = "Link layer interrupt enables"]
pub mod int_ena;
#[doc = "INT_ST (r) register accessor: Link layer interrupt status\n\nYou can [`read`](crate::Reg::read) this register and get [`int_st::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@int_st`] module"]
pub type INT_ST = crate::Reg<int_st::INT_ST_SPEC>;
#[doc = "Link layer interrupt status"]
pub mod int_st;
#[doc = "INT_ACK (w) register accessor: Link layer interrupt acknowledgement\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`int_ack::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@int_ack`] module"]
pub type INT_ACK = crate::Reg<int_ack::INT_ACK_SPEC>;
#[doc = "Link layer interrupt acknowledgement"]
pub mod int_ack;
#[doc = "NATIVE_CLK (rw) register accessor: Native clock capture\n\nYou can [`read`](crate::Reg::read) this register and get [`native_clk::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`native_clk::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@native_clk`] module"]
pub type NATIVE_CLK = crate::Reg<native_clk::NATIVE_CLK_SPEC>;
#[doc = "Native clock capture"]
pub mod native_clk;
#[doc = "FINE_CLK (r) register accessor: Native clock phase\n\nYou can [`read`](crate::Reg::read) this register and get [`fine_clk::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@fine_clk`] module"]
pub type FINE_CLK = crate::Reg<fine_clk::FINE_CLK_SPEC>;
#[doc = "Native clock phase"]
pub mod fine_clk;
#[doc = "ERROR_STATUS (r) register accessor: Controller error status\n\nYou can [`read`](crate::Reg::read) this register and get [`error_status::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@error_status`] module"]
pub type ERROR_STATUS = crate::Reg<error_status::ERROR_STATUS_SPEC>;
#[doc = "Controller error status"]
pub mod error_status;
#[doc = "COEX_LINK (rw) register accessor: Link priority configuration\n\nYou can [`read`](crate::Reg::read) this register and get [`coex_link::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`coex_link::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@coex_link`] module"]
pub type COEX_LINK = crate::Reg<coex_link::COEX_LINK_SPEC>;
#[doc = "Link priority configuration"]
pub mod coex_link;
#[doc = "RADIO_CTRL (rw) register accessor: Radio interface control\n\nYou can [`read`](crate::Reg::read) this register and get [`radio_ctrl::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`radio_ctrl::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@radio_ctrl`] module"]
pub type RADIO_CTRL = crate::Reg<radio_ctrl::RADIO_CTRL_SPEC>;
#[doc = "Radio interface control"]
pub mod radio_ctrl;
#[doc = "RADIO_MODE (rw) register accessor: Radio interface configuration\n\nYou can [`read`](crate::Reg::read) this register and get [`radio_mode::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`radio_mode::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@radio_mode`] module"]
pub type RADIO_MODE = crate::Reg<radio_mode::RADIO_MODE_SPEC>;
#[doc = "Radio interface configuration"]
pub mod radio_mode;
#[doc = "RADIO_TABLE (rw) register accessor: Radio channel table configuration\n\nYou can [`read`](crate::Reg::read) this register and get [`radio_table::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`radio_table::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@radio_table`] module"]
pub type RADIO_TABLE = crate::Reg<radio_table::RADIO_TABLE_SPEC>;
#[doc = "Radio channel table configuration"]
pub mod radio_table;
#[doc = "RADIO_WINDOW (rw) register accessor: Radio timing for 1M\n\nYou can [`read`](crate::Reg::read) this register and get [`radio_window::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`radio_window::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@radio_window`] module"]
pub type RADIO_WINDOW = crate::Reg<radio_window::RADIO_WINDOW_SPEC>;
#[doc = "Radio timing for 1M"]
pub mod radio_window;
#[doc = "RADIO_DELAY (rw) register accessor: Radio delay for 1M\n\nYou can [`read`](crate::Reg::read) this register and get [`radio_delay::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`radio_delay::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@radio_delay`] module"]
pub type RADIO_DELAY = crate::Reg<radio_delay::RADIO_DELAY_SPEC>;
#[doc = "Radio delay for 1M"]
pub mod radio_delay;
#[doc = "SCAN_CTRL (rw) register accessor: Scan configuration\n\nYou can [`read`](crate::Reg::read) this register and get [`scan_ctrl::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`scan_ctrl::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@scan_ctrl`] module"]
pub type SCAN_CTRL = crate::Reg<scan_ctrl::SCAN_CTRL_SPEC>;
#[doc = "Scan configuration"]
pub mod scan_ctrl;
#[doc = "EVENT_TIMING (rw) register accessor: Event timing configuration\n\nYou can [`read`](crate::Reg::read) this register and get [`event_timing::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`event_timing::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@event_timing`] module"]
pub type EVENT_TIMING = crate::Reg<event_timing::EVENT_TIMING_SPEC>;
#[doc = "Event timing configuration"]
pub mod event_timing;
#[doc = "TIMER_HS (rw) register accessor: Fine timer deadline in half slots\n\nYou can [`read`](crate::Reg::read) this register and get [`timer_hs::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`timer_hs::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@timer_hs`] module"]
pub type TIMER_HS = crate::Reg<timer_hs::TIMER_HS_SPEC>;
#[doc = "Fine timer deadline in half slots"]
pub mod timer_hs;
#[doc = "TIMER_HUS (rw) register accessor: Fine timer deadline within a half slot\n\nYou can [`read`](crate::Reg::read) this register and get [`timer_hus::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`timer_hus::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@timer_hus`] module"]
pub type TIMER_HUS = crate::Reg<timer_hus::TIMER_HUS_SPEC>;
#[doc = "Fine timer deadline within a half slot"]
pub mod timer_hus;
#[doc = "RX_DESC (rw) register accessor: Current receive descriptor\n\nYou can [`read`](crate::Reg::read) this register and get [`rx_desc::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rx_desc::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rx_desc`] module"]
pub type RX_DESC = crate::Reg<rx_desc::RX_DESC_SPEC>;
#[doc = "Current receive descriptor"]
pub mod rx_desc;
#[doc = "EVENT_START (w) register accessor: Submit an event table entry\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`event_start::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@event_start`] module"]
pub type EVENT_START = crate::Reg<event_start::EVENT_START_SPEC>;
#[doc = "Submit an event table entry"]
pub mod event_start;
#[doc = "RX_LIMITS (rw) register accessor: Receive parameters\n\nYou can [`read`](crate::Reg::read) this register and get [`rx_limits::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rx_limits::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rx_limits`] module"]
pub type RX_LIMITS = crate::Reg<rx_limits::RX_LIMITS_SPEC>;
#[doc = "Receive parameters"]
pub mod rx_limits;
#[doc = "DEVICE_LIST (rw) register accessor: Device address list\n\nYou can [`read`](crate::Reg::read) this register and get [`device_list::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`device_list::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@device_list`] module"]
pub type DEVICE_LIST = crate::Reg<device_list::DEVICE_LIST_SPEC>;
#[doc = "Device address list"]
pub mod device_list;
#[doc = "DEVICE_CURSOR (rw) register accessor: Device address list cursor\n\nYou can [`read`](crate::Reg::read) this register and get [`device_cursor::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`device_cursor::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@device_cursor`] module"]
pub type DEVICE_CURSOR = crate::Reg<device_cursor::DEVICE_CURSOR_SPEC>;
#[doc = "Device address list cursor"]
pub mod device_cursor;
#[doc = "PEER_LIST (rw) register accessor: Peer address list\n\nYou can [`read`](crate::Reg::read) this register and get [`peer_list::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`peer_list::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@peer_list`] module"]
pub type PEER_LIST = crate::Reg<peer_list::PEER_LIST_SPEC>;
#[doc = "Peer address list"]
pub mod peer_list;
#[doc = "PEER_CURSOR (rw) register accessor: Peer address list cursor\n\nYou can [`read`](crate::Reg::read) this register and get [`peer_cursor::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`peer_cursor::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@peer_cursor`] module"]
pub type PEER_CURSOR = crate::Reg<peer_cursor::PEER_CURSOR_SPEC>;
#[doc = "Peer address list cursor"]
pub mod peer_cursor;
#[doc = "RX_CTRL (rw) register accessor: Receive configuration\n\nYou can [`read`](crate::Reg::read) this register and get [`rx_ctrl::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rx_ctrl::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rx_ctrl`] module"]
pub type RX_CTRL = crate::Reg<rx_ctrl::RX_CTRL_SPEC>;
#[doc = "Receive configuration"]
pub mod rx_ctrl;
#[doc = "RESOLVE_LIST (rw) register accessor: Resolving list\n\nYou can [`read`](crate::Reg::read) this register and get [`resolve_list::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`resolve_list::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@resolve_list`] module"]
pub type RESOLVE_LIST = crate::Reg<resolve_list::RESOLVE_LIST_SPEC>;
#[doc = "Resolving list"]
pub mod resolve_list;
#[doc = "RESOLVE_CURSOR (rw) register accessor: Resolving list cursor\n\nYou can [`read`](crate::Reg::read) this register and get [`resolve_cursor::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`resolve_cursor::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@resolve_cursor`] module"]
pub type RESOLVE_CURSOR = crate::Reg<resolve_cursor::RESOLVE_CURSOR_SPEC>;
#[doc = "Resolving list cursor"]
pub mod resolve_cursor;
#[doc = "EVENT_BASE (rw) register accessor: Event table exchange memory mapping\n\nYou can [`read`](crate::Reg::read) this register and get [`event_base::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`event_base::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@event_base`] module"]
pub type EVENT_BASE = crate::Reg<event_base::EVENT_BASE_SPEC>;
#[doc = "Event table exchange memory mapping"]
pub mod event_base;
#[doc = "CONTROL_BASE (rw) register accessor: Link control structures exchange memory mapping\n\nYou can [`read`](crate::Reg::read) this register and get [`control_base::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`control_base::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@control_base`] module"]
pub type CONTROL_BASE = crate::Reg<control_base::CONTROL_BASE_SPEC>;
#[doc = "Link control structures exchange memory mapping"]
pub mod control_base;
#[doc = "LIST_BASE (rw) register accessor: Device address lists exchange memory mapping\n\nYou can [`read`](crate::Reg::read) this register and get [`list_base::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`list_base::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@list_base`] module"]
pub type LIST_BASE = crate::Reg<list_base::LIST_BASE_SPEC>;
#[doc = "Device address lists exchange memory mapping"]
pub mod list_base;
#[doc = "COEX_LE (rw) register accessor: Low energy coexistence interface\n\nYou can [`read`](crate::Reg::read) this register and get [`coex_le::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`coex_le::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@coex_le`] module"]
pub type COEX_LE = crate::Reg<coex_le::COEX_LE_SPEC>;
#[doc = "Low energy coexistence interface"]
pub mod coex_le;
#[doc = "RX_DESC_BASE (rw) register accessor: Receive descriptor exchange memory mapping\n\nYou can [`read`](crate::Reg::read) this register and get [`rx_desc_base::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rx_desc_base::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rx_desc_base`] module"]
pub type RX_DESC_BASE = crate::Reg<rx_desc_base::RX_DESC_BASE_SPEC>;
#[doc = "Receive descriptor exchange memory mapping"]
pub mod rx_desc_base;
#[doc = "EM_MID (rw) register accessor: Exchange memory mapping for entries 4 through 17\n\nYou can [`read`](crate::Reg::read) this register and get [`em_mid::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`em_mid::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@em_mid`] module"]
pub type EM_MID = crate::Reg<em_mid::EM_MID_SPEC>;
#[doc = "Exchange memory mapping for entries 4 through 17"]
pub mod em_mid;
#[doc = "RX_BUF_BASE (rw) register accessor: Receive buffer exchange memory mapping\n\nYou can [`read`](crate::Reg::read) this register and get [`rx_buf_base::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rx_buf_base::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rx_buf_base`] module"]
pub type RX_BUF_BASE = crate::Reg<rx_buf_base::RX_BUF_BASE_SPEC>;
#[doc = "Receive buffer exchange memory mapping"]
pub mod rx_buf_base;
#[doc = "EM_UPPER (rw) register accessor: Exchange memory mapping for entries 27 through 38\n\nYou can [`read`](crate::Reg::read) this register and get [`em_upper::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`em_upper::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@em_upper`] module"]
pub type EM_UPPER = crate::Reg<em_upper::EM_UPPER_SPEC>;
#[doc = "Exchange memory mapping for entries 27 through 38"]
pub mod em_upper;
#[doc = "EM_ACTIVE (rw) register accessor: Exchange memory mapping enables\n\nYou can [`read`](crate::Reg::read) this register and get [`em_active::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`em_active::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@em_active`] module"]
pub type EM_ACTIVE = crate::Reg<em_active::EM_ACTIVE_SPEC>;
#[doc = "Exchange memory mapping enables"]
pub mod em_active;
#[doc = "EM_ERROR (r) register accessor: Exchange memory access error\n\nYou can [`read`](crate::Reg::read) this register and get [`em_error::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@em_error`] module"]
pub type EM_ERROR = crate::Reg<em_error::EM_ERROR_SPEC>;
#[doc = "Exchange memory access error"]
pub mod em_error;
#[doc = "RX_UPDATE (r) register accessor: Receive descriptor update\n\nYou can [`read`](crate::Reg::read) this register and get [`rx_update::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rx_update`] module"]
pub type RX_UPDATE = crate::Reg<rx_update::RX_UPDATE_SPEC>;
#[doc = "Receive descriptor update"]
pub mod rx_update;
#[doc = "EM_CTRL (rw) register accessor: Exchange memory configuration\n\nYou can [`read`](crate::Reg::read) this register and get [`em_ctrl::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`em_ctrl::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@em_ctrl`] module"]
pub type EM_CTRL = crate::Reg<em_ctrl::EM_CTRL_SPEC>;
#[doc = "Exchange memory configuration"]
pub mod em_ctrl;
#[doc = "IRQ_FIFO (rw) register accessor: Link layer interrupt FIFO\n\nYou can [`read`](crate::Reg::read) this register and get [`irq_fifo::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`irq_fifo::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@irq_fifo`] module"]
pub type IRQ_FIFO = crate::Reg<irq_fifo::IRQ_FIFO_SPEC>;
#[doc = "Link layer interrupt FIFO"]
pub mod irq_fifo;
#[doc = "COEX_BT (rw) register accessor: Bluetooth coexistence interface\n\nYou can [`read`](crate::Reg::read) this register and get [`coex_bt::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`coex_bt::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@coex_bt`] module"]
pub type COEX_BT = crate::Reg<coex_bt::COEX_BT_SPEC>;
#[doc = "Bluetooth coexistence interface"]
pub mod coex_bt;
