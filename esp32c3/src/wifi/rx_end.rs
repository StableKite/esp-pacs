#[doc = "Register `RX_END` reader"]
pub type R = crate::R<RX_END_SPEC>;
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
#[doc = "Receive end state\n\nYou can [`read`](crate::Reg::read) this register and get [`rx_end::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RX_END_SPEC;
impl crate::RegisterSpec for RX_END_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rx_end::R`](R) reader structure"]
impl crate::Readable for RX_END_SPEC {}
#[doc = "`reset()` method sets RX_END to value 0"]
impl crate::Resettable for RX_END_SPEC {}
