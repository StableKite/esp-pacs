#[repr(C)]
#[cfg_attr(feature = "impl-register-debug", derive(Debug))]
#[doc = "Register block"]
pub struct RegisterBlock {
    filter_bank: [FILTER_BANK; 2],
    rx_buf_cfg: RX_BUF_CFG,
    rx_ctrl: RX_CTRL,
    rx_dma_list: RX_DMA_LIST,
    _reserved4: [u8; 0x08],
    rx_options: RX_OPTIONS,
    rx_beacon: RX_BEACON,
    _reserved6: [u8; 0x04],
    rx_end: RX_END,
    _reserved7: [u8; 0x2c],
    filter_control: [FILTER_CONTROL; 4],
    beacon_dump: BEACON_DUMP,
    _reserved9: [u8; 0x14],
    rx_ctrl_filter: [RX_CTRL_FILTER; 4],
    _reserved10: [u8; 0x01a8],
    rx_stats_ctrl: RX_STATS_CTRL,
    _reserved11: [u8; 0x04],
    rx_stats: [RX_STATS; 7],
    _reserved12: [u8; 0x04],
    rx_other: RX_OTHER,
    _reserved13: [u8; 0x30],
    rx_info_e: RX_INFO_E,
    rx_info_d: RX_INFO_D,
    rx_info_c: RX_INFO_C,
    _reserved16: [u8; 0x04e0],
    crypto_control: CRYPTO_CONTROL,
    _reserved17: [u8; 0x03e8],
    mac_control: MAC_CONTROL,
    _reserved18: [u8; 0x0c],
    mac_clock: MAC_CLOCK,
    _reserved19: [u8; 0x04],
    bt_rx_config: BT_RX_CONFIG,
    _reserved20: [u8; 0x18],
    mac_int_enable: MAC_INT_ENABLE,
    _reserved21: [u8; 0x04],
    mac_interrupt: MAC_INTERRUPT,
    _reserved22: [u8; 0x18],
    rx_dma_end: RX_DMA_END,
    rx_dma_start: RX_DMA_START,
    rx_dma_region: RX_DMA_REGION,
    _reserved25: [u8; 0x04],
    rx_timing: RX_TIMING,
    _reserved26: [u8; 0x04],
    mac_rx_setup: MAC_RX_SETUP,
    mac_rx_mode: MAC_RX_MODE,
    _reserved28: [u8; 0x24],
    ctrl: CTRL,
    txq_state: TXQ_STATE,
    _reserved30: [u8; 0x30],
    tx_slot_config: [TX_SLOT_CONFIG; 5],
    _reserved31: [u8; 0x08],
    mac_start: MAC_START,
    _reserved32: [u8; 0x38],
    rx_info_a: RX_INFO_A,
    rx_info_b: RX_INFO_B,
    _reserved34: [u8; 0x0470],
    plcp1: (),
    _reserved35: [u8; 0x04],
    tx_pti: (),
    _reserved36: [u8; 0x04],
    ht_sig: (),
    _reserved37: [u8; 0x10],
    ht_unknown: (),
    _reserved38: [u8; 0x04],
    plcp2: (),
    _reserved39: [u8; 0x04],
    duration: (),
    _reserved40: [u8; 0x08],
    pmd: (),
    _reserved41: [u8; 0x0210],
    crypto_key_slot: [CRYPTO_KEY_SLOT; 25],
    _reserved42: [u8; 0x0818],
    mac_time: MAC_TIME,
    _reserved43: [u8; 0x08],
    tsf_ctrl: TSF_CTRL,
    tsf_load_low: TSF_LOAD_LOW,
    tsf_load_high: TSF_LOAD_HIGH,
    tsf_time_low: TSF_TIME_LOW,
    tsf_time_high: TSF_TIME_HIGH,
    tbtt_start: TBTT_START,
    _reserved49: [u8; 0x04],
    tsf_cfg: (),
    _reserved50: [u8; 0x08],
    tbtt_cfg: (),
    _reserved51: [u8; 0x2c],
    tsf_timer_cfg: (),
    _reserved52: [u8; 0x04],
    tsf_timer_target: (),
    _reserved53: [u8; 0x24],
    coex_config: COEX_CONFIG,
    _reserved54: [u8; 0x10],
    coex_wait_a: COEX_WAIT_A,
    coex_wait_b: COEX_WAIT_B,
    _reserved56: [u8; 0x60],
    coex_timer11: COEX_TIMER11,
    _reserved57: [u8; 0x0c],
    pwr_int_enable: PWR_INT_ENABLE,
    _reserved58: [u8; 0x04],
    pwr_interrupt: PWR_INTERRUPT,
}
impl RegisterBlock {
    #[doc = "0x00..0x80 - Filter banks for frame reception. Bank zero is for the BSSID and bank one for the RA. Each filter bank has registers for four interfaces."]
    #[inline(always)]
    pub const fn filter_bank(&self, n: usize) -> &FILTER_BANK {
        &self.filter_bank[n]
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x00..0x80 - Filter banks for frame reception. Bank zero is for the BSSID and bank one for the RA. Each filter bank has registers for four interfaces."]
    #[inline(always)]
    pub fn filter_bank_iter(&self) -> impl Iterator<Item = &FILTER_BANK> {
        self.filter_bank.iter()
    }
    #[doc = "0x80 - Receive buffer configuration"]
    #[inline(always)]
    pub const fn rx_buf_cfg(&self) -> &RX_BUF_CFG {
        &self.rx_buf_cfg
    }
    #[doc = "0x84 - Controls the reception of frames"]
    #[inline(always)]
    pub const fn rx_ctrl(&self) -> &RX_CTRL {
        &self.rx_ctrl
    }
    #[doc = "0x88..0x94 - RX_DMA_LIST"]
    #[inline(always)]
    pub const fn rx_dma_list(&self) -> &RX_DMA_LIST {
        &self.rx_dma_list
    }
    #[doc = "0x9c - Receive configuration"]
    #[inline(always)]
    pub const fn rx_options(&self) -> &RX_OPTIONS {
        &self.rx_options
    }
    #[doc = "0xa0 - Beacon filter control"]
    #[inline(always)]
    pub const fn rx_beacon(&self) -> &RX_BEACON {
        &self.rx_beacon
    }
    #[doc = "0xa8 - Receive end state"]
    #[inline(always)]
    pub const fn rx_end(&self) -> &RX_END {
        &self.rx_end
    }
    #[doc = "0xd8..0xe8 - Controls the RX filter for an interface"]
    #[inline(always)]
    pub const fn filter_control(&self, n: usize) -> &FILTER_CONTROL {
        &self.filter_control[n]
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0xd8..0xe8 - Controls the RX filter for an interface"]
    #[inline(always)]
    pub fn filter_control_iter(&self) -> impl Iterator<Item = &FILTER_CONTROL> {
        self.filter_control.iter()
    }
    #[doc = "0xe8 - Beacon delivery control"]
    #[inline(always)]
    pub const fn beacon_dump(&self) -> &BEACON_DUMP {
        &self.beacon_dump
    }
    #[doc = "0x100..0x110 - Configures which control frames pass the RX filter. Setting a bit lets that frame type pass the filter."]
    #[inline(always)]
    pub const fn rx_ctrl_filter(&self, n: usize) -> &RX_CTRL_FILTER {
        &self.rx_ctrl_filter[n]
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x100..0x110 - Configures which control frames pass the RX filter. Setting a bit lets that frame type pass the filter."]
    #[inline(always)]
    pub fn rx_ctrl_filter_iter(&self) -> impl Iterator<Item = &RX_CTRL_FILTER> {
        self.rx_ctrl_filter.iter()
    }
    #[doc = "0x2b8 - MAC configuration at 0x2b8"]
    #[inline(always)]
    pub const fn rx_stats_ctrl(&self) -> &RX_STATS_CTRL {
        &self.rx_stats_ctrl
    }
    #[doc = "0x2c0..0x2dc - Receive statistics in hardware order"]
    #[inline(always)]
    pub const fn rx_stats(&self, n: usize) -> &RX_STATS {
        &self.rx_stats[n]
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x2c0..0x2dc - Receive statistics in hardware order"]
    #[inline(always)]
    pub fn rx_stats_iter(&self) -> impl Iterator<Item = &RX_STATS> {
        self.rx_stats.iter()
    }
    #[doc = "0x2e0 - Other receive events"]
    #[inline(always)]
    pub const fn rx_other(&self) -> &RX_OTHER {
        &self.rx_other
    }
    #[doc = "0x314 - Receive end information 4"]
    #[inline(always)]
    pub const fn rx_info_e(&self) -> &RX_INFO_E {
        &self.rx_info_e
    }
    #[doc = "0x318 - Receive end information 3"]
    #[inline(always)]
    pub const fn rx_info_d(&self) -> &RX_INFO_D {
        &self.rx_info_d
    }
    #[doc = "0x31c - Receive end information 2"]
    #[inline(always)]
    pub const fn rx_info_c(&self) -> &RX_INFO_C {
        &self.rx_info_c
    }
    #[doc = "0x800..0x818 - Control registers for hardware crypto"]
    #[inline(always)]
    pub const fn crypto_control(&self) -> &CRYPTO_CONTROL {
        &self.crypto_control
    }
    #[doc = "0xc00 - MAC enable control"]
    #[inline(always)]
    pub const fn mac_control(&self) -> &MAC_CONTROL {
        &self.mac_control
    }
    #[doc = "0xc10 - MAC clock configuration"]
    #[inline(always)]
    pub const fn mac_clock(&self) -> &MAC_CLOCK {
        &self.mac_clock
    }
    #[doc = "0xc18 - Shared MAC configuration for Bluetooth reception"]
    #[inline(always)]
    pub const fn bt_rx_config(&self) -> &BT_RX_CONFIG {
        &self.bt_rx_config
    }
    #[doc = "0xc34 - MAC interrupt enable"]
    #[inline(always)]
    pub const fn mac_int_enable(&self) -> &MAC_INT_ENABLE {
        &self.mac_int_enable
    }
    #[doc = "0xc3c..0xc44 - Status and clear for the WIFI_MAC interrupt"]
    #[inline(always)]
    pub const fn mac_interrupt(&self) -> &MAC_INTERRUPT {
        &self.mac_interrupt
    }
    #[doc = "0xc5c - Upper limit of the receive DMA memory window"]
    #[inline(always)]
    pub const fn rx_dma_end(&self) -> &RX_DMA_END {
        &self.rx_dma_end
    }
    #[doc = "0xc60 - Lower limit of the receive DMA memory window"]
    #[inline(always)]
    pub const fn rx_dma_start(&self) -> &RX_DMA_START {
        &self.rx_dma_start
    }
    #[doc = "0xc64 - High address bits of the receive DMA memory window"]
    #[inline(always)]
    pub const fn rx_dma_region(&self) -> &RX_DMA_REGION {
        &self.rx_dma_region
    }
    #[doc = "0xc6c - MAC timing configuration"]
    #[inline(always)]
    pub const fn rx_timing(&self) -> &RX_TIMING {
        &self.rx_timing
    }
    #[doc = "0xc74 - MAC receive configuration"]
    #[inline(always)]
    pub const fn mac_rx_setup(&self) -> &MAC_RX_SETUP {
        &self.mac_rx_setup
    }
    #[doc = "0xc78 - MAC receive mode"]
    #[inline(always)]
    pub const fn mac_rx_mode(&self) -> &MAC_RX_MODE {
        &self.mac_rx_mode
    }
    #[doc = "0xca0 - MAC startup control"]
    #[inline(always)]
    pub const fn ctrl(&self) -> &CTRL {
        &self.ctrl
    }
    #[doc = "0xca4..0xcb4 - State of transmission queues"]
    #[inline(always)]
    pub const fn txq_state(&self) -> &TXQ_STATE {
        &self.txq_state
    }
    #[doc = "0xce4..0xd0c - Used to configure the TX slot."]
    #[inline(always)]
    pub const fn tx_slot_config(&self, n: usize) -> &TX_SLOT_CONFIG {
        &self.tx_slot_config[n]
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0xce4..0xd0c - Used to configure the TX slot."]
    #[inline(always)]
    pub fn tx_slot_config_iter(&self) -> impl Iterator<Item = &TX_SLOT_CONFIG> {
        self.tx_slot_config.iter()
    }
    #[doc = "0xd14 - MAC startup"]
    #[inline(always)]
    pub const fn mac_start(&self) -> &MAC_START {
        &self.mac_start
    }
    #[doc = "0xd50 - Receive end information 0"]
    #[inline(always)]
    pub const fn rx_info_a(&self) -> &RX_INFO_A {
        &self.rx_info_a
    }
    #[doc = "0xd54 - Receive end information 1"]
    #[inline(always)]
    pub const fn rx_info_b(&self) -> &RX_INFO_B {
        &self.rx_info_b
    }
    #[doc = "0x11c8..0x11dc - PLCP1"]
    #[inline(always)]
    pub const fn plcp1(&self, n: usize) -> &PLCP1 {
        #[allow(clippy::no_effect)]
        [(); 5][n];
        unsafe {
            &*core::ptr::from_ref(self)
                .cast::<u8>()
                .add(4552)
                .add(76 * n)
                .cast()
        }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x11c8..0x11dc - PLCP1"]
    #[inline(always)]
    pub fn plcp1_iter(&self) -> impl Iterator<Item = &PLCP1> {
        (0..5).map(move |n| unsafe {
            &*core::ptr::from_ref(self)
                .cast::<u8>()
                .add(4552)
                .add(76 * n)
                .cast()
        })
    }
    #[doc = "0x11cc..0x11e0 - Coexistence priorities of the TX slot, written by hal_set_tx_pti"]
    #[inline(always)]
    pub const fn tx_pti(&self, n: usize) -> &TX_PTI {
        #[allow(clippy::no_effect)]
        [(); 5][n];
        unsafe {
            &*core::ptr::from_ref(self)
                .cast::<u8>()
                .add(4556)
                .add(76 * n)
                .cast()
        }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x11cc..0x11e0 - Coexistence priorities of the TX slot, written by hal_set_tx_pti"]
    #[inline(always)]
    pub fn tx_pti_iter(&self) -> impl Iterator<Item = &TX_PTI> {
        (0..5).map(move |n| unsafe {
            &*core::ptr::from_ref(self)
                .cast::<u8>()
                .add(4556)
                .add(76 * n)
                .cast()
        })
    }
    #[doc = "0x11d0..0x11e4 - HT-SIG field in HT preamble"]
    #[inline(always)]
    pub const fn ht_sig(&self, n: usize) -> &HT_SIG {
        #[allow(clippy::no_effect)]
        [(); 5][n];
        unsafe {
            &*core::ptr::from_ref(self)
                .cast::<u8>()
                .add(4560)
                .add(76 * n)
                .cast()
        }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x11d0..0x11e4 - HT-SIG field in HT preamble"]
    #[inline(always)]
    pub fn ht_sig_iter(&self) -> impl Iterator<Item = &HT_SIG> {
        (0..5).map(move |n| unsafe {
            &*core::ptr::from_ref(self)
                .cast::<u8>()
                .add(4560)
                .add(76 * n)
                .cast()
        })
    }
    #[doc = "0x11e0..0x11f4 - exact meaning and name unknown, related to HT"]
    #[inline(always)]
    pub const fn ht_unknown(&self, n: usize) -> &HT_UNKNOWN {
        #[allow(clippy::no_effect)]
        [(); 5][n];
        unsafe {
            &*core::ptr::from_ref(self)
                .cast::<u8>()
                .add(4576)
                .add(76 * n)
                .cast()
        }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x11e0..0x11f4 - exact meaning and name unknown, related to HT"]
    #[inline(always)]
    pub fn ht_unknown_iter(&self) -> impl Iterator<Item = &HT_UNKNOWN> {
        (0..5).map(move |n| unsafe {
            &*core::ptr::from_ref(self)
                .cast::<u8>()
                .add(4576)
                .add(76 * n)
                .cast()
        })
    }
    #[doc = "0x11e4..0x11f8 - PLCP2"]
    #[inline(always)]
    pub const fn plcp2(&self, n: usize) -> &PLCP2 {
        #[allow(clippy::no_effect)]
        [(); 5][n];
        unsafe {
            &*core::ptr::from_ref(self)
                .cast::<u8>()
                .add(4580)
                .add(76 * n)
                .cast()
        }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x11e4..0x11f8 - PLCP2"]
    #[inline(always)]
    pub fn plcp2_iter(&self) -> impl Iterator<Item = &PLCP2> {
        (0..5).map(move |n| unsafe {
            &*core::ptr::from_ref(self)
                .cast::<u8>()
                .add(4580)
                .add(76 * n)
                .cast()
        })
    }
    #[doc = "0x11e8..0x11fc - duration of the frame exchange"]
    #[inline(always)]
    pub const fn duration(&self, n: usize) -> &DURATION {
        #[allow(clippy::no_effect)]
        [(); 5][n];
        unsafe {
            &*core::ptr::from_ref(self)
                .cast::<u8>()
                .add(4584)
                .add(76 * n)
                .cast()
        }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x11e8..0x11fc - duration of the frame exchange"]
    #[inline(always)]
    pub fn duration_iter(&self) -> impl Iterator<Item = &DURATION> {
        (0..5).map(move |n| unsafe {
            &*core::ptr::from_ref(self)
                .cast::<u8>()
                .add(4584)
                .add(76 * n)
                .cast()
        })
    }
    #[doc = "0x11f0..0x1204 - TX result of the slot, read by hal_mac_get_txq_pmd"]
    #[inline(always)]
    pub const fn pmd(&self, n: usize) -> &PMD {
        #[allow(clippy::no_effect)]
        [(); 5][n];
        unsafe {
            &*core::ptr::from_ref(self)
                .cast::<u8>()
                .add(4592)
                .add(76 * n)
                .cast()
        }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x11f0..0x1204 - TX result of the slot, read by hal_mac_get_txq_pmd"]
    #[inline(always)]
    pub fn pmd_iter(&self) -> impl Iterator<Item = &PMD> {
        (0..5).map(move |n| unsafe {
            &*core::ptr::from_ref(self)
                .cast::<u8>()
                .add(4592)
                .add(76 * n)
                .cast()
        })
    }
    #[doc = "0x1400..0x17e8 - Cryptographic keys for MPDU encapsulation and decapsulation"]
    #[inline(always)]
    pub const fn crypto_key_slot(&self, n: usize) -> &CRYPTO_KEY_SLOT {
        &self.crypto_key_slot[n]
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x1400..0x17e8 - Cryptographic keys for MPDU encapsulation and decapsulation"]
    #[inline(always)]
    pub fn crypto_key_slot_iter(&self) -> impl Iterator<Item = &CRYPTO_KEY_SLOT> {
        self.crypto_key_slot.iter()
    }
    #[doc = "0x2000 - Current value of the MAC timer"]
    #[inline(always)]
    pub const fn mac_time(&self) -> &MAC_TIME {
        &self.mac_time
    }
    #[doc = "0x200c - Control for the per-interface TSF counters. Written by tsf_hal_get_counter_value, tsf_hal_set_counter_value and tsf_hal_set_tbtt_start_time."]
    #[inline(always)]
    pub const fn tsf_ctrl(&self) -> &TSF_CTRL {
        &self.tsf_ctrl
    }
    #[doc = "0x2010 - Low word of the value loaded into a TSF counter"]
    #[inline(always)]
    pub const fn tsf_load_low(&self) -> &TSF_LOAD_LOW {
        &self.tsf_load_low
    }
    #[doc = "0x2014 - High word of the value loaded into a TSF counter"]
    #[inline(always)]
    pub const fn tsf_load_high(&self) -> &TSF_LOAD_HIGH {
        &self.tsf_load_high
    }
    #[doc = "0x2018 - Low word of the latched TSF counter"]
    #[inline(always)]
    pub const fn tsf_time_low(&self) -> &TSF_TIME_LOW {
        &self.tsf_time_low
    }
    #[doc = "0x201c - High word of the latched TSF counter"]
    #[inline(always)]
    pub const fn tsf_time_high(&self) -> &TSF_TIME_HIGH {
        &self.tsf_time_high
    }
    #[doc = "0x2020 - TBTT start time, loaded into an interface with TSF_CTRL.LOAD_TBTT_START"]
    #[inline(always)]
    pub const fn tbtt_start(&self) -> &TBTT_START {
        &self.tbtt_start
    }
    #[doc = "0x2028..0x2038 - TSF and TBTT configuration of an interface"]
    #[inline(always)]
    pub const fn tsf_cfg(&self, n: usize) -> &TSF_CFG {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe {
            &*core::ptr::from_ref(self)
                .cast::<u8>()
                .add(8232)
                .add(12 * n)
                .cast()
        }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x2028..0x2038 - TSF and TBTT configuration of an interface"]
    #[inline(always)]
    pub fn tsf_cfg_iter(&self) -> impl Iterator<Item = &TSF_CFG> {
        (0..4).map(move |n| unsafe {
            &*core::ptr::from_ref(self)
                .cast::<u8>()
                .add(8232)
                .add(12 * n)
                .cast()
        })
    }
    #[doc = "0x2030..0x2040 - TBTT interval and early time of an interface"]
    #[inline(always)]
    pub const fn tbtt_cfg(&self, n: usize) -> &TBTT_CFG {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe {
            &*core::ptr::from_ref(self)
                .cast::<u8>()
                .add(8240)
                .add(12 * n)
                .cast()
        }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x2030..0x2040 - TBTT interval and early time of an interface"]
    #[inline(always)]
    pub fn tbtt_cfg_iter(&self) -> impl Iterator<Item = &TBTT_CFG> {
        (0..4).map(move |n| unsafe {
            &*core::ptr::from_ref(self)
                .cast::<u8>()
                .add(8240)
                .add(12 * n)
                .cast()
        })
    }
    #[doc = "0x205c..0x206c - Configuration of a TSF timer"]
    #[inline(always)]
    pub const fn tsf_timer_cfg(&self, n: usize) -> &TSF_TIMER_CFG {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe {
            &*core::ptr::from_ref(self)
                .cast::<u8>()
                .add(8284)
                .add(8 * n)
                .cast()
        }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x205c..0x206c - Configuration of a TSF timer"]
    #[inline(always)]
    pub fn tsf_timer_cfg_iter(&self) -> impl Iterator<Item = &TSF_TIMER_CFG> {
        (0..4).map(move |n| unsafe {
            &*core::ptr::from_ref(self)
                .cast::<u8>()
                .add(8284)
                .add(8 * n)
                .cast()
        })
    }
    #[doc = "0x2060..0x2070 - Target of a TSF timer, written by tsf_hal_set_timer_target"]
    #[inline(always)]
    pub const fn tsf_timer_target(&self, n: usize) -> &TSF_TIMER_TARGET {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe {
            &*core::ptr::from_ref(self)
                .cast::<u8>()
                .add(8288)
                .add(8 * n)
                .cast()
        }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x2060..0x2070 - Target of a TSF timer, written by tsf_hal_set_timer_target"]
    #[inline(always)]
    pub fn tsf_timer_target_iter(&self) -> impl Iterator<Item = &TSF_TIMER_TARGET> {
        (0..4).map(move |n| unsafe {
            &*core::ptr::from_ref(self)
                .cast::<u8>()
                .add(8288)
                .add(8 * n)
                .cast()
        })
    }
    #[doc = "0x2084 - Coexistence priority configuration"]
    #[inline(always)]
    pub const fn coex_config(&self) -> &COEX_CONFIG {
        &self.coex_config
    }
    #[doc = "0x2098 - Coexistence wait timing"]
    #[inline(always)]
    pub const fn coex_wait_a(&self) -> &COEX_WAIT_A {
        &self.coex_wait_a
    }
    #[doc = "0x209c - Coexistence wait timing and window"]
    #[inline(always)]
    pub const fn coex_wait_b(&self) -> &COEX_WAIT_B {
        &self.coex_wait_b
    }
    #[doc = "0x2100 - Coexistence timer 11 control"]
    #[inline(always)]
    pub const fn coex_timer11(&self) -> &COEX_TIMER11 {
        &self.coex_timer11
    }
    #[doc = "0x2110 - Interrupt enable for the WIFI_PWR interrupt. TBTT of interface n is bit (4 - n), TSF timer n is bit (8 - n)."]
    #[inline(always)]
    pub const fn pwr_int_enable(&self) -> &PWR_INT_ENABLE {
        &self.pwr_int_enable
    }
    #[doc = "0x2118..0x2120 - Status and clear for the WIFI_PWR interrupt"]
    #[inline(always)]
    pub const fn pwr_interrupt(&self) -> &PWR_INTERRUPT {
        &self.pwr_interrupt
    }
}
#[doc = "Filter banks for frame reception. Bank zero is for the BSSID and bank one for the RA. Each filter bank has registers for four interfaces."]
pub use self::filter_bank::FILTER_BANK;
#[doc = r"Cluster"]
#[doc = "Filter banks for frame reception. Bank zero is for the BSSID and bank one for the RA. Each filter bank has registers for four interfaces."]
pub mod filter_bank;
#[doc = "RX_CTRL (rw) register accessor: Controls the reception of frames\n\nYou can [`read`](crate::Reg::read) this register and get [`rx_ctrl::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rx_ctrl::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rx_ctrl`] module"]
pub type RX_CTRL = crate::Reg<rx_ctrl::RX_CTRL_SPEC>;
#[doc = "Controls the reception of frames"]
pub mod rx_ctrl;
#[doc = "RX_DMA_LIST"]
pub use self::rx_dma_list::RX_DMA_LIST;
#[doc = r"Cluster"]
#[doc = "RX_DMA_LIST"]
pub mod rx_dma_list;
#[doc = "FILTER_CONTROL (rw) register accessor: Controls the RX filter for an interface\n\nYou can [`read`](crate::Reg::read) this register and get [`filter_control::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`filter_control::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@filter_control`] module"]
pub type FILTER_CONTROL = crate::Reg<filter_control::FILTER_CONTROL_SPEC>;
#[doc = "Controls the RX filter for an interface"]
pub mod filter_control;
#[doc = "RX_CTRL_FILTER (rw) register accessor: Configures which control frames pass the RX filter. Setting a bit lets that frame type pass the filter.\n\nYou can [`read`](crate::Reg::read) this register and get [`rx_ctrl_filter::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rx_ctrl_filter::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rx_ctrl_filter`] module"]
pub type RX_CTRL_FILTER = crate::Reg<rx_ctrl_filter::RX_CTRL_FILTER_SPEC>;
#[doc = "Configures which control frames pass the RX filter. Setting a bit lets that frame type pass the filter."]
pub mod rx_ctrl_filter;
#[doc = "RX_BEACON (rw) register accessor: Beacon filter control\n\nYou can [`read`](crate::Reg::read) this register and get [`rx_beacon::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rx_beacon::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rx_beacon`] module"]
pub type RX_BEACON = crate::Reg<rx_beacon::RX_BEACON_SPEC>;
#[doc = "Beacon filter control"]
pub mod rx_beacon;
#[doc = "RX_END (r) register accessor: Receive end state\n\nYou can [`read`](crate::Reg::read) this register and get [`rx_end::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rx_end`] module"]
pub type RX_END = crate::Reg<rx_end::RX_END_SPEC>;
#[doc = "Receive end state"]
pub mod rx_end;
#[doc = "RX_STATS (r) register accessor: Receive statistics in hardware order\n\nYou can [`read`](crate::Reg::read) this register and get [`rx_stats::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rx_stats`] module"]
pub type RX_STATS = crate::Reg<rx_stats::RX_STATS_SPEC>;
#[doc = "Receive statistics in hardware order"]
pub mod rx_stats;
#[doc = "RX_OTHER (r) register accessor: Other receive events\n\nYou can [`read`](crate::Reg::read) this register and get [`rx_other::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rx_other`] module"]
pub type RX_OTHER = crate::Reg<rx_other::RX_OTHER_SPEC>;
#[doc = "Other receive events"]
pub mod rx_other;
#[doc = "RX_BUF_CFG (rw) register accessor: Receive buffer configuration\n\nYou can [`read`](crate::Reg::read) this register and get [`rx_buf_cfg::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rx_buf_cfg::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rx_buf_cfg`] module"]
pub type RX_BUF_CFG = crate::Reg<rx_buf_cfg::RX_BUF_CFG_SPEC>;
#[doc = "Receive buffer configuration"]
pub mod rx_buf_cfg;
#[doc = "RX_STATS_CTRL (rw) register accessor: MAC configuration at 0x2b8\n\nYou can [`read`](crate::Reg::read) this register and get [`rx_stats_ctrl::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rx_stats_ctrl::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rx_stats_ctrl`] module"]
pub type RX_STATS_CTRL = crate::Reg<rx_stats_ctrl::RX_STATS_CTRL_SPEC>;
#[doc = "MAC configuration at 0x2b8"]
pub mod rx_stats_ctrl;
#[doc = "BEACON_DUMP (rw) register accessor: Beacon delivery control\n\nYou can [`read`](crate::Reg::read) this register and get [`beacon_dump::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`beacon_dump::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@beacon_dump`] module"]
pub type BEACON_DUMP = crate::Reg<beacon_dump::BEACON_DUMP_SPEC>;
#[doc = "Beacon delivery control"]
pub mod beacon_dump;
#[doc = "RX_INFO_A (r) register accessor: Receive end information 0\n\nYou can [`read`](crate::Reg::read) this register and get [`rx_info_a::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rx_info_a`] module"]
pub type RX_INFO_A = crate::Reg<rx_info_a::RX_INFO_A_SPEC>;
#[doc = "Receive end information 0"]
pub mod rx_info_a;
#[doc = "RX_INFO_B (r) register accessor: Receive end information 1\n\nYou can [`read`](crate::Reg::read) this register and get [`rx_info_b::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rx_info_b`] module"]
pub type RX_INFO_B = crate::Reg<rx_info_b::RX_INFO_B_SPEC>;
#[doc = "Receive end information 1"]
pub mod rx_info_b;
#[doc = "RX_INFO_C (r) register accessor: Receive end information 2\n\nYou can [`read`](crate::Reg::read) this register and get [`rx_info_c::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rx_info_c`] module"]
pub type RX_INFO_C = crate::Reg<rx_info_c::RX_INFO_C_SPEC>;
#[doc = "Receive end information 2"]
pub mod rx_info_c;
#[doc = "Control registers for hardware crypto"]
pub use self::crypto_control::CRYPTO_CONTROL;
#[doc = r"Cluster"]
#[doc = "Control registers for hardware crypto"]
pub mod crypto_control;
#[doc = "RX_INFO_D (r) register accessor: Receive end information 3\n\nYou can [`read`](crate::Reg::read) this register and get [`rx_info_d::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rx_info_d`] module"]
pub type RX_INFO_D = crate::Reg<rx_info_d::RX_INFO_D_SPEC>;
#[doc = "Receive end information 3"]
pub mod rx_info_d;
#[doc = "RX_INFO_E (r) register accessor: Receive end information 4\n\nYou can [`read`](crate::Reg::read) this register and get [`rx_info_e::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rx_info_e`] module"]
pub type RX_INFO_E = crate::Reg<rx_info_e::RX_INFO_E_SPEC>;
#[doc = "Receive end information 4"]
pub mod rx_info_e;
#[doc = "MAC_CONTROL (rw) register accessor: MAC enable control\n\nYou can [`read`](crate::Reg::read) this register and get [`mac_control::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`mac_control::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mac_control`] module"]
pub type MAC_CONTROL = crate::Reg<mac_control::MAC_CONTROL_SPEC>;
#[doc = "MAC enable control"]
pub mod mac_control;
#[doc = "MAC_INT_ENABLE (rw) register accessor: MAC interrupt enable\n\nYou can [`read`](crate::Reg::read) this register and get [`mac_int_enable::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`mac_int_enable::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mac_int_enable`] module"]
pub type MAC_INT_ENABLE = crate::Reg<mac_int_enable::MAC_INT_ENABLE_SPEC>;
#[doc = "MAC interrupt enable"]
pub mod mac_int_enable;
#[doc = "Status and clear for the WIFI_MAC interrupt"]
pub use self::mac_interrupt::MAC_INTERRUPT;
#[doc = r"Cluster"]
#[doc = "Status and clear for the WIFI_MAC interrupt"]
pub mod mac_interrupt;
#[doc = "MAC_CLOCK (rw) register accessor: MAC clock configuration\n\nYou can [`read`](crate::Reg::read) this register and get [`mac_clock::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`mac_clock::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mac_clock`] module"]
pub type MAC_CLOCK = crate::Reg<mac_clock::MAC_CLOCK_SPEC>;
#[doc = "MAC clock configuration"]
pub mod mac_clock;
#[doc = "MAC_RX_SETUP (rw) register accessor: MAC receive configuration\n\nYou can [`read`](crate::Reg::read) this register and get [`mac_rx_setup::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`mac_rx_setup::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mac_rx_setup`] module"]
pub type MAC_RX_SETUP = crate::Reg<mac_rx_setup::MAC_RX_SETUP_SPEC>;
#[doc = "MAC receive configuration"]
pub mod mac_rx_setup;
#[doc = "MAC_RX_MODE (rw) register accessor: MAC receive mode\n\nYou can [`read`](crate::Reg::read) this register and get [`mac_rx_mode::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`mac_rx_mode::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mac_rx_mode`] module"]
pub type MAC_RX_MODE = crate::Reg<mac_rx_mode::MAC_RX_MODE_SPEC>;
#[doc = "MAC receive mode"]
pub mod mac_rx_mode;
#[doc = "RX_DMA_END (rw) register accessor: Upper limit of the receive DMA memory window\n\nYou can [`read`](crate::Reg::read) this register and get [`rx_dma_end::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rx_dma_end::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rx_dma_end`] module"]
pub type RX_DMA_END = crate::Reg<rx_dma_end::RX_DMA_END_SPEC>;
#[doc = "Upper limit of the receive DMA memory window"]
pub mod rx_dma_end;
#[doc = "RX_DMA_START (rw) register accessor: Lower limit of the receive DMA memory window\n\nYou can [`read`](crate::Reg::read) this register and get [`rx_dma_start::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rx_dma_start::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rx_dma_start`] module"]
pub type RX_DMA_START = crate::Reg<rx_dma_start::RX_DMA_START_SPEC>;
#[doc = "Lower limit of the receive DMA memory window"]
pub mod rx_dma_start;
#[doc = "RX_DMA_REGION (rw) register accessor: High address bits of the receive DMA memory window\n\nYou can [`read`](crate::Reg::read) this register and get [`rx_dma_region::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rx_dma_region::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rx_dma_region`] module"]
pub type RX_DMA_REGION = crate::Reg<rx_dma_region::RX_DMA_REGION_SPEC>;
#[doc = "High address bits of the receive DMA memory window"]
pub mod rx_dma_region;
#[doc = "BT_RX_CONFIG (rw) register accessor: Shared MAC configuration for Bluetooth reception\n\nYou can [`read`](crate::Reg::read) this register and get [`bt_rx_config::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`bt_rx_config::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@bt_rx_config`] module"]
pub type BT_RX_CONFIG = crate::Reg<bt_rx_config::BT_RX_CONFIG_SPEC>;
#[doc = "Shared MAC configuration for Bluetooth reception"]
pub mod bt_rx_config;
#[doc = "MAC_START (rw) register accessor: MAC startup\n\nYou can [`read`](crate::Reg::read) this register and get [`mac_start::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`mac_start::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mac_start`] module"]
pub type MAC_START = crate::Reg<mac_start::MAC_START_SPEC>;
#[doc = "MAC startup"]
pub mod mac_start;
#[doc = "RX_OPTIONS (rw) register accessor: Receive configuration\n\nYou can [`read`](crate::Reg::read) this register and get [`rx_options::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rx_options::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rx_options`] module"]
pub type RX_OPTIONS = crate::Reg<rx_options::RX_OPTIONS_SPEC>;
#[doc = "Receive configuration"]
pub mod rx_options;
#[doc = "RX_TIMING (rw) register accessor: MAC timing configuration\n\nYou can [`read`](crate::Reg::read) this register and get [`rx_timing::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rx_timing::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rx_timing`] module"]
pub type RX_TIMING = crate::Reg<rx_timing::RX_TIMING_SPEC>;
#[doc = "MAC timing configuration"]
pub mod rx_timing;
#[doc = "CTRL (rw) register accessor: MAC startup control\n\nYou can [`read`](crate::Reg::read) this register and get [`ctrl::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctrl::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ctrl`] module"]
pub type CTRL = crate::Reg<ctrl::CTRL_SPEC>;
#[doc = "MAC startup control"]
pub mod ctrl;
#[doc = "State of transmission queues"]
pub use self::txq_state::TXQ_STATE;
#[doc = r"Cluster"]
#[doc = "State of transmission queues"]
pub mod txq_state;
#[doc = "Used to configure the TX slot."]
pub use self::tx_slot_config::TX_SLOT_CONFIG;
#[doc = r"Cluster"]
#[doc = "Used to configure the TX slot."]
pub mod tx_slot_config;
#[doc = "PLCP1 (rw) register accessor: PLCP1\n\nYou can [`read`](crate::Reg::read) this register and get [`plcp1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`plcp1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@plcp1`] module"]
pub type PLCP1 = crate::Reg<plcp1::PLCP1_SPEC>;
#[doc = "PLCP1"]
pub mod plcp1;
#[doc = "HT_SIG (rw) register accessor: HT-SIG field in HT preamble\n\nYou can [`read`](crate::Reg::read) this register and get [`ht_sig::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ht_sig::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ht_sig`] module"]
pub type HT_SIG = crate::Reg<ht_sig::HT_SIG_SPEC>;
#[doc = "HT-SIG field in HT preamble"]
pub mod ht_sig;
#[doc = "HT_UNKNOWN (rw) register accessor: exact meaning and name unknown, related to HT\n\nYou can [`read`](crate::Reg::read) this register and get [`ht_unknown::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ht_unknown::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ht_unknown`] module"]
pub type HT_UNKNOWN = crate::Reg<ht_unknown::HT_UNKNOWN_SPEC>;
#[doc = "exact meaning and name unknown, related to HT"]
pub mod ht_unknown;
#[doc = "PLCP2 (rw) register accessor: PLCP2\n\nYou can [`read`](crate::Reg::read) this register and get [`plcp2::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`plcp2::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@plcp2`] module"]
pub type PLCP2 = crate::Reg<plcp2::PLCP2_SPEC>;
#[doc = "PLCP2"]
pub mod plcp2;
#[doc = "DURATION (rw) register accessor: duration of the frame exchange\n\nYou can [`read`](crate::Reg::read) this register and get [`duration::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`duration::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@duration`] module"]
pub type DURATION = crate::Reg<duration::DURATION_SPEC>;
#[doc = "duration of the frame exchange"]
pub mod duration;
#[doc = "PMD (rw) register accessor: TX result of the slot, read by hal_mac_get_txq_pmd\n\nYou can [`read`](crate::Reg::read) this register and get [`pmd::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pmd::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pmd`] module"]
pub type PMD = crate::Reg<pmd::PMD_SPEC>;
#[doc = "TX result of the slot, read by hal_mac_get_txq_pmd"]
pub mod pmd;
#[doc = "Cryptographic keys for MPDU encapsulation and decapsulation"]
pub use self::crypto_key_slot::CRYPTO_KEY_SLOT;
#[doc = r"Cluster"]
#[doc = "Cryptographic keys for MPDU encapsulation and decapsulation"]
pub mod crypto_key_slot;
#[doc = "TX_PTI (rw) register accessor: Coexistence priorities of the TX slot, written by hal_set_tx_pti\n\nYou can [`read`](crate::Reg::read) this register and get [`tx_pti::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tx_pti::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tx_pti`] module"]
pub type TX_PTI = crate::Reg<tx_pti::TX_PTI_SPEC>;
#[doc = "Coexistence priorities of the TX slot, written by hal_set_tx_pti"]
pub mod tx_pti;
#[doc = "MAC_TIME (rw) register accessor: Current value of the MAC timer\n\nYou can [`read`](crate::Reg::read) this register and get [`mac_time::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`mac_time::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mac_time`] module"]
pub type MAC_TIME = crate::Reg<mac_time::MAC_TIME_SPEC>;
#[doc = "Current value of the MAC timer"]
pub mod mac_time;
#[doc = "TSF_CTRL (rw) register accessor: Control for the per-interface TSF counters. Written by tsf_hal_get_counter_value, tsf_hal_set_counter_value and tsf_hal_set_tbtt_start_time.\n\nYou can [`read`](crate::Reg::read) this register and get [`tsf_ctrl::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tsf_ctrl::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tsf_ctrl`] module"]
pub type TSF_CTRL = crate::Reg<tsf_ctrl::TSF_CTRL_SPEC>;
#[doc = "Control for the per-interface TSF counters. Written by tsf_hal_get_counter_value, tsf_hal_set_counter_value and tsf_hal_set_tbtt_start_time."]
pub mod tsf_ctrl;
#[doc = "TSF_LOAD_LOW (rw) register accessor: Low word of the value loaded into a TSF counter\n\nYou can [`read`](crate::Reg::read) this register and get [`tsf_load_low::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tsf_load_low::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tsf_load_low`] module"]
pub type TSF_LOAD_LOW = crate::Reg<tsf_load_low::TSF_LOAD_LOW_SPEC>;
#[doc = "Low word of the value loaded into a TSF counter"]
pub mod tsf_load_low;
#[doc = "TSF_LOAD_HIGH (rw) register accessor: High word of the value loaded into a TSF counter\n\nYou can [`read`](crate::Reg::read) this register and get [`tsf_load_high::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tsf_load_high::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tsf_load_high`] module"]
pub type TSF_LOAD_HIGH = crate::Reg<tsf_load_high::TSF_LOAD_HIGH_SPEC>;
#[doc = "High word of the value loaded into a TSF counter"]
pub mod tsf_load_high;
#[doc = "TSF_TIME_LOW (rw) register accessor: Low word of the latched TSF counter\n\nYou can [`read`](crate::Reg::read) this register and get [`tsf_time_low::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tsf_time_low::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tsf_time_low`] module"]
pub type TSF_TIME_LOW = crate::Reg<tsf_time_low::TSF_TIME_LOW_SPEC>;
#[doc = "Low word of the latched TSF counter"]
pub mod tsf_time_low;
#[doc = "TSF_TIME_HIGH (rw) register accessor: High word of the latched TSF counter\n\nYou can [`read`](crate::Reg::read) this register and get [`tsf_time_high::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tsf_time_high::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tsf_time_high`] module"]
pub type TSF_TIME_HIGH = crate::Reg<tsf_time_high::TSF_TIME_HIGH_SPEC>;
#[doc = "High word of the latched TSF counter"]
pub mod tsf_time_high;
#[doc = "TBTT_START (rw) register accessor: TBTT start time, loaded into an interface with TSF_CTRL.LOAD_TBTT_START\n\nYou can [`read`](crate::Reg::read) this register and get [`tbtt_start::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tbtt_start::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tbtt_start`] module"]
pub type TBTT_START = crate::Reg<tbtt_start::TBTT_START_SPEC>;
#[doc = "TBTT start time, loaded into an interface with TSF_CTRL.LOAD_TBTT_START"]
pub mod tbtt_start;
#[doc = "TSF_CFG (rw) register accessor: TSF and TBTT configuration of an interface\n\nYou can [`read`](crate::Reg::read) this register and get [`tsf_cfg::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tsf_cfg::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tsf_cfg`] module"]
pub type TSF_CFG = crate::Reg<tsf_cfg::TSF_CFG_SPEC>;
#[doc = "TSF and TBTT configuration of an interface"]
pub mod tsf_cfg;
#[doc = "TBTT_CFG (rw) register accessor: TBTT interval and early time of an interface\n\nYou can [`read`](crate::Reg::read) this register and get [`tbtt_cfg::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tbtt_cfg::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tbtt_cfg`] module"]
pub type TBTT_CFG = crate::Reg<tbtt_cfg::TBTT_CFG_SPEC>;
#[doc = "TBTT interval and early time of an interface"]
pub mod tbtt_cfg;
#[doc = "TSF_TIMER_CFG (rw) register accessor: Configuration of a TSF timer\n\nYou can [`read`](crate::Reg::read) this register and get [`tsf_timer_cfg::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tsf_timer_cfg::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tsf_timer_cfg`] module"]
pub type TSF_TIMER_CFG = crate::Reg<tsf_timer_cfg::TSF_TIMER_CFG_SPEC>;
#[doc = "Configuration of a TSF timer"]
pub mod tsf_timer_cfg;
#[doc = "TSF_TIMER_TARGET (rw) register accessor: Target of a TSF timer, written by tsf_hal_set_timer_target\n\nYou can [`read`](crate::Reg::read) this register and get [`tsf_timer_target::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tsf_timer_target::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tsf_timer_target`] module"]
pub type TSF_TIMER_TARGET = crate::Reg<tsf_timer_target::TSF_TIMER_TARGET_SPEC>;
#[doc = "Target of a TSF timer, written by tsf_hal_set_timer_target"]
pub mod tsf_timer_target;
#[doc = "COEX_CONFIG (rw) register accessor: Coexistence priority configuration\n\nYou can [`read`](crate::Reg::read) this register and get [`coex_config::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`coex_config::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@coex_config`] module"]
pub type COEX_CONFIG = crate::Reg<coex_config::COEX_CONFIG_SPEC>;
#[doc = "Coexistence priority configuration"]
pub mod coex_config;
#[doc = "COEX_WAIT_A (rw) register accessor: Coexistence wait timing\n\nYou can [`read`](crate::Reg::read) this register and get [`coex_wait_a::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`coex_wait_a::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@coex_wait_a`] module"]
pub type COEX_WAIT_A = crate::Reg<coex_wait_a::COEX_WAIT_A_SPEC>;
#[doc = "Coexistence wait timing"]
pub mod coex_wait_a;
#[doc = "COEX_WAIT_B (rw) register accessor: Coexistence wait timing and window\n\nYou can [`read`](crate::Reg::read) this register and get [`coex_wait_b::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`coex_wait_b::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@coex_wait_b`] module"]
pub type COEX_WAIT_B = crate::Reg<coex_wait_b::COEX_WAIT_B_SPEC>;
#[doc = "Coexistence wait timing and window"]
pub mod coex_wait_b;
#[doc = "COEX_TIMER11 (rw) register accessor: Coexistence timer 11 control\n\nYou can [`read`](crate::Reg::read) this register and get [`coex_timer11::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`coex_timer11::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@coex_timer11`] module"]
pub type COEX_TIMER11 = crate::Reg<coex_timer11::COEX_TIMER11_SPEC>;
#[doc = "Coexistence timer 11 control"]
pub mod coex_timer11;
#[doc = "PWR_INT_ENABLE (rw) register accessor: Interrupt enable for the WIFI_PWR interrupt. TBTT of interface n is bit (4 - n), TSF timer n is bit (8 - n).\n\nYou can [`read`](crate::Reg::read) this register and get [`pwr_int_enable::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pwr_int_enable::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pwr_int_enable`] module"]
pub type PWR_INT_ENABLE = crate::Reg<pwr_int_enable::PWR_INT_ENABLE_SPEC>;
#[doc = "Interrupt enable for the WIFI_PWR interrupt. TBTT of interface n is bit (4 - n), TSF timer n is bit (8 - n)."]
pub mod pwr_int_enable;
#[doc = "Status and clear for the WIFI_PWR interrupt"]
pub use self::pwr_interrupt::PWR_INTERRUPT;
#[doc = r"Cluster"]
#[doc = "Status and clear for the WIFI_PWR interrupt"]
pub mod pwr_interrupt;
