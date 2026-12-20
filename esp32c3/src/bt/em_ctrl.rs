#[doc = "Register `EM_CTRL` reader"]
pub type R = crate::R<EM_CTRL_SPEC>;
#[doc = "Register `EM_CTRL` writer"]
pub type W = crate::W<EM_CTRL_SPEC>;
#[doc = "Field `CONFIG` reader - Exchange memory configuration value"]
pub type CONFIG_R = crate::FieldReader<u16>;
#[doc = "Field `CONFIG` writer - Exchange memory configuration value"]
pub type CONFIG_W<'a, REG> = crate::FieldWriter<'a, REG, 9, u16, crate::Safe>;
impl R {
    #[doc = "Bits 0:8 - Exchange memory configuration value"]
    #[inline(always)]
    pub fn config(&self) -> CONFIG_R {
        CONFIG_R::new((self.bits & 0x01ff) as u16)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("EM_CTRL")
            .field("config", &self.config())
            .finish()
    }
}
impl W {
    #[doc = "Bits 0:8 - Exchange memory configuration value"]
    #[inline(always)]
    pub fn config(&mut self) -> CONFIG_W<'_, EM_CTRL_SPEC> {
        CONFIG_W::new(self, 0)
    }
}
#[doc = "Exchange memory configuration\n\nYou can [`read`](crate::Reg::read) this register and get [`em_ctrl::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`em_ctrl::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct EM_CTRL_SPEC;
impl crate::RegisterSpec for EM_CTRL_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`em_ctrl::R`](R) reader structure"]
impl crate::Readable for EM_CTRL_SPEC {}
#[doc = "`write(|w| ..)` method takes [`em_ctrl::W`](W) writer structure"]
impl crate::Writable for EM_CTRL_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets EM_CTRL to value 0"]
impl crate::Resettable for EM_CTRL_SPEC {}
