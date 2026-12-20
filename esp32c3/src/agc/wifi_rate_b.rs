#[doc = "Register `WIFI_RATE_B` reader"]
pub type R = crate::R<WIFI_RATE_B_SPEC>;
#[doc = "Register `WIFI_RATE_B` writer"]
pub type W = crate::W<WIFI_RATE_B_SPEC>;
#[doc = "Field `OPTION11` reader - Wi-Fi option11 at bit 11"]
pub type OPTION11_R = crate::BitReader;
#[doc = "Field `OPTION11` writer - Wi-Fi option11 at bit 11"]
pub type OPTION11_W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 11 - Wi-Fi option11 at bit 11"]
    #[inline(always)]
    pub fn option11(&self) -> OPTION11_R {
        OPTION11_R::new(((self.bits >> 11) & 1) != 0)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("WIFI_RATE_B")
            .field("option11", &self.option11())
            .finish()
    }
}
impl W {
    #[doc = "Bit 11 - Wi-Fi option11 at bit 11"]
    #[inline(always)]
    pub fn option11(&mut self) -> OPTION11_W<'_, WIFI_RATE_B_SPEC> {
        OPTION11_W::new(self, 11)
    }
}
#[doc = "Wi-Fi receive configuration at 0x87c\n\nYou can [`read`](crate::Reg::read) this register and get [`wifi_rate_b::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wifi_rate_b::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct WIFI_RATE_B_SPEC;
impl crate::RegisterSpec for WIFI_RATE_B_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`wifi_rate_b::R`](R) reader structure"]
impl crate::Readable for WIFI_RATE_B_SPEC {}
#[doc = "`write(|w| ..)` method takes [`wifi_rate_b::W`](W) writer structure"]
impl crate::Writable for WIFI_RATE_B_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets WIFI_RATE_B to value 0"]
impl crate::Resettable for WIFI_RATE_B_SPEC {}
