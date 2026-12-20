#[doc = "Register `MAC_RX_MODE` reader"]
pub type R = crate::R<MAC_RX_MODE_SPEC>;
#[doc = "Register `MAC_RX_MODE` writer"]
pub type W = crate::W<MAC_RX_MODE_SPEC>;
#[doc = "Field `MODE` reader - MAC receive mode at bit 0"]
pub type MODE_R = crate::FieldReader;
#[doc = "Field `MODE` writer - MAC receive mode at bit 0"]
pub type MODE_W<'a, REG> = crate::FieldWriter<'a, REG, 2, u8, crate::Safe>;
impl R {
    #[doc = "Bits 0:1 - MAC receive mode at bit 0"]
    #[inline(always)]
    pub fn mode(&self) -> MODE_R {
        MODE_R::new((self.bits & 3) as u8)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("MAC_RX_MODE")
            .field("mode", &self.mode())
            .finish()
    }
}
impl W {
    #[doc = "Bits 0:1 - MAC receive mode at bit 0"]
    #[inline(always)]
    pub fn mode(&mut self) -> MODE_W<'_, MAC_RX_MODE_SPEC> {
        MODE_W::new(self, 0)
    }
}
#[doc = "MAC receive mode\n\nYou can [`read`](crate::Reg::read) this register and get [`mac_rx_mode::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`mac_rx_mode::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct MAC_RX_MODE_SPEC;
impl crate::RegisterSpec for MAC_RX_MODE_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`mac_rx_mode::R`](R) reader structure"]
impl crate::Readable for MAC_RX_MODE_SPEC {}
#[doc = "`write(|w| ..)` method takes [`mac_rx_mode::W`](W) writer structure"]
impl crate::Writable for MAC_RX_MODE_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets MAC_RX_MODE to value 0"]
impl crate::Resettable for MAC_RX_MODE_SPEC {}
