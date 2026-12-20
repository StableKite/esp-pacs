#[doc = "Register `NOISE_FLOOR` reader"]
pub type R = crate::R<NOISE_FLOOR_SPEC>;
#[doc = "Field `VALUE` reader - Raw noise floor estimate"]
pub type VALUE_R = crate::FieldReader<u16>;
impl R {
    #[doc = "Bits 0:11 - Raw noise floor estimate"]
    #[inline(always)]
    pub fn value(&self) -> VALUE_R {
        VALUE_R::new((self.bits & 0x0fff) as u16)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("NOISE_FLOOR")
            .field("value", &self.value())
            .finish()
    }
}
#[doc = "Receiver noise floor estimate\n\nYou can [`read`](crate::Reg::read) this register and get [`noise_floor::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct NOISE_FLOOR_SPEC;
impl crate::RegisterSpec for NOISE_FLOOR_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`noise_floor::R`](R) reader structure"]
impl crate::Readable for NOISE_FLOOR_SPEC {}
#[doc = "`reset()` method sets NOISE_FLOOR to value 0"]
impl crate::Resettable for NOISE_FLOOR_SPEC {}
