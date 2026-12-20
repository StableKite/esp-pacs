#[doc = "Register `DPO_C` reader"]
pub type R = crate::R<DPO_C_SPEC>;
#[doc = "Register `DPO_C` writer"]
pub type W = crate::W<DPO_C_SPEC>;
#[doc = "Field `MODE` reader - DPO mode"]
pub type MODE_R = crate::FieldReader;
#[doc = "Field `MODE` writer - DPO mode"]
pub type MODE_W<'a, REG> = crate::FieldWriter<'a, REG, 2, u8, crate::Safe>;
impl R {
    #[doc = "Bits 4:5 - DPO mode"]
    #[inline(always)]
    pub fn mode(&self) -> MODE_R {
        MODE_R::new(((self.bits >> 4) & 3) as u8)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("DPO_C").field("mode", &self.mode()).finish()
    }
}
impl W {
    #[doc = "Bits 4:5 - DPO mode"]
    #[inline(always)]
    pub fn mode(&mut self) -> MODE_W<'_, DPO_C_SPEC> {
        MODE_W::new(self, 4)
    }
}
#[doc = "Bluetooth receive DPO settings\n\nYou can [`read`](crate::Reg::read) this register and get [`dpo_c::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dpo_c::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DPO_C_SPEC;
impl crate::RegisterSpec for DPO_C_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dpo_c::R`](R) reader structure"]
impl crate::Readable for DPO_C_SPEC {}
#[doc = "`write(|w| ..)` method takes [`dpo_c::W`](W) writer structure"]
impl crate::Writable for DPO_C_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets DPO_C to value 0"]
impl crate::Resettable for DPO_C_SPEC {}
