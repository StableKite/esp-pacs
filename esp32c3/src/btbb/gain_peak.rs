#[doc = "Register `GAIN_PEAK` reader"]
pub type R = crate::R<GAIN_PEAK_SPEC>;
#[doc = "Register `GAIN_PEAK` writer"]
pub type W = crate::W<GAIN_PEAK_SPEC>;
#[doc = "Field `CONFIG_14` reader - gain peak control at bit 14"]
pub type CONFIG_14_R = crate::FieldReader<u16>;
#[doc = "Field `CONFIG_14` writer - gain peak control at bit 14"]
pub type CONFIG_14_W<'a, REG> = crate::FieldWriter<'a, REG, 16, u16, crate::Safe>;
#[doc = "Field `CONFIG_30` reader - gain peak control at bit 30"]
pub type CONFIG_30_R = crate::FieldReader;
#[doc = "Field `CONFIG_30` writer - gain peak control at bit 30"]
pub type CONFIG_30_W<'a, REG> = crate::FieldWriter<'a, REG, 2, u8, crate::Safe>;
impl R {
    #[doc = "Bits 14:29 - gain peak control at bit 14"]
    #[inline(always)]
    pub fn config_14(&self) -> CONFIG_14_R {
        CONFIG_14_R::new(((self.bits >> 14) & 0xffff) as u16)
    }
    #[doc = "Bits 30:31 - gain peak control at bit 30"]
    #[inline(always)]
    pub fn config_30(&self) -> CONFIG_30_R {
        CONFIG_30_R::new(((self.bits >> 30) & 3) as u8)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("GAIN_PEAK")
            .field("config_14", &self.config_14())
            .field("config_30", &self.config_30())
            .finish()
    }
}
impl W {
    #[doc = "Bits 14:29 - gain peak control at bit 14"]
    #[inline(always)]
    pub fn config_14(&mut self) -> CONFIG_14_W<'_, GAIN_PEAK_SPEC> {
        CONFIG_14_W::new(self, 14)
    }
    #[doc = "Bits 30:31 - gain peak control at bit 30"]
    #[inline(always)]
    pub fn config_30(&mut self) -> CONFIG_30_W<'_, GAIN_PEAK_SPEC> {
        CONFIG_30_W::new(self, 30)
    }
}
#[doc = "Receiver gain peak\n\nYou can [`read`](crate::Reg::read) this register and get [`gain_peak::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gain_peak::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct GAIN_PEAK_SPEC;
impl crate::RegisterSpec for GAIN_PEAK_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`gain_peak::R`](R) reader structure"]
impl crate::Readable for GAIN_PEAK_SPEC {}
#[doc = "`write(|w| ..)` method takes [`gain_peak::W`](W) writer structure"]
impl crate::Writable for GAIN_PEAK_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets GAIN_PEAK to value 0"]
impl crate::Resettable for GAIN_PEAK_SPEC {}
