#[doc = "Register `RX_STATS%s` reader"]
pub type R = crate::R<RX_STATS_SPEC>;
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
#[doc = "Receive statistics in hardware order\n\nYou can [`read`](crate::Reg::read) this register and get [`rx_stats::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RX_STATS_SPEC;
impl crate::RegisterSpec for RX_STATS_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rx_stats::R`](R) reader structure"]
impl crate::Readable for RX_STATS_SPEC {}
#[doc = "`reset()` method sets RX_STATS%s to value 0"]
impl crate::Resettable for RX_STATS_SPEC {}
