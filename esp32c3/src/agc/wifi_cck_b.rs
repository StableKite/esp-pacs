#[doc = "Register `WIFI_CCK_B` reader"]
pub type R = crate::R<WIFI_CCK_B_SPEC>;
#[doc = "Register `WIFI_CCK_B` writer"]
pub type W = crate::W<WIFI_CCK_B_SPEC>;
#[doc = "Field `CONFIG0` reader - Wi-Fi config0 at bit 0"]
pub type CONFIG0_R = crate::FieldReader<u16>;
#[doc = "Field `CONFIG0` writer - Wi-Fi config0 at bit 0"]
pub type CONFIG0_W<'a, REG> = crate::FieldWriter<'a, REG, 9, u16, crate::Safe>;
impl R {
    #[doc = "Bits 0:8 - Wi-Fi config0 at bit 0"]
    #[inline(always)]
    pub fn config0(&self) -> CONFIG0_R {
        CONFIG0_R::new((self.bits & 0x01ff) as u16)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("WIFI_CCK_B")
            .field("config0", &self.config0())
            .finish()
    }
}
impl W {
    #[doc = "Bits 0:8 - Wi-Fi config0 at bit 0"]
    #[inline(always)]
    pub fn config0(&mut self) -> CONFIG0_W<'_, WIFI_CCK_B_SPEC> {
        CONFIG0_W::new(self, 0)
    }
}
#[doc = "Wi-Fi receive configuration at 0x104\n\nYou can [`read`](crate::Reg::read) this register and get [`wifi_cck_b::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wifi_cck_b::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct WIFI_CCK_B_SPEC;
impl crate::RegisterSpec for WIFI_CCK_B_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`wifi_cck_b::R`](R) reader structure"]
impl crate::Readable for WIFI_CCK_B_SPEC {}
#[doc = "`write(|w| ..)` method takes [`wifi_cck_b::W`](W) writer structure"]
impl crate::Writable for WIFI_CCK_B_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets WIFI_CCK_B to value 0"]
impl crate::Resettable for WIFI_CCK_B_SPEC {}
