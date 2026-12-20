#[doc = "Register `WIFI_RATE_A` reader"]
pub type R = crate::R<WIFI_RATE_A_SPEC>;
#[doc = "Register `WIFI_RATE_A` writer"]
pub type W = crate::W<WIFI_RATE_A_SPEC>;
#[doc = "Field `OPTION10` reader - Wi-Fi option10 at bit 10"]
pub type OPTION10_R = crate::BitReader;
#[doc = "Field `OPTION10` writer - Wi-Fi option10 at bit 10"]
pub type OPTION10_W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `OPTION11` reader - Wi-Fi option11 at bit 11"]
pub type OPTION11_R = crate::BitReader;
#[doc = "Field `OPTION11` writer - Wi-Fi option11 at bit 11"]
pub type OPTION11_W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 10 - Wi-Fi option10 at bit 10"]
    #[inline(always)]
    pub fn option10(&self) -> OPTION10_R {
        OPTION10_R::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - Wi-Fi option11 at bit 11"]
    #[inline(always)]
    pub fn option11(&self) -> OPTION11_R {
        OPTION11_R::new(((self.bits >> 11) & 1) != 0)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("WIFI_RATE_A")
            .field("option10", &self.option10())
            .field("option11", &self.option11())
            .finish()
    }
}
impl W {
    #[doc = "Bit 10 - Wi-Fi option10 at bit 10"]
    #[inline(always)]
    pub fn option10(&mut self) -> OPTION10_W<'_, WIFI_RATE_A_SPEC> {
        OPTION10_W::new(self, 10)
    }
    #[doc = "Bit 11 - Wi-Fi option11 at bit 11"]
    #[inline(always)]
    pub fn option11(&mut self) -> OPTION11_W<'_, WIFI_RATE_A_SPEC> {
        OPTION11_W::new(self, 11)
    }
}
#[doc = "Wi-Fi receive configuration at 0x860\n\nYou can [`read`](crate::Reg::read) this register and get [`wifi_rate_a::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wifi_rate_a::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct WIFI_RATE_A_SPEC;
impl crate::RegisterSpec for WIFI_RATE_A_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`wifi_rate_a::R`](R) reader structure"]
impl crate::Readable for WIFI_RATE_A_SPEC {}
#[doc = "`write(|w| ..)` method takes [`wifi_rate_a::W`](W) writer structure"]
impl crate::Writable for WIFI_RATE_A_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets WIFI_RATE_A to value 0"]
impl crate::Resettable for WIFI_RATE_A_SPEC {}
