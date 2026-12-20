#[doc = "Register `INT_ENA` reader"]
pub type R = crate::R<INT_ENA_SPEC>;
#[doc = "Register `INT_ENA` writer"]
pub type W = crate::W<INT_ENA_SPEC>;
#[doc = "Field `CLK_EVENT` reader - Enable clock event interrupt"]
pub type CLK_EVENT_R = crate::BitReader;
#[doc = "Field `CLK_EVENT` writer - Enable clock event interrupt"]
pub type CLK_EVENT_W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `TIMER_HUS` reader - Enable fine timer interrupt"]
pub type TIMER_HUS_R = crate::BitReader;
#[doc = "Field `TIMER_HUS` writer - Enable fine timer interrupt"]
pub type TIMER_HUS_W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - Enable clock event interrupt"]
    #[inline(always)]
    pub fn clk_event(&self) -> CLK_EVENT_R {
        CLK_EVENT_R::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 11 - Enable fine timer interrupt"]
    #[inline(always)]
    pub fn timer_hus(&self) -> TIMER_HUS_R {
        TIMER_HUS_R::new(((self.bits >> 11) & 1) != 0)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("INT_ENA")
            .field("clk_event", &self.clk_event())
            .field("timer_hus", &self.timer_hus())
            .finish()
    }
}
impl W {
    #[doc = "Bit 0 - Enable clock event interrupt"]
    #[inline(always)]
    pub fn clk_event(&mut self) -> CLK_EVENT_W<'_, INT_ENA_SPEC> {
        CLK_EVENT_W::new(self, 0)
    }
    #[doc = "Bit 11 - Enable fine timer interrupt"]
    #[inline(always)]
    pub fn timer_hus(&mut self) -> TIMER_HUS_W<'_, INT_ENA_SPEC> {
        TIMER_HUS_W::new(self, 11)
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
