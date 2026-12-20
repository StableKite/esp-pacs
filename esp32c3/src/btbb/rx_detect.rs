#[doc = "Register `RX_DETECT` reader"]
pub type R = crate::R<RX_DETECT_SPEC>;
#[doc = "Register `RX_DETECT` writer"]
pub type W = crate::W<RX_DETECT_SPEC>;
#[doc = "Field `CONFIG_0` reader - rx detect control at bit 0"]
pub type CONFIG_0_R = crate::FieldReader;
#[doc = "Field `CONFIG_0` writer - rx detect control at bit 0"]
pub type CONFIG_0_W<'a, REG> = crate::FieldWriter<'a, REG, 8, u8, crate::Safe>;
#[doc = "Field `CONFIG_16` reader - rx detect control at bit 16"]
pub type CONFIG_16_R = crate::FieldReader<u16>;
#[doc = "Field `CONFIG_16` writer - rx detect control at bit 16"]
pub type CONFIG_16_W<'a, REG> = crate::FieldWriter<'a, REG, 14, u16, crate::Safe>;
impl R {
    #[doc = "Bits 0:7 - rx detect control at bit 0"]
    #[inline(always)]
    pub fn config_0(&self) -> CONFIG_0_R {
        CONFIG_0_R::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 16:29 - rx detect control at bit 16"]
    #[inline(always)]
    pub fn config_16(&self) -> CONFIG_16_R {
        CONFIG_16_R::new(((self.bits >> 16) & 0x3fff) as u16)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("RX_DETECT")
            .field("config_0", &self.config_0())
            .field("config_16", &self.config_16())
            .finish()
    }
}
impl W {
    #[doc = "Bits 0:7 - rx detect control at bit 0"]
    #[inline(always)]
    pub fn config_0(&mut self) -> CONFIG_0_W<'_, RX_DETECT_SPEC> {
        CONFIG_0_W::new(self, 0)
    }
    #[doc = "Bits 16:29 - rx detect control at bit 16"]
    #[inline(always)]
    pub fn config_16(&mut self) -> CONFIG_16_W<'_, RX_DETECT_SPEC> {
        CONFIG_16_W::new(self, 16)
    }
}
#[doc = "Receiver rx detect\n\nYou can [`read`](crate::Reg::read) this register and get [`rx_detect::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rx_detect::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RX_DETECT_SPEC;
impl crate::RegisterSpec for RX_DETECT_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rx_detect::R`](R) reader structure"]
impl crate::Readable for RX_DETECT_SPEC {}
#[doc = "`write(|w| ..)` method takes [`rx_detect::W`](W) writer structure"]
impl crate::Writable for RX_DETECT_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets RX_DETECT to value 0"]
impl crate::Resettable for RX_DETECT_SPEC {}
