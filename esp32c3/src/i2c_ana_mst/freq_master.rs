#[doc = "Register `FREQ_MASTER` reader"]
pub type R = crate::R<FREQ_MASTER_SPEC>;
#[doc = "Register `FREQ_MASTER` writer"]
pub type W = crate::W<FREQ_MASTER_SPEC>;
#[doc = "Field `MASTERS` reader - Packed values"]
pub type MASTERS_R = crate::FieldReader<u32>;
#[doc = "Field `MASTERS` writer - Packed values"]
pub type MASTERS_W<'a, REG> = crate::FieldWriter<'a, REG, 32, u32, crate::Safe>;
impl R {
    #[doc = "Bits 0:31 - Packed values"]
    #[inline(always)]
    pub fn masters(&self) -> MASTERS_R {
        MASTERS_R::new(self.bits)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("FREQ_MASTER")
            .field("masters", &self.masters())
            .finish()
    }
}
impl W {
    #[doc = "Bits 0:31 - Packed values"]
    #[inline(always)]
    pub fn masters(&mut self) -> MASTERS_W<'_, FREQ_MASTER_SPEC> {
        MASTERS_W::new(self, 0)
    }
}
#[doc = "RF sequence master selection nibbles\n\nYou can [`read`](crate::Reg::read) this register and get [`freq_master::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`freq_master::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct FREQ_MASTER_SPEC;
impl crate::RegisterSpec for FREQ_MASTER_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`freq_master::R`](R) reader structure"]
impl crate::Readable for FREQ_MASTER_SPEC {}
#[doc = "`write(|w| ..)` method takes [`freq_master::W`](W) writer structure"]
impl crate::Writable for FREQ_MASTER_SPEC {
    type Safety = crate::Safe;
}
#[doc = "`reset()` method sets FREQ_MASTER to value 0"]
impl crate::Resettable for FREQ_MASTER_SPEC {}
