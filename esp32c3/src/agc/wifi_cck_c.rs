#[doc = "Register `WIFI_CCK_C` reader"]
pub type R = crate::R<WIFI_CCK_C_SPEC>;
#[doc = "Register `WIFI_CCK_C` writer"]
pub type W = crate::W<WIFI_CCK_C_SPEC>;
#[doc = "Field `CONFIG0` reader - Wi-Fi config0 at bit 0"]
pub type CONFIG0_R = crate::FieldReader;
#[doc = "Field `CONFIG0` writer - Wi-Fi config0 at bit 0"]
pub type CONFIG0_W<'a, REG> = crate::FieldWriter<'a, REG, 4, u8, crate::Safe>;
#[doc = "Field `CONFIG10` reader - Wi-Fi config10 at bit 10"]
pub type CONFIG10_R = crate::FieldReader;
#[doc = "Field `CONFIG10` writer - Wi-Fi config10 at bit 10"]
pub type CONFIG10_W<'a, REG> = crate::FieldWriter<'a, REG, 6, u8, crate::Safe>;
#[doc = "Field `LEVEL` reader - Wi-Fi level at bit 16"]
pub type LEVEL_R = crate::FieldReader;
#[doc = "Field `LEVEL` writer - Wi-Fi level at bit 16"]
pub type LEVEL_W<'a, REG> = crate::FieldWriter<'a, REG, 8, u8, crate::Safe>;
impl R {
    #[doc = "Bits 0:3 - Wi-Fi config0 at bit 0"]
    #[inline(always)]
    pub fn config0(&self) -> CONFIG0_R {
        CONFIG0_R::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bits 10:15 - Wi-Fi config10 at bit 10"]
    #[inline(always)]
    pub fn config10(&self) -> CONFIG10_R {
        CONFIG10_R::new(((self.bits >> 10) & 0x3f) as u8)
    }
    #[doc = "Bits 16:23 - Wi-Fi level at bit 16"]
    #[inline(always)]
    pub fn level(&self) -> LEVEL_R {
        LEVEL_R::new(((self.bits >> 16) & 0xff) as u8)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("WIFI_CCK_C")
            .field("config0", &self.config0())
            .field("config10", &self.config10())
            .field("level", &self.level())
            .finish()
    }
}
impl W {
    #[doc = "Bits 0:3 - Wi-Fi config0 at bit 0"]
    #[inline(always)]
    pub fn config0(&mut self) -> CONFIG0_W<'_, WIFI_CCK_C_SPEC> {
        CONFIG0_W::new(self, 0)
    }
    #[doc = "Bits 10:15 - Wi-Fi config10 at bit 10"]
    #[inline(always)]
    pub fn config10(&mut self) -> CONFIG10_W<'_, WIFI_CCK_C_SPEC> {
        CONFIG10_W::new(self, 10)
    }
    #[doc = "Bits 16:23 - Wi-Fi level at bit 16"]
    #[inline(always)]
    pub fn level(&mut self) -> LEVEL_W<'_, WIFI_CCK_C_SPEC> {
        LEVEL_W::new(self, 16)
    }
}
#[doc = "Wi-Fi receive configuration at 0x124\n\nYou can [`read`](crate::Reg::read) this register and get [`wifi_cck_c::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wifi_cck_c::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct WIFI_CCK_C_SPEC;
impl crate::RegisterSpec for WIFI_CCK_C_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`wifi_cck_c::R`](R) reader structure"]
impl crate::Readable for WIFI_CCK_C_SPEC {}
#[doc = "`write(|w| ..)` method takes [`wifi_cck_c::W`](W) writer structure"]
impl crate::Writable for WIFI_CCK_C_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets WIFI_CCK_C to value 0"]
impl crate::Resettable for WIFI_CCK_C_SPEC {}
