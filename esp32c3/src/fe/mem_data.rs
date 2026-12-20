#[doc = "Register `MEM_DATA` reader"]
pub type R = crate::R<MEM_DATA_SPEC>;
#[doc = "Register `MEM_DATA` writer"]
pub type W = crate::W<MEM_DATA_SPEC>;
#[doc = "Field `VALUE` reader - Data word"]
pub type VALUE_R = crate::FieldReader<u32>;
#[doc = "Field `VALUE` writer - Data word"]
pub type VALUE_W<'a, REG> = crate::FieldWriter<'a, REG, 32, u32, crate::Safe>;
impl R {
    #[doc = "Bits 0:31 - Data word"]
    #[inline(always)]
    pub fn value(&self) -> VALUE_R {
        VALUE_R::new(self.bits)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("MEM_DATA")
            .field("value", &self.value())
            .finish()
    }
}
impl W {
    #[doc = "Bits 0:31 - Data word"]
    #[inline(always)]
    pub fn value(&mut self) -> VALUE_W<'_, MEM_DATA_SPEC> {
        VALUE_W::new(self, 0)
    }
}
#[doc = "Gain and parallel bus memory write data\n\nYou can [`read`](crate::Reg::read) this register and get [`mem_data::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`mem_data::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct MEM_DATA_SPEC;
impl crate::RegisterSpec for MEM_DATA_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`mem_data::R`](R) reader structure"]
impl crate::Readable for MEM_DATA_SPEC {}
#[doc = "`write(|w| ..)` method takes [`mem_data::W`](W) writer structure"]
impl crate::Writable for MEM_DATA_SPEC {
    type Safety = crate::Safe;
}
#[doc = "`reset()` method sets MEM_DATA to value 0"]
impl crate::Resettable for MEM_DATA_SPEC {}
