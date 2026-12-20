#[doc = "Register `FREQ_SEL_A` reader"]
pub type R = crate::R<FREQ_SEL_A_SPEC>;
#[doc = "Register `FREQ_SEL_A` writer"]
pub type W = crate::W<FREQ_SEL_A_SPEC>;
#[doc = "Field `SOURCES` reader - Packed values"]
pub type SOURCES_R = crate::FieldReader<u32>;
#[doc = "Field `SOURCES` writer - Packed values"]
pub type SOURCES_W<'a, REG> = crate::FieldWriter<'a, REG, 32, u32, crate::Safe>;
impl R {
    #[doc = "Bits 0:31 - Packed values"]
    #[inline(always)]
    pub fn sources(&self) -> SOURCES_R {
        SOURCES_R::new(self.bits)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("FREQ_SEL_A")
            .field("sources", &self.sources())
            .finish()
    }
}
impl W {
    #[doc = "Bits 0:31 - Packed values"]
    #[inline(always)]
    pub fn sources(&mut self) -> SOURCES_W<'_, FREQ_SEL_A_SPEC> {
        SOURCES_W::new(self, 0)
    }
}
#[doc = "RF sequence data source nibbles A\n\nYou can [`read`](crate::Reg::read) this register and get [`freq_sel_a::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`freq_sel_a::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct FREQ_SEL_A_SPEC;
impl crate::RegisterSpec for FREQ_SEL_A_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`freq_sel_a::R`](R) reader structure"]
impl crate::Readable for FREQ_SEL_A_SPEC {}
#[doc = "`write(|w| ..)` method takes [`freq_sel_a::W`](W) writer structure"]
impl crate::Writable for FREQ_SEL_A_SPEC {
    type Safety = crate::Safe;
}
#[doc = "`reset()` method sets FREQ_SEL_A to value 0"]
impl crate::Resettable for FREQ_SEL_A_SPEC {}
