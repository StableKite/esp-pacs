#[doc = "Register `WIFI_THRESHOLD` reader"]
pub type R = crate::R<WIFI_THRESHOLD_SPEC>;
#[doc = "Register `WIFI_THRESHOLD` writer"]
pub type W = crate::W<WIFI_THRESHOLD_SPEC>;
#[doc = "Field `LEVEL` reader - Wi-Fi AGC threshold at bit 16"]
pub type LEVEL_R = crate::FieldReader;
#[doc = "Field `LEVEL` writer - Wi-Fi AGC threshold at bit 16"]
pub type LEVEL_W<'a, REG> = crate::FieldWriter<'a, REG, 8, u8, crate::Safe>;
impl R {
    #[doc = "Bits 16:23 - Wi-Fi AGC threshold at bit 16"]
    #[inline(always)]
    pub fn level(&self) -> LEVEL_R {
        LEVEL_R::new(((self.bits >> 16) & 0xff) as u8)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("WIFI_THRESHOLD")
            .field("level", &self.level())
            .finish()
    }
}
impl W {
    #[doc = "Bits 16:23 - Wi-Fi AGC threshold at bit 16"]
    #[inline(always)]
    pub fn level(&mut self) -> LEVEL_W<'_, WIFI_THRESHOLD_SPEC> {
        LEVEL_W::new(self, 16)
    }
}
#[doc = "Wi-Fi AGC threshold\n\nYou can [`read`](crate::Reg::read) this register and get [`wifi_threshold::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wifi_threshold::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct WIFI_THRESHOLD_SPEC;
impl crate::RegisterSpec for WIFI_THRESHOLD_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`wifi_threshold::R`](R) reader structure"]
impl crate::Readable for WIFI_THRESHOLD_SPEC {}
#[doc = "`write(|w| ..)` method takes [`wifi_threshold::W`](W) writer structure"]
impl crate::Writable for WIFI_THRESHOLD_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets WIFI_THRESHOLD to value 0"]
impl crate::Resettable for WIFI_THRESHOLD_SPEC {}
