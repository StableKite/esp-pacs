#[doc = "Register `RESTART` reader"]
pub type R = crate::R<RESTART_SPEC>;
#[doc = "Register `RESTART` writer"]
pub type W = crate::W<RESTART_SPEC>;
#[doc = "Field `CONFIG_9` reader - restart control at bit 9"]
pub type CONFIG_9_R = crate::FieldReader<u16>;
#[doc = "Field `CONFIG_9` writer - restart control at bit 9"]
pub type CONFIG_9_W<'a, REG> = crate::FieldWriter<'a, REG, 12, u16, crate::Safe>;
#[doc = "Field `CONFIG_30` reader - restart control at bit 30"]
pub type CONFIG_30_R = crate::BitReader;
#[doc = "Field `CONFIG_30` writer - restart control at bit 30"]
pub type CONFIG_30_W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 9:20 - restart control at bit 9"]
    #[inline(always)]
    pub fn config_9(&self) -> CONFIG_9_R {
        CONFIG_9_R::new(((self.bits >> 9) & 0x0fff) as u16)
    }
    #[doc = "Bit 30 - restart control at bit 30"]
    #[inline(always)]
    pub fn config_30(&self) -> CONFIG_30_R {
        CONFIG_30_R::new(((self.bits >> 30) & 1) != 0)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("RESTART")
            .field("config_9", &self.config_9())
            .field("config_30", &self.config_30())
            .finish()
    }
}
impl W {
    #[doc = "Bits 9:20 - restart control at bit 9"]
    #[inline(always)]
    pub fn config_9(&mut self) -> CONFIG_9_W<'_, RESTART_SPEC> {
        CONFIG_9_W::new(self, 9)
    }
    #[doc = "Bit 30 - restart control at bit 30"]
    #[inline(always)]
    pub fn config_30(&mut self) -> CONFIG_30_W<'_, RESTART_SPEC> {
        CONFIG_30_W::new(self, 30)
    }
}
#[doc = "Receiver restart\n\nYou can [`read`](crate::Reg::read) this register and get [`restart::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`restart::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RESTART_SPEC;
impl crate::RegisterSpec for RESTART_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`restart::R`](R) reader structure"]
impl crate::Readable for RESTART_SPEC {}
#[doc = "`write(|w| ..)` method takes [`restart::W`](W) writer structure"]
impl crate::Writable for RESTART_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets RESTART to value 0"]
impl crate::Resettable for RESTART_SPEC {}
