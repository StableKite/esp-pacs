#[doc = "Register `INT_ST` reader"]
pub type R = crate::R<INT_ST_SPEC>;
#[doc = "Field `CLK_EVENT` reader - Clock event pending"]
pub type CLK_EVENT_R = crate::BitReader;
#[doc = "Field `TX` reader - Pending transmit interrupt"]
pub type TX_R = crate::BitReader;
#[doc = "Field `RX` reader - Pending receive interrupt"]
pub type RX_R = crate::BitReader;
#[doc = "Field `FRAME_START` reader - Pending event start interrupt"]
pub type FRAME_START_R = crate::BitReader;
#[doc = "Field `END` reader - Pending end of event interrupt"]
pub type END_R = crate::BitReader;
#[doc = "Field `SKIP` reader - Pending event skip interrupt"]
pub type SKIP_R = crate::BitReader;
#[doc = "Field `ERROR` reader - Pending controller error interrupt"]
pub type ERROR_R = crate::BitReader;
#[doc = "Field `TIMER_HUS` reader - Fine timer interrupt pending"]
pub type TIMER_HUS_R = crate::BitReader;
#[doc = "Field `FIFO_ALMOST_FULL` reader - Pending link interrupt FIFO almost full"]
pub type FIFO_ALMOST_FULL_R = crate::BitReader;
#[doc = "Field `FIFO_FULL` reader - Pending link interrupt FIFO full"]
pub type FIFO_FULL_R = crate::BitReader;
impl R {
    #[doc = "Bit 0 - Clock event pending"]
    #[inline(always)]
    pub fn clk_event(&self) -> CLK_EVENT_R {
        CLK_EVENT_R::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Pending transmit interrupt"]
    #[inline(always)]
    pub fn tx(&self) -> TX_R {
        TX_R::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Pending receive interrupt"]
    #[inline(always)]
    pub fn rx(&self) -> RX_R {
        RX_R::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 4 - Pending event start interrupt"]
    #[inline(always)]
    pub fn frame_start(&self) -> FRAME_START_R {
        FRAME_START_R::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Pending end of event interrupt"]
    #[inline(always)]
    pub fn end(&self) -> END_R {
        END_R::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Pending event skip interrupt"]
    #[inline(always)]
    pub fn skip(&self) -> SKIP_R {
        SKIP_R::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 8 - Pending controller error interrupt"]
    #[inline(always)]
    pub fn error(&self) -> ERROR_R {
        ERROR_R::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 11 - Fine timer interrupt pending"]
    #[inline(always)]
    pub fn timer_hus(&self) -> TIMER_HUS_R {
        TIMER_HUS_R::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 21 - Pending link interrupt FIFO almost full"]
    #[inline(always)]
    pub fn fifo_almost_full(&self) -> FIFO_ALMOST_FULL_R {
        FIFO_ALMOST_FULL_R::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22 - Pending link interrupt FIFO full"]
    #[inline(always)]
    pub fn fifo_full(&self) -> FIFO_FULL_R {
        FIFO_FULL_R::new(((self.bits >> 22) & 1) != 0)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("INT_ST")
            .field("clk_event", &self.clk_event())
            .field("tx", &self.tx())
            .field("rx", &self.rx())
            .field("frame_start", &self.frame_start())
            .field("end", &self.end())
            .field("skip", &self.skip())
            .field("error", &self.error())
            .field("timer_hus", &self.timer_hus())
            .field("fifo_almost_full", &self.fifo_almost_full())
            .field("fifo_full", &self.fifo_full())
            .finish()
    }
}
#[doc = "Link layer interrupt status\n\nYou can [`read`](crate::Reg::read) this register and get [`int_st::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct INT_ST_SPEC;
impl crate::RegisterSpec for INT_ST_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`int_st::R`](R) reader structure"]
impl crate::Readable for INT_ST_SPEC {}
#[doc = "`reset()` method sets INT_ST to value 0"]
impl crate::Resettable for INT_ST_SPEC {}
