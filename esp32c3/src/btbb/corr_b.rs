#[doc = "Register `CORR_B` reader"]
pub type R = crate::R<CORR_B_SPEC>;
#[doc = "Register `CORR_B` writer"]
pub type W = crate::W<CORR_B_SPEC>;
#[doc = "Field `PARAMS` reader - Correlation parameters"]
pub type PARAMS_R = crate::FieldReader<u32>;
#[doc = "Field `PARAMS` writer - Correlation parameters"]
pub type PARAMS_W<'a, REG> = crate::FieldWriter<'a, REG, 27, u32, crate::Safe>;
impl R {
    #[doc = "Bits 5:31 - Correlation parameters"]
    #[inline(always)]
    pub fn params(&self) -> PARAMS_R {
        PARAMS_R::new((self.bits >> 5) & 0x07ff_ffff)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("CORR_B")
            .field("params", &self.params())
            .finish()
    }
}
impl W {
    #[doc = "Bits 5:31 - Correlation parameters"]
    #[inline(always)]
    pub fn params(&mut self) -> PARAMS_W<'_, CORR_B_SPEC> {
        PARAMS_W::new(self, 5)
    }
}
#[doc = "Bluetooth RX correlation settings B\n\nYou can [`read`](crate::Reg::read) this register and get [`corr_b::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`corr_b::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CORR_B_SPEC;
impl crate::RegisterSpec for CORR_B_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`corr_b::R`](R) reader structure"]
impl crate::Readable for CORR_B_SPEC {}
#[doc = "`write(|w| ..)` method takes [`corr_b::W`](W) writer structure"]
impl crate::Writable for CORR_B_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CORR_B to value 0"]
impl crate::Resettable for CORR_B_SPEC {}
