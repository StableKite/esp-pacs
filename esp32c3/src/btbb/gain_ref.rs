#[doc = "Register `GAIN_REF` reader"]
pub type R = crate::R<GAIN_REF_SPEC>;
#[doc = "Register `GAIN_REF` writer"]
pub type W = crate::W<GAIN_REF_SPEC>;
#[doc = "Field `CONFIG_0` reader - gain ref control at bit 0"]
pub type CONFIG_0_R = crate::FieldReader<u16>;
#[doc = "Field `CONFIG_0` writer - gain ref control at bit 0"]
pub type CONFIG_0_W<'a, REG> = crate::FieldWriter<'a, REG, 14, u16, crate::Safe>;
#[doc = "Field `CONFIG_19` reader - gain ref control at bit 19"]
pub type CONFIG_19_R = crate::FieldReader;
#[doc = "Field `CONFIG_19` writer - gain ref control at bit 19"]
pub type CONFIG_19_W<'a, REG> = crate::FieldWriter<'a, REG, 5, u8, crate::Safe>;
impl R {
    #[doc = "Bits 0:13 - gain ref control at bit 0"]
    #[inline(always)]
    pub fn config_0(&self) -> CONFIG_0_R {
        CONFIG_0_R::new((self.bits & 0x3fff) as u16)
    }
    #[doc = "Bits 19:23 - gain ref control at bit 19"]
    #[inline(always)]
    pub fn config_19(&self) -> CONFIG_19_R {
        CONFIG_19_R::new(((self.bits >> 19) & 0x1f) as u8)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("GAIN_REF")
            .field("config_0", &self.config_0())
            .field("config_19", &self.config_19())
            .finish()
    }
}
impl W {
    #[doc = "Bits 0:13 - gain ref control at bit 0"]
    #[inline(always)]
    pub fn config_0(&mut self) -> CONFIG_0_W<'_, GAIN_REF_SPEC> {
        CONFIG_0_W::new(self, 0)
    }
    #[doc = "Bits 19:23 - gain ref control at bit 19"]
    #[inline(always)]
    pub fn config_19(&mut self) -> CONFIG_19_W<'_, GAIN_REF_SPEC> {
        CONFIG_19_W::new(self, 19)
    }
}
#[doc = "Receiver gain ref\n\nYou can [`read`](crate::Reg::read) this register and get [`gain_ref::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gain_ref::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct GAIN_REF_SPEC;
impl crate::RegisterSpec for GAIN_REF_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`gain_ref::R`](R) reader structure"]
impl crate::Readable for GAIN_REF_SPEC {}
#[doc = "`write(|w| ..)` method takes [`gain_ref::W`](W) writer structure"]
impl crate::Writable for GAIN_REF_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets GAIN_REF to value 0"]
impl crate::Resettable for GAIN_REF_SPEC {}
