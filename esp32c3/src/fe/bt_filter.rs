#[doc = "Register `BT_FILTER` reader"]
pub type R = crate::R<BT_FILTER_SPEC>;
#[doc = "Register `BT_FILTER` writer"]
pub type W = crate::W<BT_FILTER_SPEC>;
#[doc = "Field `CONFIG` reader - Bluetooth filter configuration"]
pub type CONFIG_R = crate::FieldReader;
#[doc = "Field `CONFIG` writer - Bluetooth filter configuration"]
pub type CONFIG_W<'a, REG> = crate::FieldWriter<'a, REG, 4, u8, crate::Safe>;
impl R {
    #[doc = "Bits 22:25 - Bluetooth filter configuration"]
    #[inline(always)]
    pub fn config(&self) -> CONFIG_R {
        CONFIG_R::new(((self.bits >> 22) & 0x0f) as u8)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("BT_FILTER")
            .field("config", &self.config())
            .finish()
    }
}
impl W {
    #[doc = "Bits 22:25 - Bluetooth filter configuration"]
    #[inline(always)]
    pub fn config(&mut self) -> CONFIG_W<'_, BT_FILTER_SPEC> {
        CONFIG_W::new(self, 22)
    }
}
#[doc = "Bluetooth front end filter\n\nYou can [`read`](crate::Reg::read) this register and get [`bt_filter::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`bt_filter::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct BT_FILTER_SPEC;
impl crate::RegisterSpec for BT_FILTER_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`bt_filter::R`](R) reader structure"]
impl crate::Readable for BT_FILTER_SPEC {}
#[doc = "`write(|w| ..)` method takes [`bt_filter::W`](W) writer structure"]
impl crate::Writable for BT_FILTER_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets BT_FILTER to value 0"]
impl crate::Resettable for BT_FILTER_SPEC {}
