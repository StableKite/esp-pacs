#[doc = "Register `DPO_D` reader"]
pub type R = crate::R<DPO_D_SPEC>;
#[doc = "Register `DPO_D` writer"]
pub type W = crate::W<DPO_D_SPEC>;
#[doc = "Field `CONFIG` reader - DPO configuration"]
pub type CONFIG_R = crate::FieldReader;
#[doc = "Field `CONFIG` writer - DPO configuration"]
pub type CONFIG_W<'a, REG> = crate::FieldWriter<'a, REG, 4, u8, crate::Safe>;
impl R {
    #[doc = "Bits 7:10 - DPO configuration"]
    #[inline(always)]
    pub fn config(&self) -> CONFIG_R {
        CONFIG_R::new(((self.bits >> 7) & 0x0f) as u8)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("DPO_D")
            .field("config", &self.config())
            .finish()
    }
}
impl W {
    #[doc = "Bits 7:10 - DPO configuration"]
    #[inline(always)]
    pub fn config(&mut self) -> CONFIG_W<'_, DPO_D_SPEC> {
        CONFIG_W::new(self, 7)
    }
}
#[doc = "Bluetooth receive DPO settings\n\nYou can [`read`](crate::Reg::read) this register and get [`dpo_d::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dpo_d::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DPO_D_SPEC;
impl crate::RegisterSpec for DPO_D_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dpo_d::R`](R) reader structure"]
impl crate::Readable for DPO_D_SPEC {}
#[doc = "`write(|w| ..)` method takes [`dpo_d::W`](W) writer structure"]
impl crate::Writable for DPO_D_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets DPO_D to value 0"]
impl crate::Resettable for DPO_D_SPEC {}
