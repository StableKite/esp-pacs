#[doc = "Register `TONE_STEP` reader"]
pub type R = crate::R<TONE_STEP_SPEC>;
#[doc = "Register `TONE_STEP` writer"]
pub type W = crate::W<TONE_STEP_SPEC>;
#[doc = "Field `FIRST` reader - Two low phase bits of the first calibration tone"]
pub type FIRST_R = crate::FieldReader;
#[doc = "Field `FIRST` writer - Two low phase bits of the first calibration tone"]
pub type FIRST_W<'a, REG> = crate::FieldWriter<'a, REG, 2, u8, crate::Safe>;
impl R {
    #[doc = "Bits 0:1 - Two low phase bits of the first calibration tone"]
    #[inline(always)]
    pub fn first(&self) -> FIRST_R {
        FIRST_R::new((self.bits & 3) as u8)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("TONE_STEP")
            .field("first", &self.first())
            .finish()
    }
}
impl W {
    #[doc = "Bits 0:1 - Two low phase bits of the first calibration tone"]
    #[inline(always)]
    pub fn first(&mut self) -> FIRST_W<'_, TONE_STEP_SPEC> {
        FIRST_W::new(self, 0)
    }
}
#[doc = "Extra phase increment bits\n\nYou can [`read`](crate::Reg::read) this register and get [`tone_step::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tone_step::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TONE_STEP_SPEC;
impl crate::RegisterSpec for TONE_STEP_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`tone_step::R`](R) reader structure"]
impl crate::Readable for TONE_STEP_SPEC {}
#[doc = "`write(|w| ..)` method takes [`tone_step::W`](W) writer structure"]
impl crate::Writable for TONE_STEP_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets TONE_STEP to value 0"]
impl crate::Resettable for TONE_STEP_SPEC {}
