#[doc = "Register `RX_BEACON` reader"]
pub type R = crate::R<RX_BEACON_SPEC>;
#[doc = "Register `RX_BEACON` writer"]
pub type W = crate::W<RX_BEACON_SPEC>;
#[doc = "Field `FILTER` reader - Beacon filter control at bit 0"]
pub type FILTER_R = crate::FieldReader;
#[doc = "Field `FILTER` writer - Beacon filter control at bit 0"]
pub type FILTER_W<'a, REG> = crate::FieldWriter<'a, REG, 3, u8, crate::Safe>;
impl R {
    #[doc = "Bits 0:2 - Beacon filter control at bit 0"]
    #[inline(always)]
    pub fn filter(&self) -> FILTER_R {
        FILTER_R::new((self.bits & 7) as u8)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("RX_BEACON")
            .field("filter", &self.filter())
            .finish()
    }
}
impl W {
    #[doc = "Bits 0:2 - Beacon filter control at bit 0"]
    #[inline(always)]
    pub fn filter(&mut self) -> FILTER_W<'_, RX_BEACON_SPEC> {
        FILTER_W::new(self, 0)
    }
}
#[doc = "Beacon filter control\n\nYou can [`read`](crate::Reg::read) this register and get [`rx_beacon::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rx_beacon::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RX_BEACON_SPEC;
impl crate::RegisterSpec for RX_BEACON_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rx_beacon::R`](R) reader structure"]
impl crate::Readable for RX_BEACON_SPEC {}
#[doc = "`write(|w| ..)` method takes [`rx_beacon::W`](W) writer structure"]
impl crate::Writable for RX_BEACON_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets RX_BEACON to value 0"]
impl crate::Resettable for RX_BEACON_SPEC {}
