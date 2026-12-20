#[doc = "Register `RX_CFG` reader"]
pub type R = crate::R<RX_CFG_SPEC>;
#[doc = "Register `RX_CFG` writer"]
pub type W = crate::W<RX_CFG_SPEC>;
#[doc = "Field `MODE` reader - Receive calibration mode"]
pub type MODE_R = crate::BitReader;
#[doc = "Field `MODE` writer - Receive calibration mode"]
pub type MODE_W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 27 - Receive calibration mode"]
    #[inline(always)]
    pub fn mode(&self) -> MODE_R {
        MODE_R::new(((self.bits >> 27) & 1) != 0)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("RX_CFG")
            .field("mode", &self.mode())
            .finish()
    }
}
impl W {
    #[doc = "Bit 27 - Receive calibration mode"]
    #[inline(always)]
    pub fn mode(&mut self) -> MODE_W<'_, RX_CFG_SPEC> {
        MODE_W::new(self, 27)
    }
}
#[doc = "Receiver calibration configuration\n\nYou can [`read`](crate::Reg::read) this register and get [`rx_cfg::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rx_cfg::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RX_CFG_SPEC;
impl crate::RegisterSpec for RX_CFG_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rx_cfg::R`](R) reader structure"]
impl crate::Readable for RX_CFG_SPEC {}
#[doc = "`write(|w| ..)` method takes [`rx_cfg::W`](W) writer structure"]
impl crate::Writable for RX_CFG_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets RX_CFG to value 0"]
impl crate::Resettable for RX_CFG_SPEC {}
