#[doc = "Register `FREQ_MEM_SEL%s` reader"]
pub type R = crate::R<FREQ_MEM_SEL_SPEC>;
#[doc = "Register `FREQ_MEM_SEL%s` writer"]
pub type W = crate::W<FREQ_MEM_SEL_SPEC>;
#[doc = "Field `SOURCES` reader - Use table bytes for operations zero through seven"]
pub type SOURCES_R = crate::FieldReader;
#[doc = "Field `SOURCES` writer - Use table bytes for operations zero through seven"]
pub type SOURCES_W<'a, REG> = crate::FieldWriter<'a, REG, 8, u8, crate::Safe>;
impl R {
    #[doc = "Bits 0:7 - Use table bytes for operations zero through seven"]
    #[inline(always)]
    pub fn sources(&self) -> SOURCES_R {
        SOURCES_R::new((self.bits & 0xff) as u8)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("FREQ_MEM_SEL")
            .field("sources", &self.sources())
            .finish()
    }
}
impl W {
    #[doc = "Bits 0:7 - Use table bytes for operations zero through seven"]
    #[inline(always)]
    pub fn sources(&mut self) -> SOURCES_W<'_, FREQ_MEM_SEL_SPEC> {
        SOURCES_W::new(self, 0)
    }
}
#[doc = "RF sequence table source selection\n\nYou can [`read`](crate::Reg::read) this register and get [`freq_mem_sel::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`freq_mem_sel::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct FREQ_MEM_SEL_SPEC;
impl crate::RegisterSpec for FREQ_MEM_SEL_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`freq_mem_sel::R`](R) reader structure"]
impl crate::Readable for FREQ_MEM_SEL_SPEC {}
#[doc = "`write(|w| ..)` method takes [`freq_mem_sel::W`](W) writer structure"]
impl crate::Writable for FREQ_MEM_SEL_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets FREQ_MEM_SEL%s to value 0"]
impl crate::Resettable for FREQ_MEM_SEL_SPEC {}
