#[doc = "Register `RSSI` reader"]
pub type R = crate::R<RSSI_SPEC>;
#[doc = "Register `RSSI` writer"]
pub type W = crate::W<RSSI_SPEC>;
#[doc = "Field `CONFIG_0` reader - rssi control at bit 0"]
pub type CONFIG_0_R = crate::FieldReader<u16>;
#[doc = "Field `CONFIG_0` writer - rssi control at bit 0"]
pub type CONFIG_0_W<'a, REG> = crate::FieldWriter<'a, REG, 12, u16, crate::Safe>;
#[doc = "Field `CONFIG_17` reader - rssi control at bit 17"]
pub type CONFIG_17_R = crate::FieldReader<u16>;
#[doc = "Field `CONFIG_17` writer - rssi control at bit 17"]
pub type CONFIG_17_W<'a, REG> = crate::FieldWriter<'a, REG, 12, u16, crate::Safe>;
impl R {
    #[doc = "Bits 0:11 - rssi control at bit 0"]
    #[inline(always)]
    pub fn config_0(&self) -> CONFIG_0_R {
        CONFIG_0_R::new((self.bits & 0x0fff) as u16)
    }
    #[doc = "Bits 17:28 - rssi control at bit 17"]
    #[inline(always)]
    pub fn config_17(&self) -> CONFIG_17_R {
        CONFIG_17_R::new(((self.bits >> 17) & 0x0fff) as u16)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("RSSI")
            .field("config_0", &self.config_0())
            .field("config_17", &self.config_17())
            .finish()
    }
}
impl W {
    #[doc = "Bits 0:11 - rssi control at bit 0"]
    #[inline(always)]
    pub fn config_0(&mut self) -> CONFIG_0_W<'_, RSSI_SPEC> {
        CONFIG_0_W::new(self, 0)
    }
    #[doc = "Bits 17:28 - rssi control at bit 17"]
    #[inline(always)]
    pub fn config_17(&mut self) -> CONFIG_17_W<'_, RSSI_SPEC> {
        CONFIG_17_W::new(self, 17)
    }
}
#[doc = "Receiver rssi\n\nYou can [`read`](crate::Reg::read) this register and get [`rssi::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rssi::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RSSI_SPEC;
impl crate::RegisterSpec for RSSI_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rssi::R`](R) reader structure"]
impl crate::Readable for RSSI_SPEC {}
#[doc = "`write(|w| ..)` method takes [`rssi::W`](W) writer structure"]
impl crate::Writable for RSSI_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets RSSI to value 0"]
impl crate::Resettable for RSSI_SPEC {}
