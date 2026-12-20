#[doc = "Register `MAC_RX_SETUP` reader"]
pub type R = crate::R<MAC_RX_SETUP_SPEC>;
#[doc = "Register `MAC_RX_SETUP` writer"]
pub type W = crate::W<MAC_RX_SETUP_SPEC>;
#[doc = "Field `OPTION3` reader - MAC receive configuration at bit 3"]
pub type OPTION3_R = crate::BitReader;
#[doc = "Field `OPTION3` writer - MAC receive configuration at bit 3"]
pub type OPTION3_W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 3 - MAC receive configuration at bit 3"]
    #[inline(always)]
    pub fn option3(&self) -> OPTION3_R {
        OPTION3_R::new(((self.bits >> 3) & 1) != 0)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("MAC_RX_SETUP")
            .field("option3", &self.option3())
            .finish()
    }
}
impl W {
    #[doc = "Bit 3 - MAC receive configuration at bit 3"]
    #[inline(always)]
    pub fn option3(&mut self) -> OPTION3_W<'_, MAC_RX_SETUP_SPEC> {
        OPTION3_W::new(self, 3)
    }
}
#[doc = "MAC receive configuration\n\nYou can [`read`](crate::Reg::read) this register and get [`mac_rx_setup::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`mac_rx_setup::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct MAC_RX_SETUP_SPEC;
impl crate::RegisterSpec for MAC_RX_SETUP_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`mac_rx_setup::R`](R) reader structure"]
impl crate::Readable for MAC_RX_SETUP_SPEC {}
#[doc = "`write(|w| ..)` method takes [`mac_rx_setup::W`](W) writer structure"]
impl crate::Writable for MAC_RX_SETUP_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets MAC_RX_SETUP to value 0"]
impl crate::Resettable for MAC_RX_SETUP_SPEC {}
