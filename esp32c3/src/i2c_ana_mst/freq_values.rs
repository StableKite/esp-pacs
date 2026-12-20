#[doc = "Register `FREQ_VALUES` reader"]
pub type R = crate::R<FREQ_VALUES_SPEC>;
#[doc = "Register `FREQ_VALUES` writer"]
pub type W = crate::W<FREQ_VALUES_SPEC>;
#[doc = "Field `DATA` reader - Packed values"]
pub type DATA_R = crate::FieldReader<u32>;
#[doc = "Field `DATA` writer - Packed values"]
pub type DATA_W<'a, REG> = crate::FieldWriter<'a, REG, 32, u32, crate::Safe>;
impl R {
    #[doc = "Bits 0:31 - Packed values"]
    #[inline(always)]
    pub fn data(&self) -> DATA_R {
        DATA_R::new(self.bits)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("FREQ_VALUES")
            .field("data", &self.data())
            .finish()
    }
}
impl W {
    #[doc = "Bits 0:31 - Packed values"]
    #[inline(always)]
    pub fn data(&mut self) -> DATA_W<'_, FREQ_VALUES_SPEC> {
        DATA_W::new(self, 0)
    }
}
#[doc = "RF sequence constant data bytes\n\nYou can [`read`](crate::Reg::read) this register and get [`freq_values::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`freq_values::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct FREQ_VALUES_SPEC;
impl crate::RegisterSpec for FREQ_VALUES_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`freq_values::R`](R) reader structure"]
impl crate::Readable for FREQ_VALUES_SPEC {}
#[doc = "`write(|w| ..)` method takes [`freq_values::W`](W) writer structure"]
impl crate::Writable for FREQ_VALUES_SPEC {
    type Safety = crate::Safe;
}
#[doc = "`reset()` method sets FREQ_VALUES to value 0"]
impl crate::Resettable for FREQ_VALUES_SPEC {}
