#[doc = "Register `WIFI_AGC_MODE` reader"]
pub type R = crate::R<WIFI_AGC_MODE_SPEC>;
#[doc = "Register `WIFI_AGC_MODE` writer"]
pub type W = crate::W<WIFI_AGC_MODE_SPEC>;
#[doc = "Field `OPTION8` reader - AGC control at bit 8"]
pub type OPTION8_R = crate::BitReader;
#[doc = "Field `OPTION8` writer - AGC control at bit 8"]
pub type OPTION8_W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 8 - AGC control at bit 8"]
    #[inline(always)]
    pub fn option8(&self) -> OPTION8_R {
        OPTION8_R::new(((self.bits >> 8) & 1) != 0)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("WIFI_AGC_MODE")
            .field("option8", &self.option8())
            .finish()
    }
}
impl W {
    #[doc = "Bit 8 - AGC control at bit 8"]
    #[inline(always)]
    pub fn option8(&mut self) -> OPTION8_W<'_, WIFI_AGC_MODE_SPEC> {
        OPTION8_W::new(self, 8)
    }
}
#[doc = "Wi-Fi automatic gain control mode\n\nYou can [`read`](crate::Reg::read) this register and get [`wifi_agc_mode::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wifi_agc_mode::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct WIFI_AGC_MODE_SPEC;
impl crate::RegisterSpec for WIFI_AGC_MODE_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`wifi_agc_mode::R`](R) reader structure"]
impl crate::Readable for WIFI_AGC_MODE_SPEC {}
#[doc = "`write(|w| ..)` method takes [`wifi_agc_mode::W`](W) writer structure"]
impl crate::Writable for WIFI_AGC_MODE_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets WIFI_AGC_MODE to value 0"]
impl crate::Resettable for WIFI_AGC_MODE_SPEC {}
