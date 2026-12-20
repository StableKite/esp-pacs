#[doc = "Register `PATH_RESET` reader"]
pub type R = crate::R<PATH_RESET_SPEC>;
#[doc = "Register `PATH_RESET` writer"]
pub type W = crate::W<PATH_RESET_SPEC>;
#[doc = "Field `TX_RX` reader - TX and RX path reset controls"]
pub type TX_RX_R = crate::FieldReader;
#[doc = "Field `TX_RX` writer - TX and RX path reset controls"]
pub type TX_RX_W<'a, REG> = crate::FieldWriter<'a, REG, 2, u8, crate::Safe>;
impl R {
    #[doc = "Bits 25:26 - TX and RX path reset controls"]
    #[inline(always)]
    pub fn tx_rx(&self) -> TX_RX_R {
        TX_RX_R::new(((self.bits >> 25) & 3) as u8)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("PATH_RESET")
            .field("tx_rx", &self.tx_rx())
            .finish()
    }
}
impl W {
    #[doc = "Bits 25:26 - TX and RX path reset controls"]
    #[inline(always)]
    pub fn tx_rx(&mut self) -> TX_RX_W<'_, PATH_RESET_SPEC> {
        TX_RX_W::new(self, 25)
    }
}
#[doc = "Front end digital path reset\n\nYou can [`read`](crate::Reg::read) this register and get [`path_reset::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`path_reset::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct PATH_RESET_SPEC;
impl crate::RegisterSpec for PATH_RESET_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`path_reset::R`](R) reader structure"]
impl crate::Readable for PATH_RESET_SPEC {}
#[doc = "`write(|w| ..)` method takes [`path_reset::W`](W) writer structure"]
impl crate::Writable for PATH_RESET_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets PATH_RESET to value 0"]
impl crate::Resettable for PATH_RESET_SPEC {}
