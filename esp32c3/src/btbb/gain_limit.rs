#[doc = "Register `GAIN_LIMIT` reader"]
pub type R = crate::R<GAIN_LIMIT_SPEC>;
#[doc = "Register `GAIN_LIMIT` writer"]
pub type W = crate::W<GAIN_LIMIT_SPEC>;
#[doc = "Field `CONFIG_12` reader - Gain limit control at bit 12"]
pub type CONFIG_12_R = crate::FieldReader;
#[doc = "Field `CONFIG_12` writer - Gain limit control at bit 12"]
pub type CONFIG_12_W<'a, REG> = crate::FieldWriter<'a, REG, 4, u8, crate::Safe>;
#[doc = "Field `CONFIG_16` reader - gain limit control at bit 16"]
pub type CONFIG_16_R = crate::FieldReader;
#[doc = "Field `CONFIG_16` writer - gain limit control at bit 16"]
pub type CONFIG_16_W<'a, REG> = crate::FieldWriter<'a, REG, 8, u8, crate::Safe>;
impl R {
    #[doc = "Bits 12:15 - Gain limit control at bit 12"]
    #[inline(always)]
    pub fn config_12(&self) -> CONFIG_12_R {
        CONFIG_12_R::new(((self.bits >> 12) & 0x0f) as u8)
    }
    #[doc = "Bits 16:23 - gain limit control at bit 16"]
    #[inline(always)]
    pub fn config_16(&self) -> CONFIG_16_R {
        CONFIG_16_R::new(((self.bits >> 16) & 0xff) as u8)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("GAIN_LIMIT")
            .field("config_12", &self.config_12())
            .field("config_16", &self.config_16())
            .finish()
    }
}
impl W {
    #[doc = "Bits 12:15 - Gain limit control at bit 12"]
    #[inline(always)]
    pub fn config_12(&mut self) -> CONFIG_12_W<'_, GAIN_LIMIT_SPEC> {
        CONFIG_12_W::new(self, 12)
    }
    #[doc = "Bits 16:23 - gain limit control at bit 16"]
    #[inline(always)]
    pub fn config_16(&mut self) -> CONFIG_16_W<'_, GAIN_LIMIT_SPEC> {
        CONFIG_16_W::new(self, 16)
    }
}
#[doc = "Receiver gain limit\n\nYou can [`read`](crate::Reg::read) this register and get [`gain_limit::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gain_limit::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct GAIN_LIMIT_SPEC;
impl crate::RegisterSpec for GAIN_LIMIT_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`gain_limit::R`](R) reader structure"]
impl crate::Readable for GAIN_LIMIT_SPEC {}
#[doc = "`write(|w| ..)` method takes [`gain_limit::W`](W) writer structure"]
impl crate::Writable for GAIN_LIMIT_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets GAIN_LIMIT to value 0"]
impl crate::Resettable for GAIN_LIMIT_SPEC {}
