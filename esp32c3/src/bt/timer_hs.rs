#[doc = "Register `TIMER_HS` reader"]
pub type R = crate::R<TIMER_HS_SPEC>;
#[doc = "Register `TIMER_HS` writer"]
pub type W = crate::W<TIMER_HS_SPEC>;
#[doc = "Field `HALF_SLOTS` reader - Target half slot"]
pub type HALF_SLOTS_R = crate::FieldReader<u32>;
#[doc = "Field `HALF_SLOTS` writer - Target half slot"]
pub type HALF_SLOTS_W<'a, REG> = crate::FieldWriter<'a, REG, 28, u32, crate::Safe>;
impl R {
    #[doc = "Bits 0:27 - Target half slot"]
    #[inline(always)]
    pub fn half_slots(&self) -> HALF_SLOTS_R {
        HALF_SLOTS_R::new(self.bits & 0x0fff_ffff)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("TIMER_HS")
            .field("half_slots", &self.half_slots())
            .finish()
    }
}
impl W {
    #[doc = "Bits 0:27 - Target half slot"]
    #[inline(always)]
    pub fn half_slots(&mut self) -> HALF_SLOTS_W<'_, TIMER_HS_SPEC> {
        HALF_SLOTS_W::new(self, 0)
    }
}
#[doc = "Fine timer deadline in half slots\n\nYou can [`read`](crate::Reg::read) this register and get [`timer_hs::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`timer_hs::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TIMER_HS_SPEC;
impl crate::RegisterSpec for TIMER_HS_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`timer_hs::R`](R) reader structure"]
impl crate::Readable for TIMER_HS_SPEC {}
#[doc = "`write(|w| ..)` method takes [`timer_hs::W`](W) writer structure"]
impl crate::Writable for TIMER_HS_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets TIMER_HS to value 0"]
impl crate::Resettable for TIMER_HS_SPEC {}
