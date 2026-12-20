#[doc = "Register `BT_RX` reader"]
pub type R = crate::R<BT_RX_SPEC>;
#[doc = "Register `BT_RX` writer"]
pub type W = crate::W<BT_RX_SPEC>;
#[doc = "Field `CONFIG` reader - Bluetooth receive configuration"]
pub type CONFIG_R = crate::FieldReader;
#[doc = "Field `CONFIG` writer - Bluetooth receive configuration"]
pub type CONFIG_W<'a, REG> = crate::FieldWriter<'a, REG, 8, u8, crate::Safe>;
impl R {
    #[doc = "Bits 8:15 - Bluetooth receive configuration"]
    #[inline(always)]
    pub fn config(&self) -> CONFIG_R {
        CONFIG_R::new(((self.bits >> 8) & 0xff) as u8)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("BT_RX")
            .field("config", &self.config())
            .finish()
    }
}
impl W {
    #[doc = "Bits 8:15 - Bluetooth receive configuration"]
    #[inline(always)]
    pub fn config(&mut self) -> CONFIG_W<'_, BT_RX_SPEC> {
        CONFIG_W::new(self, 8)
    }
}
#[doc = "Bluetooth receiver front end\n\nYou can [`read`](crate::Reg::read) this register and get [`bt_rx::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`bt_rx::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct BT_RX_SPEC;
impl crate::RegisterSpec for BT_RX_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`bt_rx::R`](R) reader structure"]
impl crate::Readable for BT_RX_SPEC {}
#[doc = "`write(|w| ..)` method takes [`bt_rx::W`](W) writer structure"]
impl crate::Writable for BT_RX_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets BT_RX to value 0"]
impl crate::Resettable for BT_RX_SPEC {}
