#[doc = "Register `WIFI_CCK_A` reader"]
pub type R = crate::R<WIFI_CCK_A_SPEC>;
#[doc = "Register `WIFI_CCK_A` writer"]
pub type W = crate::W<WIFI_CCK_A_SPEC>;
#[doc = "Field `LEVEL` reader - Wi-Fi level at bit 0"]
pub type LEVEL_R = crate::FieldReader;
#[doc = "Field `LEVEL` writer - Wi-Fi level at bit 0"]
pub type LEVEL_W<'a, REG> = crate::FieldWriter<'a, REG, 8, u8, crate::Safe>;
#[doc = "Field `CONFIG8` reader - Wi-Fi config8 at bit 8"]
pub type CONFIG8_R = crate::FieldReader;
#[doc = "Field `CONFIG8` writer - Wi-Fi config8 at bit 8"]
pub type CONFIG8_W<'a, REG> = crate::FieldWriter<'a, REG, 6, u8, crate::Safe>;
#[doc = "Field `CONFIG16` reader - Wi-Fi config16 at bit 16"]
pub type CONFIG16_R = crate::FieldReader;
#[doc = "Field `CONFIG16` writer - Wi-Fi config16 at bit 16"]
pub type CONFIG16_W<'a, REG> = crate::FieldWriter<'a, REG, 6, u8, crate::Safe>;
impl R {
    #[doc = "Bits 0:7 - Wi-Fi level at bit 0"]
    #[inline(always)]
    pub fn level(&self) -> LEVEL_R {
        LEVEL_R::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:13 - Wi-Fi config8 at bit 8"]
    #[inline(always)]
    pub fn config8(&self) -> CONFIG8_R {
        CONFIG8_R::new(((self.bits >> 8) & 0x3f) as u8)
    }
    #[doc = "Bits 16:21 - Wi-Fi config16 at bit 16"]
    #[inline(always)]
    pub fn config16(&self) -> CONFIG16_R {
        CONFIG16_R::new(((self.bits >> 16) & 0x3f) as u8)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("WIFI_CCK_A")
            .field("level", &self.level())
            .field("config8", &self.config8())
            .field("config16", &self.config16())
            .finish()
    }
}
impl W {
    #[doc = "Bits 0:7 - Wi-Fi level at bit 0"]
    #[inline(always)]
    pub fn level(&mut self) -> LEVEL_W<'_, WIFI_CCK_A_SPEC> {
        LEVEL_W::new(self, 0)
    }
    #[doc = "Bits 8:13 - Wi-Fi config8 at bit 8"]
    #[inline(always)]
    pub fn config8(&mut self) -> CONFIG8_W<'_, WIFI_CCK_A_SPEC> {
        CONFIG8_W::new(self, 8)
    }
    #[doc = "Bits 16:21 - Wi-Fi config16 at bit 16"]
    #[inline(always)]
    pub fn config16(&mut self) -> CONFIG16_W<'_, WIFI_CCK_A_SPEC> {
        CONFIG16_W::new(self, 16)
    }
}
#[doc = "Wi-Fi receive configuration at 0x44\n\nYou can [`read`](crate::Reg::read) this register and get [`wifi_cck_a::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wifi_cck_a::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct WIFI_CCK_A_SPEC;
impl crate::RegisterSpec for WIFI_CCK_A_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`wifi_cck_a::R`](R) reader structure"]
impl crate::Readable for WIFI_CCK_A_SPEC {}
#[doc = "`write(|w| ..)` method takes [`wifi_cck_a::W`](W) writer structure"]
impl crate::Writable for WIFI_CCK_A_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets WIFI_CCK_A to value 0"]
impl crate::Resettable for WIFI_CCK_A_SPEC {}
