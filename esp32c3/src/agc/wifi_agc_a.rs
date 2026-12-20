#[doc = "Register `WIFI_AGC_A` reader"]
pub type R = crate::R<WIFI_AGC_A_SPEC>;
#[doc = "Register `WIFI_AGC_A` writer"]
pub type W = crate::W<WIFI_AGC_A_SPEC>;
#[doc = "Field `CONFIG0` reader - Wi-Fi config0 at bit 0"]
pub type CONFIG0_R = crate::FieldReader<u32>;
#[doc = "Field `CONFIG0` writer - Wi-Fi config0 at bit 0"]
pub type CONFIG0_W<'a, REG> = crate::FieldWriter<'a, REG, 19, u32, crate::Safe>;
impl R {
    #[doc = "Bits 0:18 - Wi-Fi config0 at bit 0"]
    #[inline(always)]
    pub fn config0(&self) -> CONFIG0_R {
        CONFIG0_R::new(self.bits & 0x0007_ffff)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("WIFI_AGC_A")
            .field("config0", &self.config0())
            .finish()
    }
}
impl W {
    #[doc = "Bits 0:18 - Wi-Fi config0 at bit 0"]
    #[inline(always)]
    pub fn config0(&mut self) -> CONFIG0_W<'_, WIFI_AGC_A_SPEC> {
        CONFIG0_W::new(self, 0)
    }
}
#[doc = "Wi-Fi receive configuration at 0x5c\n\nYou can [`read`](crate::Reg::read) this register and get [`wifi_agc_a::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wifi_agc_a::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct WIFI_AGC_A_SPEC;
impl crate::RegisterSpec for WIFI_AGC_A_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`wifi_agc_a::R`](R) reader structure"]
impl crate::Readable for WIFI_AGC_A_SPEC {}
#[doc = "`write(|w| ..)` method takes [`wifi_agc_a::W`](W) writer structure"]
impl crate::Writable for WIFI_AGC_A_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets WIFI_AGC_A to value 0"]
impl crate::Resettable for WIFI_AGC_A_SPEC {}
