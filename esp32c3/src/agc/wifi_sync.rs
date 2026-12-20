#[doc = "Register `WIFI_SYNC` reader"]
pub type R = crate::R<WIFI_SYNC_SPEC>;
#[doc = "Register `WIFI_SYNC` writer"]
pub type W = crate::W<WIFI_SYNC_SPEC>;
#[doc = "Field `SYNC` reader - Wi-Fi AGC control at bit 7"]
pub type SYNC_R = crate::BitReader;
#[doc = "Field `SYNC` writer - Wi-Fi AGC control at bit 7"]
pub type SYNC_W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 7 - Wi-Fi AGC control at bit 7"]
    #[inline(always)]
    pub fn sync(&self) -> SYNC_R {
        SYNC_R::new(((self.bits >> 7) & 1) != 0)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("WIFI_SYNC")
            .field("sync", &self.sync())
            .finish()
    }
}
impl W {
    #[doc = "Bit 7 - Wi-Fi AGC control at bit 7"]
    #[inline(always)]
    pub fn sync(&mut self) -> SYNC_W<'_, WIFI_SYNC_SPEC> {
        SYNC_W::new(self, 7)
    }
}
#[doc = "Wi-Fi AGC control\n\nYou can [`read`](crate::Reg::read) this register and get [`wifi_sync::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wifi_sync::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct WIFI_SYNC_SPEC;
impl crate::RegisterSpec for WIFI_SYNC_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`wifi_sync::R`](R) reader structure"]
impl crate::Readable for WIFI_SYNC_SPEC {}
#[doc = "`write(|w| ..)` method takes [`wifi_sync::W`](W) writer structure"]
impl crate::Writable for WIFI_SYNC_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets WIFI_SYNC to value 0"]
impl crate::Resettable for WIFI_SYNC_SPEC {}
