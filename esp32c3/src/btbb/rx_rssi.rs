#[doc = "Register `RX_RSSI` reader"]
pub type R = crate::R<RX_RSSI_SPEC>;
#[doc = "Register `RX_RSSI` writer"]
pub type W = crate::W<RX_RSSI_SPEC>;
#[doc = "Field `CONFIG_0` reader - rx rssi control at bit 0"]
pub type CONFIG_0_R = crate::FieldReader<u16>;
#[doc = "Field `CONFIG_0` writer - rx rssi control at bit 0"]
pub type CONFIG_0_W<'a, REG> = crate::FieldWriter<'a, REG, 16, u16, crate::Safe>;
#[doc = "Field `CONFIG_16` reader - rx rssi control at bit 16"]
pub type CONFIG_16_R = crate::FieldReader;
#[doc = "Field `CONFIG_16` writer - rx rssi control at bit 16"]
pub type CONFIG_16_W<'a, REG> = crate::FieldWriter<'a, REG, 2, u8, crate::Safe>;
#[doc = "Field `CONFIG_19` reader - rx rssi control at bit 19"]
pub type CONFIG_19_R = crate::FieldReader<u16>;
#[doc = "Field `CONFIG_19` writer - rx rssi control at bit 19"]
pub type CONFIG_19_W<'a, REG> = crate::FieldWriter<'a, REG, 12, u16, crate::Safe>;
impl R {
    #[doc = "Bits 0:15 - rx rssi control at bit 0"]
    #[inline(always)]
    pub fn config_0(&self) -> CONFIG_0_R {
        CONFIG_0_R::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:17 - rx rssi control at bit 16"]
    #[inline(always)]
    pub fn config_16(&self) -> CONFIG_16_R {
        CONFIG_16_R::new(((self.bits >> 16) & 3) as u8)
    }
    #[doc = "Bits 19:30 - rx rssi control at bit 19"]
    #[inline(always)]
    pub fn config_19(&self) -> CONFIG_19_R {
        CONFIG_19_R::new(((self.bits >> 19) & 0x0fff) as u16)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("RX_RSSI")
            .field("config_0", &self.config_0())
            .field("config_16", &self.config_16())
            .field("config_19", &self.config_19())
            .finish()
    }
}
impl W {
    #[doc = "Bits 0:15 - rx rssi control at bit 0"]
    #[inline(always)]
    pub fn config_0(&mut self) -> CONFIG_0_W<'_, RX_RSSI_SPEC> {
        CONFIG_0_W::new(self, 0)
    }
    #[doc = "Bits 16:17 - rx rssi control at bit 16"]
    #[inline(always)]
    pub fn config_16(&mut self) -> CONFIG_16_W<'_, RX_RSSI_SPEC> {
        CONFIG_16_W::new(self, 16)
    }
    #[doc = "Bits 19:30 - rx rssi control at bit 19"]
    #[inline(always)]
    pub fn config_19(&mut self) -> CONFIG_19_W<'_, RX_RSSI_SPEC> {
        CONFIG_19_W::new(self, 19)
    }
}
#[doc = "Receiver rx rssi\n\nYou can [`read`](crate::Reg::read) this register and get [`rx_rssi::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rx_rssi::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RX_RSSI_SPEC;
impl crate::RegisterSpec for RX_RSSI_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rx_rssi::R`](R) reader structure"]
impl crate::Readable for RX_RSSI_SPEC {}
#[doc = "`write(|w| ..)` method takes [`rx_rssi::W`](W) writer structure"]
impl crate::Writable for RX_RSSI_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets RX_RSSI to value 0"]
impl crate::Resettable for RX_RSSI_SPEC {}
