#[doc = "Register `INT_ST` reader"]
pub type R = crate::R<INT_ST_SPEC>;
#[doc = "Field `CLK_EVENT` reader - Clock event pending"]
pub type CLK_EVENT_R = crate::BitReader;
#[doc = "Field `TIMER_HUS` reader - Fine timer interrupt pending"]
pub type TIMER_HUS_R = crate::BitReader;
impl R {
    #[doc = "Bit 0 - Clock event pending"]
    #[inline(always)]
    pub fn clk_event(&self) -> CLK_EVENT_R {
        CLK_EVENT_R::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 11 - Fine timer interrupt pending"]
    #[inline(always)]
    pub fn timer_hus(&self) -> TIMER_HUS_R {
        TIMER_HUS_R::new(((self.bits >> 11) & 1) != 0)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("INT_ST")
            .field("clk_event", &self.clk_event())
            .field("timer_hus", &self.timer_hus())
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
