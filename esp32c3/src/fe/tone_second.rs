#[doc = "Register `TONE_SECOND` reader"]
pub type R = crate::R<TONE_SECOND_SPEC>;
#[doc = "Field `ENABLE` reader - Second tone active"]
pub type ENABLE_R = crate::BitReader;
impl R {
    #[doc = "Bit 18 - Second tone active"]
    #[inline(always)]
    pub fn enable(&self) -> ENABLE_R {
        ENABLE_R::new(((self.bits >> 18) & 1) != 0)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("TONE_SECOND")
            .field("enable", &self.enable())
            .finish()
    }
}
#[doc = "Second calibration tone state\n\nYou can [`read`](crate::Reg::read) this register and get [`tone_second::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TONE_SECOND_SPEC;
impl crate::RegisterSpec for TONE_SECOND_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`tone_second::R`](R) reader structure"]
impl crate::Readable for TONE_SECOND_SPEC {}
#[doc = "`reset()` method sets TONE_SECOND to value 0"]
impl crate::Resettable for TONE_SECOND_SPEC {}
