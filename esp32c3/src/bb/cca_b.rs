#[doc = "Register `CCA_B` reader"]
pub type R = crate::R<CCA_B_SPEC>;
#[doc = "Field `COUNT` reader - Second channel assessment count"]
pub type COUNT_R = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:26 - Second channel assessment count"]
    #[inline(always)]
    pub fn count(&self) -> COUNT_R {
        COUNT_R::new(self.bits & 0x07ff_ffff)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("CCA_B")
            .field("count", &self.count())
            .finish()
    }
}
#[doc = "Second channel assessment count\n\nYou can [`read`](crate::Reg::read) this register and get [`cca_b::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CCA_B_SPEC;
impl crate::RegisterSpec for CCA_B_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cca_b::R`](R) reader structure"]
impl crate::Readable for CCA_B_SPEC {}
#[doc = "`reset()` method sets CCA_B to value 0"]
impl crate::Resettable for CCA_B_SPEC {}
