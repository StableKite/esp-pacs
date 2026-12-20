#[doc = "Register `WIFI_CCK_D` reader"]
pub type R = crate::R<WIFI_CCK_D_SPEC>;
#[doc = "Register `WIFI_CCK_D` writer"]
pub type W = crate::W<WIFI_CCK_D_SPEC>;
#[doc = "Field `CONFIG12` reader - Wi-Fi config12 at bit 12"]
pub type CONFIG12_R = crate::FieldReader;
#[doc = "Field `CONFIG12` writer - Wi-Fi config12 at bit 12"]
pub type CONFIG12_W<'a, REG> = crate::FieldWriter<'a, REG, 4, u8, crate::Safe>;
impl R {
    #[doc = "Bits 12:15 - Wi-Fi config12 at bit 12"]
    #[inline(always)]
    pub fn config12(&self) -> CONFIG12_R {
        CONFIG12_R::new(((self.bits >> 12) & 0x0f) as u8)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("WIFI_CCK_D")
            .field("config12", &self.config12())
            .finish()
    }
}
impl W {
    #[doc = "Bits 12:15 - Wi-Fi config12 at bit 12"]
    #[inline(always)]
    pub fn config12(&mut self) -> CONFIG12_W<'_, WIFI_CCK_D_SPEC> {
        CONFIG12_W::new(self, 12)
    }
}
#[doc = "Wi-Fi receive configuration at 0x804\n\nYou can [`read`](crate::Reg::read) this register and get [`wifi_cck_d::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wifi_cck_d::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct WIFI_CCK_D_SPEC;
impl crate::RegisterSpec for WIFI_CCK_D_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`wifi_cck_d::R`](R) reader structure"]
impl crate::Readable for WIFI_CCK_D_SPEC {}
#[doc = "`write(|w| ..)` method takes [`wifi_cck_d::W`](W) writer structure"]
impl crate::Writable for WIFI_CCK_D_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets WIFI_CCK_D to value 0"]
impl crate::Resettable for WIFI_CCK_D_SPEC {}
