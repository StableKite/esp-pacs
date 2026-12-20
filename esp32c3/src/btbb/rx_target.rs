#[doc = "Register `RX_TARGET` reader"]
pub type R = crate::R<RX_TARGET_SPEC>;
#[doc = "Register `RX_TARGET` writer"]
pub type W = crate::W<RX_TARGET_SPEC>;
#[doc = "Field `CONFIG_4` reader - rx target control at bit 4"]
pub type CONFIG_4_R = crate::FieldReader<u16>;
#[doc = "Field `CONFIG_4` writer - rx target control at bit 4"]
pub type CONFIG_4_W<'a, REG> = crate::FieldWriter<'a, REG, 16, u16, crate::Safe>;
#[doc = "Field `CONFIG_20` reader - rx target control at bit 20"]
pub type CONFIG_20_R = crate::FieldReader<u16>;
#[doc = "Field `CONFIG_20` writer - rx target control at bit 20"]
pub type CONFIG_20_W<'a, REG> = crate::FieldWriter<'a, REG, 12, u16, crate::Safe>;
impl R {
    #[doc = "Bits 4:19 - rx target control at bit 4"]
    #[inline(always)]
    pub fn config_4(&self) -> CONFIG_4_R {
        CONFIG_4_R::new(((self.bits >> 4) & 0xffff) as u16)
    }
    #[doc = "Bits 20:31 - rx target control at bit 20"]
    #[inline(always)]
    pub fn config_20(&self) -> CONFIG_20_R {
        CONFIG_20_R::new(((self.bits >> 20) & 0x0fff) as u16)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("RX_TARGET")
            .field("config_4", &self.config_4())
            .field("config_20", &self.config_20())
            .finish()
    }
}
impl W {
    #[doc = "Bits 4:19 - rx target control at bit 4"]
    #[inline(always)]
    pub fn config_4(&mut self) -> CONFIG_4_W<'_, RX_TARGET_SPEC> {
        CONFIG_4_W::new(self, 4)
    }
    #[doc = "Bits 20:31 - rx target control at bit 20"]
    #[inline(always)]
    pub fn config_20(&mut self) -> CONFIG_20_W<'_, RX_TARGET_SPEC> {
        CONFIG_20_W::new(self, 20)
    }
}
#[doc = "Receiver rx target\n\nYou can [`read`](crate::Reg::read) this register and get [`rx_target::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rx_target::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RX_TARGET_SPEC;
impl crate::RegisterSpec for RX_TARGET_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rx_target::R`](R) reader structure"]
impl crate::Readable for RX_TARGET_SPEC {}
#[doc = "`write(|w| ..)` method takes [`rx_target::W`](W) writer structure"]
impl crate::Writable for RX_TARGET_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets RX_TARGET to value 0"]
impl crate::Resettable for RX_TARGET_SPEC {}
