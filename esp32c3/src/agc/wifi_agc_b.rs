#[doc = "Register `WIFI_AGC_B` reader"]
pub type R = crate::R<WIFI_AGC_B_SPEC>;
#[doc = "Register `WIFI_AGC_B` writer"]
pub type W = crate::W<WIFI_AGC_B_SPEC>;
#[doc = "Field `CONFIG4` reader - Wi-Fi config4 at bit 4"]
pub type CONFIG4_R = crate::FieldReader;
#[doc = "Field `CONFIG4` writer - Wi-Fi config4 at bit 4"]
pub type CONFIG4_W<'a, REG> = crate::FieldWriter<'a, REG, 8, u8, crate::Safe>;
impl R {
    #[doc = "Bits 4:11 - Wi-Fi config4 at bit 4"]
    #[inline(always)]
    pub fn config4(&self) -> CONFIG4_R {
        CONFIG4_R::new(((self.bits >> 4) & 0xff) as u8)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("WIFI_AGC_B")
            .field("config4", &self.config4())
            .finish()
    }
}
impl W {
    #[doc = "Bits 4:11 - Wi-Fi config4 at bit 4"]
    #[inline(always)]
    pub fn config4(&mut self) -> CONFIG4_W<'_, WIFI_AGC_B_SPEC> {
        CONFIG4_W::new(self, 4)
    }
}
#[doc = "Wi-Fi receive configuration at 0x134\n\nYou can [`read`](crate::Reg::read) this register and get [`wifi_agc_b::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wifi_agc_b::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct WIFI_AGC_B_SPEC;
impl crate::RegisterSpec for WIFI_AGC_B_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`wifi_agc_b::R`](R) reader structure"]
impl crate::Readable for WIFI_AGC_B_SPEC {}
#[doc = "`write(|w| ..)` method takes [`wifi_agc_b::W`](W) writer structure"]
impl crate::Writable for WIFI_AGC_B_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets WIFI_AGC_B to value 0"]
impl crate::Resettable for WIFI_AGC_B_SPEC {}
