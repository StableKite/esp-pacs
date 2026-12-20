#[doc = "Register `DPO_B` reader"]
pub type R = crate::R<DPO_B_SPEC>;
#[doc = "Register `DPO_B` writer"]
pub type W = crate::W<DPO_B_SPEC>;
#[doc = "Field `OPTION1` reader - DPO option at bit 1"]
pub type OPTION1_R = crate::BitReader;
#[doc = "Field `OPTION1` writer - DPO option at bit 1"]
pub type OPTION1_W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `HIGH` reader - High DPO setting"]
pub type HIGH_R = crate::FieldReader;
#[doc = "Field `HIGH` writer - High DPO setting"]
pub type HIGH_W<'a, REG> = crate::FieldWriter<'a, REG, 4, u8, crate::Safe>;
impl R {
    #[doc = "Bit 1 - DPO option at bit 1"]
    #[inline(always)]
    pub fn option1(&self) -> OPTION1_R {
        OPTION1_R::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 27:30 - High DPO setting"]
    #[inline(always)]
    pub fn high(&self) -> HIGH_R {
        HIGH_R::new(((self.bits >> 27) & 0x0f) as u8)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("DPO_B")
            .field("option1", &self.option1())
            .field("high", &self.high())
            .finish()
    }
}
impl W {
    #[doc = "Bit 1 - DPO option at bit 1"]
    #[inline(always)]
    pub fn option1(&mut self) -> OPTION1_W<'_, DPO_B_SPEC> {
        OPTION1_W::new(self, 1)
    }
    #[doc = "Bits 27:30 - High DPO setting"]
    #[inline(always)]
    pub fn high(&mut self) -> HIGH_W<'_, DPO_B_SPEC> {
        HIGH_W::new(self, 27)
    }
}
#[doc = "Bluetooth receive DPO settings\n\nYou can [`read`](crate::Reg::read) this register and get [`dpo_b::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dpo_b::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DPO_B_SPEC;
impl crate::RegisterSpec for DPO_B_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dpo_b::R`](R) reader structure"]
impl crate::Readable for DPO_B_SPEC {}
#[doc = "`write(|w| ..)` method takes [`dpo_b::W`](W) writer structure"]
impl crate::Writable for DPO_B_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets DPO_B to value 0"]
impl crate::Resettable for DPO_B_SPEC {}
