#[doc = "Register `WIFI_SENSE_A` reader"]
pub type R = crate::R<WIFI_SENSE_A_SPEC>;
#[doc = "Register `WIFI_SENSE_A` writer"]
pub type W = crate::W<WIFI_SENSE_A_SPEC>;
#[doc = "Field `LEVEL` reader - Wi-Fi level at bit 23"]
pub type LEVEL_R = crate::FieldReader<u16>;
#[doc = "Field `LEVEL` writer - Wi-Fi level at bit 23"]
pub type LEVEL_W<'a, REG> = crate::FieldWriter<'a, REG, 9, u16, crate::Safe>;
impl R {
    #[doc = "Bits 23:31 - Wi-Fi level at bit 23"]
    #[inline(always)]
    pub fn level(&self) -> LEVEL_R {
        LEVEL_R::new(((self.bits >> 23) & 0x01ff) as u16)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("WIFI_SENSE_A")
            .field("level", &self.level())
            .finish()
    }
}
impl W {
    #[doc = "Bits 23:31 - Wi-Fi level at bit 23"]
    #[inline(always)]
    pub fn level(&mut self) -> LEVEL_W<'_, WIFI_SENSE_A_SPEC> {
        LEVEL_W::new(self, 23)
    }
}
#[doc = "Wi-Fi receive configuration at 0x10\n\nYou can [`read`](crate::Reg::read) this register and get [`wifi_sense_a::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wifi_sense_a::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct WIFI_SENSE_A_SPEC;
impl crate::RegisterSpec for WIFI_SENSE_A_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`wifi_sense_a::R`](R) reader structure"]
impl crate::Readable for WIFI_SENSE_A_SPEC {}
#[doc = "`write(|w| ..)` method takes [`wifi_sense_a::W`](W) writer structure"]
impl crate::Writable for WIFI_SENSE_A_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets WIFI_SENSE_A to value 0"]
impl crate::Resettable for WIFI_SENSE_A_SPEC {}
