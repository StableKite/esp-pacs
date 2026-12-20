#[doc = "Register `GAIN_WINDOW` reader"]
pub type R = crate::R<GAIN_WINDOW_SPEC>;
#[doc = "Register `GAIN_WINDOW` writer"]
pub type W = crate::W<GAIN_WINDOW_SPEC>;
#[doc = "Field `CONFIG_0` reader - gain window control at bit 0"]
pub type CONFIG_0_R = crate::FieldReader<u16>;
#[doc = "Field `CONFIG_0` writer - gain window control at bit 0"]
pub type CONFIG_0_W<'a, REG> = crate::FieldWriter<'a, REG, 16, u16, crate::Safe>;
#[doc = "Field `CONFIG_16` reader - gain window control at bit 16"]
pub type CONFIG_16_R = crate::FieldReader;
#[doc = "Field `CONFIG_16` writer - gain window control at bit 16"]
pub type CONFIG_16_W<'a, REG> = crate::FieldWriter<'a, REG, 8, u8, crate::Safe>;
impl R {
    #[doc = "Bits 0:15 - gain window control at bit 0"]
    #[inline(always)]
    pub fn config_0(&self) -> CONFIG_0_R {
        CONFIG_0_R::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:23 - gain window control at bit 16"]
    #[inline(always)]
    pub fn config_16(&self) -> CONFIG_16_R {
        CONFIG_16_R::new(((self.bits >> 16) & 0xff) as u8)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("GAIN_WINDOW")
            .field("config_0", &self.config_0())
            .field("config_16", &self.config_16())
            .finish()
    }
}
impl W {
    #[doc = "Bits 0:15 - gain window control at bit 0"]
    #[inline(always)]
    pub fn config_0(&mut self) -> CONFIG_0_W<'_, GAIN_WINDOW_SPEC> {
        CONFIG_0_W::new(self, 0)
    }
    #[doc = "Bits 16:23 - gain window control at bit 16"]
    #[inline(always)]
    pub fn config_16(&mut self) -> CONFIG_16_W<'_, GAIN_WINDOW_SPEC> {
        CONFIG_16_W::new(self, 16)
    }
}
#[doc = "Receiver gain window\n\nYou can [`read`](crate::Reg::read) this register and get [`gain_window::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gain_window::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct GAIN_WINDOW_SPEC;
impl crate::RegisterSpec for GAIN_WINDOW_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`gain_window::R`](R) reader structure"]
impl crate::Readable for GAIN_WINDOW_SPEC {}
#[doc = "`write(|w| ..)` method takes [`gain_window::W`](W) writer structure"]
impl crate::Writable for GAIN_WINDOW_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets GAIN_WINDOW to value 0"]
impl crate::Resettable for GAIN_WINDOW_SPEC {}
