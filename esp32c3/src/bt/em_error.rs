#[doc = "Register `EM_ERROR` reader"]
pub type R = crate::R<EM_ERROR_SPEC>;
#[doc = "Field `LOCATION` reader - Unmapped exchange memory location"]
pub type LOCATION_R = crate::FieldReader<u16>;
impl R {
    #[doc = "Bits 0:13 - Unmapped exchange memory location"]
    #[inline(always)]
    pub fn location(&self) -> LOCATION_R {
        LOCATION_R::new((self.bits & 0x3fff) as u16)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("EM_ERROR")
            .field("location", &self.location())
            .finish()
    }
}
#[doc = "Exchange memory access error\n\nYou can [`read`](crate::Reg::read) this register and get [`em_error::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct EM_ERROR_SPEC;
impl crate::RegisterSpec for EM_ERROR_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`em_error::R`](R) reader structure"]
impl crate::Readable for EM_ERROR_SPEC {}
#[doc = "`reset()` method sets EM_ERROR to value 0"]
impl crate::Resettable for EM_ERROR_SPEC {}
