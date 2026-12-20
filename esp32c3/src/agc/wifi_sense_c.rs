#[doc = "Register `WIFI_SENSE_C` reader"]
pub type R = crate::R<WIFI_SENSE_C_SPEC>;
#[doc = "Register `WIFI_SENSE_C` writer"]
pub type W = crate::W<WIFI_SENSE_C_SPEC>;
#[doc = "Field `LOW` reader - Wi-Fi low at bit 0"]
pub type LOW_R = crate::FieldReader<u16>;
#[doc = "Field `LOW` writer - Wi-Fi low at bit 0"]
pub type LOW_W<'a, REG> = crate::FieldWriter<'a, REG, 10, u16, crate::Safe>;
#[doc = "Field `MID` reader - Wi-Fi mid at bit 10"]
pub type MID_R = crate::FieldReader<u16>;
#[doc = "Field `MID` writer - Wi-Fi mid at bit 10"]
pub type MID_W<'a, REG> = crate::FieldWriter<'a, REG, 10, u16, crate::Safe>;
#[doc = "Field `HIGH` reader - Wi-Fi high at bit 20"]
pub type HIGH_R = crate::FieldReader<u16>;
#[doc = "Field `HIGH` writer - Wi-Fi high at bit 20"]
pub type HIGH_W<'a, REG> = crate::FieldWriter<'a, REG, 10, u16, crate::Safe>;
impl R {
    #[doc = "Bits 0:9 - Wi-Fi low at bit 0"]
    #[inline(always)]
    pub fn low(&self) -> LOW_R {
        LOW_R::new((self.bits & 0x03ff) as u16)
    }
    #[doc = "Bits 10:19 - Wi-Fi mid at bit 10"]
    #[inline(always)]
    pub fn mid(&self) -> MID_R {
        MID_R::new(((self.bits >> 10) & 0x03ff) as u16)
    }
    #[doc = "Bits 20:29 - Wi-Fi high at bit 20"]
    #[inline(always)]
    pub fn high(&self) -> HIGH_R {
        HIGH_R::new(((self.bits >> 20) & 0x03ff) as u16)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("WIFI_SENSE_C")
            .field("low", &self.low())
            .field("mid", &self.mid())
            .field("high", &self.high())
            .finish()
    }
}
impl W {
    #[doc = "Bits 0:9 - Wi-Fi low at bit 0"]
    #[inline(always)]
    pub fn low(&mut self) -> LOW_W<'_, WIFI_SENSE_C_SPEC> {
        LOW_W::new(self, 0)
    }
    #[doc = "Bits 10:19 - Wi-Fi mid at bit 10"]
    #[inline(always)]
    pub fn mid(&mut self) -> MID_W<'_, WIFI_SENSE_C_SPEC> {
        MID_W::new(self, 10)
    }
    #[doc = "Bits 20:29 - Wi-Fi high at bit 20"]
    #[inline(always)]
    pub fn high(&mut self) -> HIGH_W<'_, WIFI_SENSE_C_SPEC> {
        HIGH_W::new(self, 20)
    }
}
#[doc = "Wi-Fi receive configuration at 0xcc\n\nYou can [`read`](crate::Reg::read) this register and get [`wifi_sense_c::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wifi_sense_c::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct WIFI_SENSE_C_SPEC;
impl crate::RegisterSpec for WIFI_SENSE_C_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`wifi_sense_c::R`](R) reader structure"]
impl crate::Readable for WIFI_SENSE_C_SPEC {}
#[doc = "`write(|w| ..)` method takes [`wifi_sense_c::W`](W) writer structure"]
impl crate::Writable for WIFI_SENSE_C_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets WIFI_SENSE_C to value 0"]
impl crate::Resettable for WIFI_SENSE_C_SPEC {}
