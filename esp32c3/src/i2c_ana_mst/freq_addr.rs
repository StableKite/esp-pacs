#[doc = "Register `FREQ_ADDR%s` reader"]
pub type R = crate::R<FREQ_ADDR_SPEC>;
#[doc = "Register `FREQ_ADDR%s` writer"]
pub type W = crate::W<FREQ_ADDR_SPEC>;
#[doc = "Field `ADDR` reader - Packed values"]
pub type ADDR_R = crate::FieldReader<u32>;
#[doc = "Field `ADDR` writer - Packed values"]
pub type ADDR_W<'a, REG> = crate::FieldWriter<'a, REG, 32, u32, crate::Safe>;
impl R {
    #[doc = "Bits 0:31 - Packed values"]
    #[inline(always)]
    pub fn addr(&self) -> ADDR_R {
        ADDR_R::new(self.bits)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("FREQ_ADDR")
            .field("addr", &self.addr())
            .finish()
    }
}
impl W {
    #[doc = "Bits 0:31 - Packed values"]
    #[inline(always)]
    pub fn addr(&mut self) -> ADDR_W<'_, FREQ_ADDR_SPEC> {
        ADDR_W::new(self, 0)
    }
}
#[doc = "RF sequence analog bus addresses\n\nYou can [`read`](crate::Reg::read) this register and get [`freq_addr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`freq_addr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct FREQ_ADDR_SPEC;
impl crate::RegisterSpec for FREQ_ADDR_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`freq_addr::R`](R) reader structure"]
impl crate::Readable for FREQ_ADDR_SPEC {}
#[doc = "`write(|w| ..)` method takes [`freq_addr::W`](W) writer structure"]
impl crate::Writable for FREQ_ADDR_SPEC {
    type Safety = crate::Safe;
}
#[doc = "`reset()` method sets FREQ_ADDR%s to value 0"]
impl crate::Resettable for FREQ_ADDR_SPEC {}
