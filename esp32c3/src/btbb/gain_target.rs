#[doc = "Register `GAIN_TARGET` reader"]
pub type R = crate::R<GAIN_TARGET_SPEC>;
#[doc = "Register `GAIN_TARGET` writer"]
pub type W = crate::W<GAIN_TARGET_SPEC>;
#[doc = "Field `CONFIG_10` reader - gain target control at bit 10"]
pub type CONFIG_10_R = crate::FieldReader<u16>;
#[doc = "Field `CONFIG_10` writer - gain target control at bit 10"]
pub type CONFIG_10_W<'a, REG> = crate::FieldWriter<'a, REG, 12, u16, crate::Safe>;
impl R {
    #[doc = "Bits 10:21 - gain target control at bit 10"]
    #[inline(always)]
    pub fn config_10(&self) -> CONFIG_10_R {
        CONFIG_10_R::new(((self.bits >> 10) & 0x0fff) as u16)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("GAIN_TARGET")
            .field("config_10", &self.config_10())
            .finish()
    }
}
impl W {
    #[doc = "Bits 10:21 - gain target control at bit 10"]
    #[inline(always)]
    pub fn config_10(&mut self) -> CONFIG_10_W<'_, GAIN_TARGET_SPEC> {
        CONFIG_10_W::new(self, 10)
    }
}
#[doc = "Receiver gain target\n\nYou can [`read`](crate::Reg::read) this register and get [`gain_target::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gain_target::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct GAIN_TARGET_SPEC;
impl crate::RegisterSpec for GAIN_TARGET_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`gain_target::R`](R) reader structure"]
impl crate::Readable for GAIN_TARGET_SPEC {}
#[doc = "`write(|w| ..)` method takes [`gain_target::W`](W) writer structure"]
impl crate::Writable for GAIN_TARGET_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets GAIN_TARGET to value 0"]
impl crate::Resettable for GAIN_TARGET_SPEC {}
