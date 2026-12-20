#[doc = "Register `INT_ENA` reader"]
pub type R = crate::R<INT_ENA_SPEC>;
#[doc = "Register `INT_ENA` writer"]
pub type W = crate::W<INT_ENA_SPEC>;
#[doc = "Field `CLK_EVENT` reader - Enable clock event interrupt"]
pub type CLK_EVENT_R = crate::BitReader;
#[doc = "Field `CLK_EVENT` writer - Enable clock event interrupt"]
pub type CLK_EVENT_W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `TX` reader - Enable transmit interrupt"]
pub type TX_R = crate::BitReader;
#[doc = "Field `TX` writer - Enable transmit interrupt"]
pub type TX_W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `RX` reader - Enable receive interrupt"]
pub type RX_R = crate::BitReader;
#[doc = "Field `RX` writer - Enable receive interrupt"]
pub type RX_W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `FRAME_START` reader - Enable event start interrupt"]
pub type FRAME_START_R = crate::BitReader;
#[doc = "Field `FRAME_START` writer - Enable event start interrupt"]
pub type FRAME_START_W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `END` reader - Enable end of event interrupt"]
pub type END_R = crate::BitReader;
#[doc = "Field `END` writer - Enable end of event interrupt"]
pub type END_W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `SKIP` reader - Enable event skip interrupt"]
pub type SKIP_R = crate::BitReader;
#[doc = "Field `SKIP` writer - Enable event skip interrupt"]
pub type SKIP_W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ERROR` reader - Enable controller error interrupt"]
pub type ERROR_R = crate::BitReader;
#[doc = "Field `ERROR` writer - Enable controller error interrupt"]
pub type ERROR_W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `TIMER_HUS` reader - Enable fine timer interrupt"]
pub type TIMER_HUS_R = crate::BitReader;
#[doc = "Field `TIMER_HUS` writer - Enable fine timer interrupt"]
pub type TIMER_HUS_W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `FIFO_ALMOST_FULL` reader - Enable link interrupt FIFO almost full"]
pub type FIFO_ALMOST_FULL_R = crate::BitReader;
#[doc = "Field `FIFO_ALMOST_FULL` writer - Enable link interrupt FIFO almost full"]
pub type FIFO_ALMOST_FULL_W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `FIFO_FULL` reader - Enable link interrupt FIFO full"]
pub type FIFO_FULL_R = crate::BitReader;
#[doc = "Field `FIFO_FULL` writer - Enable link interrupt FIFO full"]
pub type FIFO_FULL_W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - Enable clock event interrupt"]
    #[inline(always)]
    pub fn clk_event(&self) -> CLK_EVENT_R {
        CLK_EVENT_R::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Enable transmit interrupt"]
    #[inline(always)]
    pub fn tx(&self) -> TX_R {
        TX_R::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Enable receive interrupt"]
    #[inline(always)]
    pub fn rx(&self) -> RX_R {
        RX_R::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 4 - Enable event start interrupt"]
    #[inline(always)]
    pub fn frame_start(&self) -> FRAME_START_R {
        FRAME_START_R::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Enable end of event interrupt"]
    #[inline(always)]
    pub fn end(&self) -> END_R {
        END_R::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Enable event skip interrupt"]
    #[inline(always)]
    pub fn skip(&self) -> SKIP_R {
        SKIP_R::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 8 - Enable controller error interrupt"]
    #[inline(always)]
    pub fn error(&self) -> ERROR_R {
        ERROR_R::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 11 - Enable fine timer interrupt"]
    #[inline(always)]
    pub fn timer_hus(&self) -> TIMER_HUS_R {
        TIMER_HUS_R::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 21 - Enable link interrupt FIFO almost full"]
    #[inline(always)]
    pub fn fifo_almost_full(&self) -> FIFO_ALMOST_FULL_R {
        FIFO_ALMOST_FULL_R::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22 - Enable link interrupt FIFO full"]
    #[inline(always)]
    pub fn fifo_full(&self) -> FIFO_FULL_R {
        FIFO_FULL_R::new(((self.bits >> 22) & 1) != 0)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("INT_ENA")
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
impl W {
    #[doc = "Bit 0 - Enable clock event interrupt"]
    #[inline(always)]
    pub fn clk_event(&mut self) -> CLK_EVENT_W<'_, INT_ENA_SPEC> {
        CLK_EVENT_W::new(self, 0)
    }
    #[doc = "Bit 1 - Enable transmit interrupt"]
    #[inline(always)]
    pub fn tx(&mut self) -> TX_W<'_, INT_ENA_SPEC> {
        TX_W::new(self, 1)
    }
    #[doc = "Bit 2 - Enable receive interrupt"]
    #[inline(always)]
    pub fn rx(&mut self) -> RX_W<'_, INT_ENA_SPEC> {
        RX_W::new(self, 2)
    }
    #[doc = "Bit 4 - Enable event start interrupt"]
    #[inline(always)]
    pub fn frame_start(&mut self) -> FRAME_START_W<'_, INT_ENA_SPEC> {
        FRAME_START_W::new(self, 4)
    }
    #[doc = "Bit 5 - Enable end of event interrupt"]
    #[inline(always)]
    pub fn end(&mut self) -> END_W<'_, INT_ENA_SPEC> {
        END_W::new(self, 5)
    }
    #[doc = "Bit 6 - Enable event skip interrupt"]
    #[inline(always)]
    pub fn skip(&mut self) -> SKIP_W<'_, INT_ENA_SPEC> {
        SKIP_W::new(self, 6)
    }
    #[doc = "Bit 8 - Enable controller error interrupt"]
    #[inline(always)]
    pub fn error(&mut self) -> ERROR_W<'_, INT_ENA_SPEC> {
        ERROR_W::new(self, 8)
    }
    #[doc = "Bit 11 - Enable fine timer interrupt"]
    #[inline(always)]
    pub fn timer_hus(&mut self) -> TIMER_HUS_W<'_, INT_ENA_SPEC> {
        TIMER_HUS_W::new(self, 11)
    }
    #[doc = "Bit 21 - Enable link interrupt FIFO almost full"]
    #[inline(always)]
    pub fn fifo_almost_full(&mut self) -> FIFO_ALMOST_FULL_W<'_, INT_ENA_SPEC> {
        FIFO_ALMOST_FULL_W::new(self, 21)
    }
    #[doc = "Bit 22 - Enable link interrupt FIFO full"]
    #[inline(always)]
    pub fn fifo_full(&mut self) -> FIFO_FULL_W<'_, INT_ENA_SPEC> {
        FIFO_FULL_W::new(self, 22)
    }
}
#[doc = "Link layer interrupt enables\n\nYou can [`read`](crate::Reg::read) this register and get [`int_ena::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`int_ena::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct INT_ENA_SPEC;
impl crate::RegisterSpec for INT_ENA_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`int_ena::R`](R) reader structure"]
impl crate::Readable for INT_ENA_SPEC {}
#[doc = "`write(|w| ..)` method takes [`int_ena::W`](W) writer structure"]
impl crate::Writable for INT_ENA_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets INT_ENA to value 0"]
impl crate::Resettable for INT_ENA_SPEC {}
