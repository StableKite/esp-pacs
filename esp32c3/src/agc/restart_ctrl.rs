#[doc = "Register `RESTART_CTRL` reader"]
pub type R = crate::R<RESTART_CTRL_SPEC>;
#[doc = "Register `RESTART_CTRL` writer"]
pub type W = crate::W<RESTART_CTRL_SPEC>;
#[doc = "Field `CONFIG_21` reader - restart ctrl control at bit 21"]
pub type CONFIG_21_R = crate::BitReader;
#[doc = "Field `CONFIG_21` writer - restart ctrl control at bit 21"]
pub type CONFIG_21_W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 21 - restart ctrl control at bit 21"]
    #[inline(always)]
    pub fn config_21(&self) -> CONFIG_21_R {
        CONFIG_21_R::new(((self.bits >> 21) & 1) != 0)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("RESTART_CTRL")
            .field("config_21", &self.config_21())
            .finish()
    }
}
impl W {
    #[doc = "Bit 21 - restart ctrl control at bit 21"]
    #[inline(always)]
    pub fn config_21(&mut self) -> CONFIG_21_W<'_, RESTART_CTRL_SPEC> {
        CONFIG_21_W::new(self, 21)
    }
}
#[doc = "Receiver restart ctrl\n\nYou can [`read`](crate::Reg::read) this register and get [`restart_ctrl::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`restart_ctrl::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RESTART_CTRL_SPEC;
impl crate::RegisterSpec for RESTART_CTRL_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`restart_ctrl::R`](R) reader structure"]
impl crate::Readable for RESTART_CTRL_SPEC {}
#[doc = "`write(|w| ..)` method takes [`restart_ctrl::W`](W) writer structure"]
impl crate::Writable for RESTART_CTRL_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets RESTART_CTRL to value 0"]
impl crate::Resettable for RESTART_CTRL_SPEC {}
