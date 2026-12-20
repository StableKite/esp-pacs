#[doc = "Register `DETECT` reader"]
pub type R = crate::R<DETECT_SPEC>;
#[doc = "Register `DETECT` writer"]
pub type W = crate::W<DETECT_SPEC>;
#[doc = "Field `CONFIG_16` reader - detect control at bit 16"]
pub type CONFIG_16_R = crate::FieldReader<u16>;
#[doc = "Field `CONFIG_16` writer - detect control at bit 16"]
pub type CONFIG_16_W<'a, REG> = crate::FieldWriter<'a, REG, 12, u16, crate::Safe>;
impl R {
    #[doc = "Bits 16:27 - detect control at bit 16"]
    #[inline(always)]
    pub fn config_16(&self) -> CONFIG_16_R {
        CONFIG_16_R::new(((self.bits >> 16) & 0x0fff) as u16)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("DETECT")
            .field("config_16", &self.config_16())
            .finish()
    }
}
impl W {
    #[doc = "Bits 16:27 - detect control at bit 16"]
    #[inline(always)]
    pub fn config_16(&mut self) -> CONFIG_16_W<'_, DETECT_SPEC> {
        CONFIG_16_W::new(self, 16)
    }
}
#[doc = "Receiver detect\n\nYou can [`read`](crate::Reg::read) this register and get [`detect::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`detect::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DETECT_SPEC;
impl crate::RegisterSpec for DETECT_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`detect::R`](R) reader structure"]
impl crate::Readable for DETECT_SPEC {}
#[doc = "`write(|w| ..)` method takes [`detect::W`](W) writer structure"]
impl crate::Writable for DETECT_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets DETECT to value 0"]
impl crate::Resettable for DETECT_SPEC {}
