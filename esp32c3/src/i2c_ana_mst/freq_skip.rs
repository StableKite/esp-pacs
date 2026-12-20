#[doc = "Register `FREQ_SKIP` reader"]
pub type R = crate::R<FREQ_SKIP_SPEC>;
#[doc = "Register `FREQ_SKIP` writer"]
pub type W = crate::W<FREQ_SKIP_SPEC>;
#[doc = "Field `SKIP` reader - Skip mask for operations zero through seven"]
pub type SKIP_R = crate::FieldReader;
#[doc = "Field `SKIP` writer - Skip mask for operations zero through seven"]
pub type SKIP_W<'a, REG> = crate::FieldWriter<'a, REG, 8, u8, crate::Safe>;
impl R {
    #[doc = "Bits 0:7 - Skip mask for operations zero through seven"]
    #[inline(always)]
    pub fn skip(&self) -> SKIP_R {
        SKIP_R::new((self.bits & 0xff) as u8)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("FREQ_SKIP")
            .field("skip", &self.skip())
            .finish()
    }
}
impl W {
    #[doc = "Bits 0:7 - Skip mask for operations zero through seven"]
    #[inline(always)]
    pub fn skip(&mut self) -> SKIP_W<'_, FREQ_SKIP_SPEC> {
        SKIP_W::new(self, 0)
    }
}
#[doc = "RF sequence skip mask\n\nYou can [`read`](crate::Reg::read) this register and get [`freq_skip::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`freq_skip::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct FREQ_SKIP_SPEC;
impl crate::RegisterSpec for FREQ_SKIP_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`freq_skip::R`](R) reader structure"]
impl crate::Readable for FREQ_SKIP_SPEC {}
#[doc = "`write(|w| ..)` method takes [`freq_skip::W`](W) writer structure"]
impl crate::Writable for FREQ_SKIP_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets FREQ_SKIP to value 0"]
impl crate::Resettable for FREQ_SKIP_SPEC {}
