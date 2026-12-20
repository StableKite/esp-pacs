#[doc = "Register `SAR_TIMING` reader"]
pub type R = crate::R<SAR_TIMING_SPEC>;
#[doc = "Register `SAR_TIMING` writer"]
pub type W = crate::W<SAR_TIMING_SPEC>;
#[doc = "Field `TIMING` reader - Conversion timing parameters"]
pub type TIMING_R = crate::FieldReader<u16>;
#[doc = "Field `TIMING` writer - Conversion timing parameters"]
pub type TIMING_W<'a, REG> = crate::FieldWriter<'a, REG, 16, u16, crate::Safe>;
impl R {
    #[doc = "Bits 0:15 - Conversion timing parameters"]
    #[inline(always)]
    pub fn timing(&self) -> TIMING_R {
        TIMING_R::new((self.bits & 0xffff) as u16)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("SAR_TIMING")
            .field("timing", &self.timing())
            .finish()
    }
}
impl W {
    #[doc = "Bits 0:15 - Conversion timing parameters"]
    #[inline(always)]
    pub fn timing(&mut self) -> TIMING_W<'_, SAR_TIMING_SPEC> {
        TIMING_W::new(self, 0)
    }
}
#[doc = "Modem SAR timing\n\nYou can [`read`](crate::Reg::read) this register and get [`sar_timing::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`sar_timing::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct SAR_TIMING_SPEC;
impl crate::RegisterSpec for SAR_TIMING_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`sar_timing::R`](R) reader structure"]
impl crate::Readable for SAR_TIMING_SPEC {}
#[doc = "`write(|w| ..)` method takes [`sar_timing::W`](W) writer structure"]
impl crate::Writable for SAR_TIMING_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets SAR_TIMING to value 0"]
impl crate::Resettable for SAR_TIMING_SPEC {}
