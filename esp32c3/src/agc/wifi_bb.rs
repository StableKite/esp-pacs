#[doc = "Register `WIFI_BB` reader"]
pub type R = crate::R<WIFI_BB_SPEC>;
#[doc = "Register `WIFI_BB` writer"]
pub type W = crate::W<WIFI_BB_SPEC>;
#[doc = "Field `CONFIG13` reader - Configuration at bit 13"]
pub type CONFIG13_R = crate::FieldReader;
#[doc = "Field `CONFIG13` writer - Configuration at bit 13"]
pub type CONFIG13_W<'a, REG> = crate::FieldWriter<'a, REG, 2, u8, crate::Safe>;
impl R {
    #[doc = "Bits 13:14 - Configuration at bit 13"]
    #[inline(always)]
    pub fn config13(&self) -> CONFIG13_R {
        CONFIG13_R::new(((self.bits >> 13) & 3) as u8)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("WIFI_BB")
            .field("config13", &self.config13())
            .finish()
    }
}
impl W {
    #[doc = "Bits 13:14 - Configuration at bit 13"]
    #[inline(always)]
    pub fn config13(&mut self) -> CONFIG13_W<'_, WIFI_BB_SPEC> {
        CONFIG13_W::new(self, 13)
    }
}
#[doc = "Wi-Fi baseband settings\n\nYou can [`read`](crate::Reg::read) this register and get [`wifi_bb::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wifi_bb::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct WIFI_BB_SPEC;
impl crate::RegisterSpec for WIFI_BB_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`wifi_bb::R`](R) reader structure"]
impl crate::Readable for WIFI_BB_SPEC {}
#[doc = "`write(|w| ..)` method takes [`wifi_bb::W`](W) writer structure"]
impl crate::Writable for WIFI_BB_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets WIFI_BB to value 0"]
impl crate::Resettable for WIFI_BB_SPEC {}
