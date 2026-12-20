#[doc = "Register `PEAK` reader"]
pub type R = crate::R<PEAK_SPEC>;
#[doc = "Register `PEAK` writer"]
pub type W = crate::W<PEAK_SPEC>;
#[doc = "Field `CONFIG_0` reader - peak control at bit 0"]
pub type CONFIG_0_R = crate::FieldReader<u16>;
#[doc = "Field `CONFIG_0` writer - peak control at bit 0"]
pub type CONFIG_0_W<'a, REG> = crate::FieldWriter<'a, REG, 16, u16, crate::Safe>;
#[doc = "Field `CONFIG_16` reader - peak control at bit 16"]
pub type CONFIG_16_R = crate::FieldReader;
#[doc = "Field `CONFIG_16` writer - peak control at bit 16"]
pub type CONFIG_16_W<'a, REG> = crate::FieldWriter<'a, REG, 2, u8, crate::Safe>;
impl R {
    #[doc = "Bits 0:15 - peak control at bit 0"]
    #[inline(always)]
    pub fn config_0(&self) -> CONFIG_0_R {
        CONFIG_0_R::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:17 - peak control at bit 16"]
    #[inline(always)]
    pub fn config_16(&self) -> CONFIG_16_R {
        CONFIG_16_R::new(((self.bits >> 16) & 3) as u8)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("PEAK")
            .field("config_0", &self.config_0())
            .field("config_16", &self.config_16())
            .finish()
    }
}
impl W {
    #[doc = "Bits 0:15 - peak control at bit 0"]
    #[inline(always)]
    pub fn config_0(&mut self) -> CONFIG_0_W<'_, PEAK_SPEC> {
        CONFIG_0_W::new(self, 0)
    }
    #[doc = "Bits 16:17 - peak control at bit 16"]
    #[inline(always)]
    pub fn config_16(&mut self) -> CONFIG_16_W<'_, PEAK_SPEC> {
        CONFIG_16_W::new(self, 16)
    }
}
#[doc = "Receiver peak\n\nYou can [`read`](crate::Reg::read) this register and get [`peak::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`peak::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct PEAK_SPEC;
impl crate::RegisterSpec for PEAK_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`peak::R`](R) reader structure"]
impl crate::Readable for PEAK_SPEC {}
#[doc = "`write(|w| ..)` method takes [`peak::W`](W) writer structure"]
impl crate::Writable for PEAK_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets PEAK to value 0"]
impl crate::Resettable for PEAK_SPEC {}
