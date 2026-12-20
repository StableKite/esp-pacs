#[doc = "Register `DPO_A` reader"]
pub type R = crate::R<DPO_A_SPEC>;
#[doc = "Register `DPO_A` writer"]
pub type W = crate::W<DPO_A_SPEC>;
#[doc = "Field `LOW` reader - Low DPO setting"]
pub type LOW_R = crate::FieldReader;
#[doc = "Field `LOW` writer - Low DPO setting"]
pub type LOW_W<'a, REG> = crate::FieldWriter<'a, REG, 6, u8, crate::Safe>;
#[doc = "Field `HIGH` reader - High DPO settings"]
pub type HIGH_R = crate::FieldReader;
#[doc = "Field `HIGH` writer - High DPO settings"]
pub type HIGH_W<'a, REG> = crate::FieldWriter<'a, REG, 8, u8, crate::Safe>;
impl R {
    #[doc = "Bits 0:5 - Low DPO setting"]
    #[inline(always)]
    pub fn low(&self) -> LOW_R {
        LOW_R::new((self.bits & 0x3f) as u8)
    }
    #[doc = "Bits 10:17 - High DPO settings"]
    #[inline(always)]
    pub fn high(&self) -> HIGH_R {
        HIGH_R::new(((self.bits >> 10) & 0xff) as u8)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("DPO_A")
            .field("low", &self.low())
            .field("high", &self.high())
            .finish()
    }
}
impl W {
    #[doc = "Bits 0:5 - Low DPO setting"]
    #[inline(always)]
    pub fn low(&mut self) -> LOW_W<'_, DPO_A_SPEC> {
        LOW_W::new(self, 0)
    }
    #[doc = "Bits 10:17 - High DPO settings"]
    #[inline(always)]
    pub fn high(&mut self) -> HIGH_W<'_, DPO_A_SPEC> {
        HIGH_W::new(self, 10)
    }
}
#[doc = "Bluetooth receive DPO settings\n\nYou can [`read`](crate::Reg::read) this register and get [`dpo_a::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dpo_a::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DPO_A_SPEC;
impl crate::RegisterSpec for DPO_A_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dpo_a::R`](R) reader structure"]
impl crate::Readable for DPO_A_SPEC {}
#[doc = "`write(|w| ..)` method takes [`dpo_a::W`](W) writer structure"]
impl crate::Writable for DPO_A_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets DPO_A to value 0"]
impl crate::Resettable for DPO_A_SPEC {}
