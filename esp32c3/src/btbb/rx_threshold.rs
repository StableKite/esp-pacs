#[doc = "Register `RX_THRESHOLD` reader"]
pub type R = crate::R<RX_THRESHOLD_SPEC>;
#[doc = "Register `RX_THRESHOLD` writer"]
pub type W = crate::W<RX_THRESHOLD_SPEC>;
#[doc = "Field `CONFIG_18` reader - rx threshold control at bit 18"]
pub type CONFIG_18_R = crate::FieldReader;
#[doc = "Field `CONFIG_18` writer - rx threshold control at bit 18"]
pub type CONFIG_18_W<'a, REG> = crate::FieldWriter<'a, REG, 5, u8, crate::Safe>;
impl R {
    #[doc = "Bits 18:22 - rx threshold control at bit 18"]
    #[inline(always)]
    pub fn config_18(&self) -> CONFIG_18_R {
        CONFIG_18_R::new(((self.bits >> 18) & 0x1f) as u8)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("RX_THRESHOLD")
            .field("config_18", &self.config_18())
            .finish()
    }
}
impl W {
    #[doc = "Bits 18:22 - rx threshold control at bit 18"]
    #[inline(always)]
    pub fn config_18(&mut self) -> CONFIG_18_W<'_, RX_THRESHOLD_SPEC> {
        CONFIG_18_W::new(self, 18)
    }
}
#[doc = "Receiver rx threshold\n\nYou can [`read`](crate::Reg::read) this register and get [`rx_threshold::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rx_threshold::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RX_THRESHOLD_SPEC;
impl crate::RegisterSpec for RX_THRESHOLD_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rx_threshold::R`](R) reader structure"]
impl crate::Readable for RX_THRESHOLD_SPEC {}
#[doc = "`write(|w| ..)` method takes [`rx_threshold::W`](W) writer structure"]
impl crate::Writable for RX_THRESHOLD_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets RX_THRESHOLD to value 0"]
impl crate::Resettable for RX_THRESHOLD_SPEC {}
