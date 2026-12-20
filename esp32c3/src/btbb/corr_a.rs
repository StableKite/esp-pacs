#[doc = "Register `CORR_A` reader"]
pub type R = crate::R<CORR_A_SPEC>;
#[doc = "Register `CORR_A` writer"]
pub type W = crate::W<CORR_A_SPEC>;
#[doc = "Field `PARAMS` reader - Correlation parameters"]
pub type PARAMS_R = crate::FieldReader<u32>;
#[doc = "Field `PARAMS` writer - Correlation parameters"]
pub type PARAMS_W<'a, REG> = crate::FieldWriter<'a, REG, 24, u32, crate::Safe>;
impl R {
    #[doc = "Bits 2:25 - Correlation parameters"]
    #[inline(always)]
    pub fn params(&self) -> PARAMS_R {
        PARAMS_R::new((self.bits >> 2) & 0x00ff_ffff)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("CORR_A")
            .field("params", &self.params())
            .finish()
    }
}
impl W {
    #[doc = "Bits 2:25 - Correlation parameters"]
    #[inline(always)]
    pub fn params(&mut self) -> PARAMS_W<'_, CORR_A_SPEC> {
        PARAMS_W::new(self, 2)
    }
}
#[doc = "Bluetooth RX correlation settings A\n\nYou can [`read`](crate::Reg::read) this register and get [`corr_a::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`corr_a::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CORR_A_SPEC;
impl crate::RegisterSpec for CORR_A_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`corr_a::R`](R) reader structure"]
impl crate::Readable for CORR_A_SPEC {}
#[doc = "`write(|w| ..)` method takes [`corr_a::W`](W) writer structure"]
impl crate::Writable for CORR_A_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CORR_A to value 0"]
impl crate::Resettable for CORR_A_SPEC {}
