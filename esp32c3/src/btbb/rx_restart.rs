#[doc = "Register `RX_RESTART` reader"]
pub type R = crate::R<RX_RESTART_SPEC>;
#[doc = "Register `RX_RESTART` writer"]
pub type W = crate::W<RX_RESTART_SPEC>;
#[doc = "Field `CONFIG_0` reader - rx restart control at bit 0"]
pub type CONFIG_0_R = crate::FieldReader;
#[doc = "Field `CONFIG_0` writer - rx restart control at bit 0"]
pub type CONFIG_0_W<'a, REG> = crate::FieldWriter<'a, REG, 6, u8, crate::Safe>;
#[doc = "Field `CONFIG_15` reader - rx restart control at bit 15"]
pub type CONFIG_15_R = crate::FieldReader<u16>;
#[doc = "Field `CONFIG_15` writer - rx restart control at bit 15"]
pub type CONFIG_15_W<'a, REG> = crate::FieldWriter<'a, REG, 12, u16, crate::Safe>;
impl R {
    #[doc = "Bits 0:5 - rx restart control at bit 0"]
    #[inline(always)]
    pub fn config_0(&self) -> CONFIG_0_R {
        CONFIG_0_R::new((self.bits & 0x3f) as u8)
    }
    #[doc = "Bits 15:26 - rx restart control at bit 15"]
    #[inline(always)]
    pub fn config_15(&self) -> CONFIG_15_R {
        CONFIG_15_R::new(((self.bits >> 15) & 0x0fff) as u16)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("RX_RESTART")
            .field("config_0", &self.config_0())
            .field("config_15", &self.config_15())
            .finish()
    }
}
impl W {
    #[doc = "Bits 0:5 - rx restart control at bit 0"]
    #[inline(always)]
    pub fn config_0(&mut self) -> CONFIG_0_W<'_, RX_RESTART_SPEC> {
        CONFIG_0_W::new(self, 0)
    }
    #[doc = "Bits 15:26 - rx restart control at bit 15"]
    #[inline(always)]
    pub fn config_15(&mut self) -> CONFIG_15_W<'_, RX_RESTART_SPEC> {
        CONFIG_15_W::new(self, 15)
    }
}
#[doc = "Receiver rx restart\n\nYou can [`read`](crate::Reg::read) this register and get [`rx_restart::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rx_restart::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RX_RESTART_SPEC;
impl crate::RegisterSpec for RX_RESTART_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rx_restart::R`](R) reader structure"]
impl crate::Readable for RX_RESTART_SPEC {}
#[doc = "`write(|w| ..)` method takes [`rx_restart::W`](W) writer structure"]
impl crate::Writable for RX_RESTART_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets RX_RESTART to value 0"]
impl crate::Resettable for RX_RESTART_SPEC {}
