#[doc = "Register `INT_ACK` writer"]
pub type W = crate::W<INT_ACK_SPEC>;
#[doc = "Field `CLK_EVENT` writer - Write one to acknowledge a clock event"]
pub type CLK_EVENT_W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `TX` writer - Write one to acknowledge the transmit interrupt"]
pub type TX_W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `RX` writer - Write one to acknowledge the receive interrupt"]
pub type RX_W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `FRAME_START` writer - Acknowledge event start interrupt"]
pub type FRAME_START_W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `END` writer - Write one to acknowledge the end of event interrupt"]
pub type END_W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `SKIP` writer - Write one to acknowledge the event skip interrupt"]
pub type SKIP_W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ERROR` writer - Write one to acknowledge the controller error interrupt"]
pub type ERROR_W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `TIMER_HUS` writer - Write one to acknowledge the fine timer interrupt"]
pub type TIMER_HUS_W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `FIFO_ALMOST_FULL` writer - Acknowledge link interrupt FIFO almost full"]
pub type FIFO_ALMOST_FULL_W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `FIFO_FULL` writer - Acknowledge link interrupt FIFO full"]
pub type FIFO_FULL_W<'a, REG> = crate::BitWriter<'a, REG>;
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for crate::generic::Reg<INT_ACK_SPEC> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "(not readable)")
    }
}
impl W {
    #[doc = "Bit 0 - Write one to acknowledge a clock event"]
    #[inline(always)]
    pub fn clk_event(&mut self) -> CLK_EVENT_W<'_, INT_ACK_SPEC> {
        CLK_EVENT_W::new(self, 0)
    }
    #[doc = "Bit 1 - Write one to acknowledge the transmit interrupt"]
    #[inline(always)]
    pub fn tx(&mut self) -> TX_W<'_, INT_ACK_SPEC> {
        TX_W::new(self, 1)
    }
    #[doc = "Bit 2 - Write one to acknowledge the receive interrupt"]
    #[inline(always)]
    pub fn rx(&mut self) -> RX_W<'_, INT_ACK_SPEC> {
        RX_W::new(self, 2)
    }
    #[doc = "Bit 4 - Acknowledge event start interrupt"]
    #[inline(always)]
    pub fn frame_start(&mut self) -> FRAME_START_W<'_, INT_ACK_SPEC> {
        FRAME_START_W::new(self, 4)
    }
    #[doc = "Bit 5 - Write one to acknowledge the end of event interrupt"]
    #[inline(always)]
    pub fn end(&mut self) -> END_W<'_, INT_ACK_SPEC> {
        END_W::new(self, 5)
    }
    #[doc = "Bit 6 - Write one to acknowledge the event skip interrupt"]
    #[inline(always)]
    pub fn skip(&mut self) -> SKIP_W<'_, INT_ACK_SPEC> {
        SKIP_W::new(self, 6)
    }
    #[doc = "Bit 8 - Write one to acknowledge the controller error interrupt"]
    #[inline(always)]
    pub fn error(&mut self) -> ERROR_W<'_, INT_ACK_SPEC> {
        ERROR_W::new(self, 8)
    }
    #[doc = "Bit 11 - Write one to acknowledge the fine timer interrupt"]
    #[inline(always)]
    pub fn timer_hus(&mut self) -> TIMER_HUS_W<'_, INT_ACK_SPEC> {
        TIMER_HUS_W::new(self, 11)
    }
    #[doc = "Bit 21 - Acknowledge link interrupt FIFO almost full"]
    #[inline(always)]
    pub fn fifo_almost_full(&mut self) -> FIFO_ALMOST_FULL_W<'_, INT_ACK_SPEC> {
        FIFO_ALMOST_FULL_W::new(self, 21)
    }
    #[doc = "Bit 22 - Acknowledge link interrupt FIFO full"]
    #[inline(always)]
    pub fn fifo_full(&mut self) -> FIFO_FULL_W<'_, INT_ACK_SPEC> {
        FIFO_FULL_W::new(self, 22)
    }
}
#[doc = "Link layer interrupt acknowledgement\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`int_ack::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct INT_ACK_SPEC;
impl crate::RegisterSpec for INT_ACK_SPEC {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`int_ack::W`](W) writer structure"]
impl crate::Writable for INT_ACK_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets INT_ACK to value 0"]
impl crate::Resettable for INT_ACK_SPEC {}
