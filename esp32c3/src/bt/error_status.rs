#[doc = "Register `ERROR_STATUS` reader"]
pub type R = crate::R<ERROR_STATUS_SPEC>;
#[doc = "Field `DETAIL` reader - Controller error indicators"]
pub type DETAIL_R = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - Controller error indicators"]
    #[inline(always)]
    pub fn detail(&self) -> DETAIL_R {
        DETAIL_R::new(self.bits)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("ERROR_STATUS")
            .field("detail", &self.detail())
            .finish()
    }
}
#[doc = "Controller error status\n\nYou can [`read`](crate::Reg::read) this register and get [`error_status::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct ERROR_STATUS_SPEC;
impl crate::RegisterSpec for ERROR_STATUS_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`error_status::R`](R) reader structure"]
impl crate::Readable for ERROR_STATUS_SPEC {}
#[doc = "`reset()` method sets ERROR_STATUS to value 0"]
impl crate::Resettable for ERROR_STATUS_SPEC {}
