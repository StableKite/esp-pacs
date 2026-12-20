#[doc = "Register `SAR_RESULT%s` reader"]
pub type R = crate::R<SAR_RESULT_SPEC>;
#[doc = "Field `CODE` reader - Raw measurement"]
pub type CODE_R = crate::FieldReader<u16>;
impl R {
    #[doc = "Bits 0:12 - Raw measurement"]
    #[inline(always)]
    pub fn code(&self) -> CODE_R {
        CODE_R::new((self.bits & 0x1fff) as u16)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("SAR_RESULT")
            .field("code", &self.code())
            .finish()
    }
}
#[doc = "Modem SAR conversion samples\n\nYou can [`read`](crate::Reg::read) this register and get [`sar_result::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct SAR_RESULT_SPEC;
impl crate::RegisterSpec for SAR_RESULT_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`sar_result::R`](R) reader structure"]
impl crate::Readable for SAR_RESULT_SPEC {}
#[doc = "`reset()` method sets SAR_RESULT%s to value 0"]
impl crate::Resettable for SAR_RESULT_SPEC {}
