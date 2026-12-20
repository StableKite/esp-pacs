#[doc = "Register `IQ_SUM%s` reader"]
pub type R = crate::R<IQ_SUM_SPEC>;
#[doc = "Field `VALUE` reader - Raw accumulator"]
pub type VALUE_R = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - Raw accumulator"]
    #[inline(always)]
    pub fn value(&self) -> VALUE_R {
        VALUE_R::new(self.bits)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("IQ_SUM")
            .field("value", &self.value())
            .finish()
    }
}
#[doc = "IQ accumulator readback\n\nYou can [`read`](crate::Reg::read) this register and get [`iq_sum::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct IQ_SUM_SPEC;
impl crate::RegisterSpec for IQ_SUM_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`iq_sum::R`](R) reader structure"]
impl crate::Readable for IQ_SUM_SPEC {}
#[doc = "`reset()` method sets IQ_SUM%s to value 0"]
impl crate::Resettable for IQ_SUM_SPEC {}
