#[doc = "Register `GAIN_TRACK` reader"]
pub type R = crate::R<GAIN_TRACK_SPEC>;
#[doc = "Register `GAIN_TRACK` writer"]
pub type W = crate::W<GAIN_TRACK_SPEC>;
#[doc = "Field `CONFIG_0` reader - gain track control at bit 0"]
pub type CONFIG_0_R = crate::FieldReader<u16>;
#[doc = "Field `CONFIG_0` writer - gain track control at bit 0"]
pub type CONFIG_0_W<'a, REG> = crate::FieldWriter<'a, REG, 15, u16, crate::Safe>;
impl R {
    #[doc = "Bits 0:14 - gain track control at bit 0"]
    #[inline(always)]
    pub fn config_0(&self) -> CONFIG_0_R {
        CONFIG_0_R::new((self.bits & 0x7fff) as u16)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("GAIN_TRACK")
            .field("config_0", &self.config_0())
            .finish()
    }
}
impl W {
    #[doc = "Bits 0:14 - gain track control at bit 0"]
    #[inline(always)]
    pub fn config_0(&mut self) -> CONFIG_0_W<'_, GAIN_TRACK_SPEC> {
        CONFIG_0_W::new(self, 0)
    }
}
#[doc = "Receiver gain track\n\nYou can [`read`](crate::Reg::read) this register and get [`gain_track::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gain_track::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct GAIN_TRACK_SPEC;
impl crate::RegisterSpec for GAIN_TRACK_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`gain_track::R`](R) reader structure"]
impl crate::Readable for GAIN_TRACK_SPEC {}
#[doc = "`write(|w| ..)` method takes [`gain_track::W`](W) writer structure"]
impl crate::Writable for GAIN_TRACK_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets GAIN_TRACK to value 0"]
impl crate::Resettable for GAIN_TRACK_SPEC {}
