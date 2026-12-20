#[doc = "Register `WIFI_LEVEL` reader"]
pub type R = crate::R<WIFI_LEVEL_SPEC>;
#[doc = "Register `WIFI_LEVEL` writer"]
pub type W = crate::W<WIFI_LEVEL_SPEC>;
#[doc = "Field `LEVEL` reader - Wi-Fi level at bit 18"]
pub type LEVEL_R = crate::FieldReader;
#[doc = "Field `LEVEL` writer - Wi-Fi level at bit 18"]
pub type LEVEL_W<'a, REG> = crate::FieldWriter<'a, REG, 7, u8, crate::Safe>;
impl R {
    #[doc = "Bits 18:24 - Wi-Fi level at bit 18"]
    #[inline(always)]
    pub fn level(&self) -> LEVEL_R {
        LEVEL_R::new(((self.bits >> 18) & 0x7f) as u8)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("WIFI_LEVEL")
            .field("level", &self.level())
            .finish()
    }
}
impl W {
    #[doc = "Bits 18:24 - Wi-Fi level at bit 18"]
    #[inline(always)]
    pub fn level(&mut self) -> LEVEL_W<'_, WIFI_LEVEL_SPEC> {
        LEVEL_W::new(self, 18)
    }
}
#[doc = "Wi-Fi receive configuration at 0x13c\n\nYou can [`read`](crate::Reg::read) this register and get [`wifi_level::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wifi_level::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct WIFI_LEVEL_SPEC;
impl crate::RegisterSpec for WIFI_LEVEL_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`wifi_level::R`](R) reader structure"]
impl crate::Readable for WIFI_LEVEL_SPEC {}
#[doc = "`write(|w| ..)` method takes [`wifi_level::W`](W) writer structure"]
impl crate::Writable for WIFI_LEVEL_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets WIFI_LEVEL to value 0"]
impl crate::Resettable for WIFI_LEVEL_SPEC {}
