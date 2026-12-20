#[doc = "Register `NATIVE_CLK` reader"]
pub type R = crate::R<NATIVE_CLK_SPEC>;
#[doc = "Register `NATIVE_CLK` writer"]
pub type W = crate::W<NATIVE_CLK_SPEC>;
#[doc = "Field `HALF_SLOTS` reader - Captured half slot counter"]
pub type HALF_SLOTS_R = crate::FieldReader<u32>;
#[doc = "Field `SAMPLE` reader - Request capture, cleared by hardware when both counters are ready"]
pub type SAMPLE_R = crate::BitReader;
#[doc = "Field `SAMPLE` writer - Request capture, cleared by hardware when both counters are ready"]
pub type SAMPLE_W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:27 - Captured half slot counter"]
    #[inline(always)]
    pub fn half_slots(&self) -> HALF_SLOTS_R {
        HALF_SLOTS_R::new(self.bits & 0x0fff_ffff)
    }
    #[doc = "Bit 31 - Request capture, cleared by hardware when both counters are ready"]
    #[inline(always)]
    pub fn sample(&self) -> SAMPLE_R {
        SAMPLE_R::new(((self.bits >> 31) & 1) != 0)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("NATIVE_CLK")
            .field("half_slots", &self.half_slots())
            .field("sample", &self.sample())
            .finish()
    }
}
impl W {
    #[doc = "Bit 31 - Request capture, cleared by hardware when both counters are ready"]
    #[inline(always)]
    pub fn sample(&mut self) -> SAMPLE_W<'_, NATIVE_CLK_SPEC> {
        SAMPLE_W::new(self, 31)
    }
}
#[doc = "Native clock capture\n\nYou can [`read`](crate::Reg::read) this register and get [`native_clk::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`native_clk::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct NATIVE_CLK_SPEC;
impl crate::RegisterSpec for NATIVE_CLK_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`native_clk::R`](R) reader structure"]
impl crate::Readable for NATIVE_CLK_SPEC {}
#[doc = "`write(|w| ..)` method takes [`native_clk::W`](W) writer structure"]
impl crate::Writable for NATIVE_CLK_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets NATIVE_CLK to value 0"]
impl crate::Resettable for NATIVE_CLK_SPEC {}
