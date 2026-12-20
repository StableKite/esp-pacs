#[doc = "Register `RX_CONFIG` reader"]
pub type R = crate::R<RX_CONFIG_SPEC>;
#[doc = "Register `RX_CONFIG` writer"]
pub type W = crate::W<RX_CONFIG_SPEC>;
#[doc = "Field `SETTING` reader - Receiver setting"]
pub type SETTING_R = crate::FieldReader;
#[doc = "Field `SETTING` writer - Receiver setting"]
pub type SETTING_W<'a, REG> = crate::FieldWriter<'a, REG, 6, u8, crate::Safe>;
impl R {
    #[doc = "Bits 23:28 - Receiver setting"]
    #[inline(always)]
    pub fn setting(&self) -> SETTING_R {
        SETTING_R::new(((self.bits >> 23) & 0x3f) as u8)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("RX_CONFIG")
            .field("setting", &self.setting())
            .finish()
    }
}
impl W {
    #[doc = "Bits 23:28 - Receiver setting"]
    #[inline(always)]
    pub fn setting(&mut self) -> SETTING_W<'_, RX_CONFIG_SPEC> {
        SETTING_W::new(self, 23)
    }
}
#[doc = "Receiver configuration\n\nYou can [`read`](crate::Reg::read) this register and get [`rx_config::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rx_config::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RX_CONFIG_SPEC;
impl crate::RegisterSpec for RX_CONFIG_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rx_config::R`](R) reader structure"]
impl crate::Readable for RX_CONFIG_SPEC {}
#[doc = "`write(|w| ..)` method takes [`rx_config::W`](W) writer structure"]
impl crate::Writable for RX_CONFIG_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets RX_CONFIG to value 0"]
impl crate::Resettable for RX_CONFIG_SPEC {}
