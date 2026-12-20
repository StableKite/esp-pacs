#[doc = "Register `BT_RX_CONFIG` reader"]
pub type R = crate::R<BT_RX_CONFIG_SPEC>;
#[doc = "Register `BT_RX_CONFIG` writer"]
pub type W = crate::W<BT_RX_CONFIG_SPEC>;
#[doc = "Field `OPTION31` reader - Bluetooth receive configuration bit 31"]
pub type OPTION31_R = crate::BitReader;
#[doc = "Field `OPTION31` writer - Bluetooth receive configuration bit 31"]
pub type OPTION31_W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 31 - Bluetooth receive configuration bit 31"]
    #[inline(always)]
    pub fn option31(&self) -> OPTION31_R {
        OPTION31_R::new(((self.bits >> 31) & 1) != 0)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("BT_RX_CONFIG")
            .field("option31", &self.option31())
            .finish()
    }
}
impl W {
    #[doc = "Bit 31 - Bluetooth receive configuration bit 31"]
    #[inline(always)]
    pub fn option31(&mut self) -> OPTION31_W<'_, BT_RX_CONFIG_SPEC> {
        OPTION31_W::new(self, 31)
    }
}
#[doc = "Shared MAC configuration for Bluetooth reception\n\nYou can [`read`](crate::Reg::read) this register and get [`bt_rx_config::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`bt_rx_config::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct BT_RX_CONFIG_SPEC;
impl crate::RegisterSpec for BT_RX_CONFIG_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`bt_rx_config::R`](R) reader structure"]
impl crate::Readable for BT_RX_CONFIG_SPEC {}
#[doc = "`write(|w| ..)` method takes [`bt_rx_config::W`](W) writer structure"]
impl crate::Writable for BT_RX_CONFIG_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets BT_RX_CONFIG to value 0"]
impl crate::Resettable for BT_RX_CONFIG_SPEC {}
