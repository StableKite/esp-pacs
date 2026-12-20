#[doc = "Register `TONE_THIRD` reader"]
pub type R = crate::R<TONE_THIRD_SPEC>;
#[doc = "Field `ENABLE` reader - Third tone active"]
pub type ENABLE_R = crate::BitReader;
impl R {
    #[doc = "Bit 18 - Third tone active"]
    #[inline(always)]
    pub fn enable(&self) -> ENABLE_R {
        ENABLE_R::new(((self.bits >> 18) & 1) != 0)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("TONE_THIRD")
            .field("enable", &self.enable())
            .finish()
    }
}
#[doc = "Third calibration tone state\n\nYou can [`read`](crate::Reg::read) this register and get [`tone_third::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TONE_THIRD_SPEC;
impl crate::RegisterSpec for TONE_THIRD_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`tone_third::R`](R) reader structure"]
impl crate::Readable for TONE_THIRD_SPEC {}
#[doc = "`reset()` method sets TONE_THIRD to value 0"]
impl crate::Resettable for TONE_THIRD_SPEC {}
