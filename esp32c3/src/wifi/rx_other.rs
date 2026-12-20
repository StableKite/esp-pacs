#[doc = "Register `RX_OTHER` reader"]
pub type R = crate::R<RX_OTHER_SPEC>;
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
#[doc = "Other receive events\n\nYou can [`read`](crate::Reg::read) this register and get [`rx_other::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RX_OTHER_SPEC;
impl crate::RegisterSpec for RX_OTHER_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rx_other::R`](R) reader structure"]
impl crate::Readable for RX_OTHER_SPEC {}
#[doc = "`reset()` method sets RX_OTHER to value 0"]
impl crate::Resettable for RX_OTHER_SPEC {}
