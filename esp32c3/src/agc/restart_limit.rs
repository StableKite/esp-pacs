#[doc = "Register `RESTART_LIMIT` reader"]
pub type R = crate::R<RESTART_LIMIT_SPEC>;
#[doc = "Register `RESTART_LIMIT` writer"]
pub type W = crate::W<RESTART_LIMIT_SPEC>;
#[doc = "Field `CONFIG_20` reader - restart limit control at bit 20"]
pub type CONFIG_20_R = crate::FieldReader<u16>;
#[doc = "Field `CONFIG_20` writer - restart limit control at bit 20"]
pub type CONFIG_20_W<'a, REG> = crate::FieldWriter<'a, REG, 12, u16, crate::Safe>;
impl R {
    #[doc = "Bits 20:31 - restart limit control at bit 20"]
    #[inline(always)]
    pub fn config_20(&self) -> CONFIG_20_R {
        CONFIG_20_R::new(((self.bits >> 20) & 0x0fff) as u16)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("RESTART_LIMIT")
            .field("config_20", &self.config_20())
            .finish()
    }
}
impl W {
    #[doc = "Bits 20:31 - restart limit control at bit 20"]
    #[inline(always)]
    pub fn config_20(&mut self) -> CONFIG_20_W<'_, RESTART_LIMIT_SPEC> {
        CONFIG_20_W::new(self, 20)
    }
}
#[doc = "Receiver restart limit\n\nYou can [`read`](crate::Reg::read) this register and get [`restart_limit::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`restart_limit::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RESTART_LIMIT_SPEC;
impl crate::RegisterSpec for RESTART_LIMIT_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`restart_limit::R`](R) reader structure"]
impl crate::Readable for RESTART_LIMIT_SPEC {}
#[doc = "`write(|w| ..)` method takes [`restart_limit::W`](W) writer structure"]
impl crate::Writable for RESTART_LIMIT_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets RESTART_LIMIT to value 0"]
impl crate::Resettable for RESTART_LIMIT_SPEC {}
