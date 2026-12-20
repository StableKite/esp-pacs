#[doc = "Register `CCA_A` reader"]
pub type R = crate::R<CCA_A_SPEC>;
#[doc = "Field `COUNT` reader - First channel assessment count"]
pub type COUNT_R = crate::FieldReader<u32>;
#[doc = "Field `STATUS` reader - Channel assessment status"]
pub type STATUS_R = crate::BitReader;
impl R {
    #[doc = "Bits 0:26 - First channel assessment count"]
    #[inline(always)]
    pub fn count(&self) -> COUNT_R {
        COUNT_R::new(self.bits & 0x07ff_ffff)
    }
    #[doc = "Bit 27 - Channel assessment status"]
    #[inline(always)]
    pub fn status(&self) -> STATUS_R {
        STATUS_R::new(((self.bits >> 27) & 1) != 0)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("CCA_A")
            .field("count", &self.count())
            .field("status", &self.status())
            .finish()
    }
}
#[doc = "First channel assessment count and status\n\nYou can [`read`](crate::Reg::read) this register and get [`cca_a::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CCA_A_SPEC;
impl crate::RegisterSpec for CCA_A_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cca_a::R`](R) reader structure"]
impl crate::Readable for CCA_A_SPEC {}
#[doc = "`reset()` method sets CCA_A to value 0"]
impl crate::Resettable for CCA_A_SPEC {}
