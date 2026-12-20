#[doc = "Register `TARGET` reader"]
pub type R = crate::R<TARGET_SPEC>;
#[doc = "Register `TARGET` writer"]
pub type W = crate::W<TARGET_SPEC>;
#[doc = "Field `WIFI_DISABLE` reader - Disable Wi-Fi AGC"]
pub type WIFI_DISABLE_R = crate::BitReader;
#[doc = "Field `WIFI_DISABLE` writer - Disable Wi-Fi AGC"]
pub type WIFI_DISABLE_W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CONFIG_1` reader - target control at bit 1"]
pub type CONFIG_1_R = crate::FieldReader;
#[doc = "Field `CONFIG_1` writer - target control at bit 1"]
pub type CONFIG_1_W<'a, REG> = crate::FieldWriter<'a, REG, 5, u8, crate::Safe>;
#[doc = "Field `COEX_CONFIG` reader - Coexistence configuration"]
pub type COEX_CONFIG_R = crate::FieldReader;
#[doc = "Field `COEX_CONFIG` writer - Coexistence configuration"]
pub type COEX_CONFIG_W<'a, REG> = crate::FieldWriter<'a, REG, 2, u8, crate::Safe>;
#[doc = "Field `CONFIG_8` reader - target control at bit 8"]
pub type CONFIG_8_R = crate::FieldReader<u16>;
#[doc = "Field `CONFIG_8` writer - target control at bit 8"]
pub type CONFIG_8_W<'a, REG> = crate::FieldWriter<'a, REG, 15, u16, crate::Safe>;
#[doc = "Field `CONFIG_29` reader - target control at bit 29"]
pub type CONFIG_29_R = crate::FieldReader;
#[doc = "Field `CONFIG_29` writer - target control at bit 29"]
pub type CONFIG_29_W<'a, REG> = crate::FieldWriter<'a, REG, 3, u8, crate::Safe>;
impl R {
    #[doc = "Bit 0 - Disable Wi-Fi AGC"]
    #[inline(always)]
    pub fn wifi_disable(&self) -> WIFI_DISABLE_R {
        WIFI_DISABLE_R::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 1:5 - target control at bit 1"]
    #[inline(always)]
    pub fn config_1(&self) -> CONFIG_1_R {
        CONFIG_1_R::new(((self.bits >> 1) & 0x1f) as u8)
    }
    #[doc = "Bits 6:7 - Coexistence configuration"]
    #[inline(always)]
    pub fn coex_config(&self) -> COEX_CONFIG_R {
        COEX_CONFIG_R::new(((self.bits >> 6) & 3) as u8)
    }
    #[doc = "Bits 8:22 - target control at bit 8"]
    #[inline(always)]
    pub fn config_8(&self) -> CONFIG_8_R {
        CONFIG_8_R::new(((self.bits >> 8) & 0x7fff) as u16)
    }
    #[doc = "Bits 29:31 - target control at bit 29"]
    #[inline(always)]
    pub fn config_29(&self) -> CONFIG_29_R {
        CONFIG_29_R::new(((self.bits >> 29) & 7) as u8)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("TARGET")
            .field("wifi_disable", &self.wifi_disable())
            .field("config_1", &self.config_1())
            .field("coex_config", &self.coex_config())
            .field("config_8", &self.config_8())
            .field("config_29", &self.config_29())
            .finish()
    }
}
impl W {
    #[doc = "Bit 0 - Disable Wi-Fi AGC"]
    #[inline(always)]
    pub fn wifi_disable(&mut self) -> WIFI_DISABLE_W<'_, TARGET_SPEC> {
        WIFI_DISABLE_W::new(self, 0)
    }
    #[doc = "Bits 1:5 - target control at bit 1"]
    #[inline(always)]
    pub fn config_1(&mut self) -> CONFIG_1_W<'_, TARGET_SPEC> {
        CONFIG_1_W::new(self, 1)
    }
    #[doc = "Bits 6:7 - Coexistence configuration"]
    #[inline(always)]
    pub fn coex_config(&mut self) -> COEX_CONFIG_W<'_, TARGET_SPEC> {
        COEX_CONFIG_W::new(self, 6)
    }
    #[doc = "Bits 8:22 - target control at bit 8"]
    #[inline(always)]
    pub fn config_8(&mut self) -> CONFIG_8_W<'_, TARGET_SPEC> {
        CONFIG_8_W::new(self, 8)
    }
    #[doc = "Bits 29:31 - target control at bit 29"]
    #[inline(always)]
    pub fn config_29(&mut self) -> CONFIG_29_W<'_, TARGET_SPEC> {
        CONFIG_29_W::new(self, 29)
    }
}
#[doc = "Receiver target\n\nYou can [`read`](crate::Reg::read) this register and get [`target::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`target::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TARGET_SPEC;
impl crate::RegisterSpec for TARGET_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`target::R`](R) reader structure"]
impl crate::Readable for TARGET_SPEC {}
#[doc = "`write(|w| ..)` method takes [`target::W`](W) writer structure"]
impl crate::Writable for TARGET_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets TARGET to value 0"]
impl crate::Resettable for TARGET_SPEC {}
