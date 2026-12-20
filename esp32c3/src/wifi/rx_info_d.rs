#[doc = "Register `RX_INFO_D` reader"]
pub type R = crate::R<RX_INFO_D_SPEC>;
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
#[doc = "Receive end information 3\n\nYou can [`read`](crate::Reg::read) this register and get [`rx_info_d::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RX_INFO_D_SPEC;
impl crate::RegisterSpec for RX_INFO_D_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rx_info_d::R`](R) reader structure"]
impl crate::Readable for RX_INFO_D_SPEC {}
#[doc = "`reset()` method sets RX_INFO_D to value 0"]
impl crate::Resettable for RX_INFO_D_SPEC {}
