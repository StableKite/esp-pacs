#[doc = "Register `IQ_MODE` reader"]
pub type R = crate::R<IQ_MODE_SPEC>;
#[doc = "Register `IQ_MODE` writer"]
pub type W = crate::W<IQ_MODE_SPEC>;
#[doc = "Field `SOURCE` reader - Input selection"]
pub type SOURCE_R = crate::FieldReader;
#[doc = "Field `SOURCE` writer - Input selection"]
pub type SOURCE_W<'a, REG> = crate::FieldWriter<'a, REG, 2, u8, crate::Safe>;
impl R {
    #[doc = "Bits 26:27 - Input selection"]
    #[inline(always)]
    pub fn source(&self) -> SOURCE_R {
        SOURCE_R::new(((self.bits >> 26) & 3) as u8)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("IQ_MODE")
            .field("source", &self.source())
            .finish()
    }
}
impl W {
    #[doc = "Bits 26:27 - Input selection"]
    #[inline(always)]
    pub fn source(&mut self) -> SOURCE_W<'_, IQ_MODE_SPEC> {
        SOURCE_W::new(self, 26)
    }
}
#[doc = "IQ estimator input\n\nYou can [`read`](crate::Reg::read) this register and get [`iq_mode::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`iq_mode::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct IQ_MODE_SPEC;
impl crate::RegisterSpec for IQ_MODE_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`iq_mode::R`](R) reader structure"]
impl crate::Readable for IQ_MODE_SPEC {}
#[doc = "`write(|w| ..)` method takes [`iq_mode::W`](W) writer structure"]
impl crate::Writable for IQ_MODE_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets IQ_MODE to value 0"]
impl crate::Resettable for IQ_MODE_SPEC {}
