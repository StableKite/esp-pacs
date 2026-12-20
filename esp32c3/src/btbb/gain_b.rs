#[doc = "Register `GAIN_B` reader"]
pub type R = crate::R<GAIN_B_SPEC>;
#[doc = "Register `GAIN_B` writer"]
pub type W = crate::W<GAIN_B_SPEC>;
#[doc = "Field `CONFIG_0` reader - gain b control at bit 0"]
pub type CONFIG_0_R = crate::FieldReader<u16>;
#[doc = "Field `CONFIG_0` writer - gain b control at bit 0"]
pub type CONFIG_0_W<'a, REG> = crate::FieldWriter<'a, REG, 16, u16, crate::Safe>;
#[doc = "Field `CONFIG_16` reader - gain b control at bit 16"]
pub type CONFIG_16_R = crate::FieldReader<u16>;
#[doc = "Field `CONFIG_16` writer - gain b control at bit 16"]
pub type CONFIG_16_W<'a, REG> = crate::FieldWriter<'a, REG, 16, u16, crate::Safe>;
impl R {
    #[doc = "Bits 0:15 - gain b control at bit 0"]
    #[inline(always)]
    pub fn config_0(&self) -> CONFIG_0_R {
        CONFIG_0_R::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:31 - gain b control at bit 16"]
    #[inline(always)]
    pub fn config_16(&self) -> CONFIG_16_R {
        CONFIG_16_R::new(((self.bits >> 16) & 0xffff) as u16)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("GAIN_B")
            .field("config_0", &self.config_0())
            .field("config_16", &self.config_16())
            .finish()
    }
}
impl W {
    #[doc = "Bits 0:15 - gain b control at bit 0"]
    #[inline(always)]
    pub fn config_0(&mut self) -> CONFIG_0_W<'_, GAIN_B_SPEC> {
        CONFIG_0_W::new(self, 0)
    }
    #[doc = "Bits 16:31 - gain b control at bit 16"]
    #[inline(always)]
    pub fn config_16(&mut self) -> CONFIG_16_W<'_, GAIN_B_SPEC> {
        CONFIG_16_W::new(self, 16)
    }
}
#[doc = "Receiver gain b\n\nYou can [`read`](crate::Reg::read) this register and get [`gain_b::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gain_b::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct GAIN_B_SPEC;
impl crate::RegisterSpec for GAIN_B_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`gain_b::R`](R) reader structure"]
impl crate::Readable for GAIN_B_SPEC {}
#[doc = "`write(|w| ..)` method takes [`gain_b::W`](W) writer structure"]
impl crate::Writable for GAIN_B_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets GAIN_B to value 0"]
impl crate::Resettable for GAIN_B_SPEC {}
