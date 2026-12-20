#[doc = "Register `RX_SETUP` reader"]
pub type R = crate::R<RX_SETUP_SPEC>;
#[doc = "Register `RX_SETUP` writer"]
pub type W = crate::W<RX_SETUP_SPEC>;
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "Baseband receive configuration\n\nYou can [`read`](crate::Reg::read) this register and get [`rx_setup::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rx_setup::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RX_SETUP_SPEC;
impl crate::RegisterSpec for RX_SETUP_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rx_setup::R`](R) reader structure"]
impl crate::Readable for RX_SETUP_SPEC {}
#[doc = "`write(|w| ..)` method takes [`rx_setup::W`](W) writer structure"]
impl crate::Writable for RX_SETUP_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets RX_SETUP to value 0"]
impl crate::Resettable for RX_SETUP_SPEC {}
