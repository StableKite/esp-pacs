#[doc = "Register `RX_DMA_REGION` reader"]
pub type R = crate::R<RX_DMA_REGION_SPEC>;
#[doc = "Register `RX_DMA_REGION` writer"]
pub type W = crate::W<RX_DMA_REGION_SPEC>;
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "High address bits of the receive DMA memory window\n\nYou can [`read`](crate::Reg::read) this register and get [`rx_dma_region::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rx_dma_region::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RX_DMA_REGION_SPEC;
impl crate::RegisterSpec for RX_DMA_REGION_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rx_dma_region::R`](R) reader structure"]
impl crate::Readable for RX_DMA_REGION_SPEC {}
#[doc = "`write(|w| ..)` method takes [`rx_dma_region::W`](W) writer structure"]
impl crate::Writable for RX_DMA_REGION_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets RX_DMA_REGION to value 0"]
impl crate::Resettable for RX_DMA_REGION_SPEC {}
