#[doc = "Register `IQ_STATUS` reader"]
pub type R = crate::R<IQ_STATUS_SPEC>;
#[doc = "Field `DONE` reader - Acquisition complete"]
pub type DONE_R = crate::BitReader;
impl R {
    #[doc = "Bit 16 - Acquisition complete"]
    #[inline(always)]
    pub fn done(&self) -> DONE_R {
        DONE_R::new(((self.bits >> 16) & 1) != 0)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("IQ_STATUS")
            .field("done", &self.done())
            .finish()
    }
}
#[doc = "IQ estimator status\n\nYou can [`read`](crate::Reg::read) this register and get [`iq_status::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct IQ_STATUS_SPEC;
impl crate::RegisterSpec for IQ_STATUS_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`iq_status::R`](R) reader structure"]
impl crate::Readable for IQ_STATUS_SPEC {}
#[doc = "`reset()` method sets IQ_STATUS to value 0"]
impl crate::Resettable for IQ_STATUS_SPEC {}
