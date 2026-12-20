#[doc = "Register `INT_ACK` writer"]
pub type W = crate::W<INT_ACK_SPEC>;
#[doc = "Field `CLK_EVENT` writer - Write one to acknowledge a clock event"]
pub type CLK_EVENT_W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `TIMER_HUS` writer - Write one to acknowledge the fine timer interrupt"]
pub type TIMER_HUS_W<'a, REG> = crate::BitWriter<'a, REG>;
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
    #[doc = "Bit 11 - Write one to acknowledge the fine timer interrupt"]
    #[inline(always)]
    pub fn timer_hus(&mut self) -> TIMER_HUS_W<'_, INT_ACK_SPEC> {
        TIMER_HUS_W::new(self, 11)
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
