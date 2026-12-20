#[doc = "Register `TIMER_HUS` reader"]
pub type R = crate::R<TIMER_HUS_SPEC>;
#[doc = "Register `TIMER_HUS` writer"]
pub type W = crate::W<TIMER_HUS_SPEC>;
#[doc = "Field `REMAINING` reader - Target half microsecond downcounter value"]
pub type REMAINING_R = crate::FieldReader<u16>;
#[doc = "Field `REMAINING` writer - Target half microsecond downcounter value"]
pub type REMAINING_W<'a, REG> = crate::FieldWriter<'a, REG, 10, u16, crate::Safe>;
impl R {
    #[doc = "Bits 0:9 - Target half microsecond downcounter value"]
    #[inline(always)]
    pub fn remaining(&self) -> REMAINING_R {
        REMAINING_R::new((self.bits & 0x03ff) as u16)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("TIMER_HUS")
            .field("remaining", &self.remaining())
            .finish()
    }
}
impl W {
    #[doc = "Bits 0:9 - Target half microsecond downcounter value"]
    #[inline(always)]
    pub fn remaining(&mut self) -> REMAINING_W<'_, TIMER_HUS_SPEC> {
        REMAINING_W::new(self, 0)
    }
}
#[doc = "Fine timer deadline within a half slot\n\nYou can [`read`](crate::Reg::read) this register and get [`timer_hus::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`timer_hus::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TIMER_HUS_SPEC;
impl crate::RegisterSpec for TIMER_HUS_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`timer_hus::R`](R) reader structure"]
impl crate::Readable for TIMER_HUS_SPEC {}
#[doc = "`write(|w| ..)` method takes [`timer_hus::W`](W) writer structure"]
impl crate::Writable for TIMER_HUS_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets TIMER_HUS to value 0"]
impl crate::Resettable for TIMER_HUS_SPEC {}
