#[doc = "Register `RESOLVE_LIST` reader"]
pub type R = crate::R<RESOLVE_LIST_SPEC>;
#[doc = "Register `RESOLVE_LIST` writer"]
pub type W = crate::W<RESOLVE_LIST_SPEC>;
#[doc = "Field `BASE` reader - Exchange memory address"]
pub type BASE_R = crate::FieldReader<u16>;
#[doc = "Field `BASE` writer - Exchange memory address"]
pub type BASE_W<'a, REG> = crate::FieldWriter<'a, REG, 16, u16, crate::Safe>;
#[doc = "Field `COUNT` reader - Number of entries"]
pub type COUNT_R = crate::FieldReader;
#[doc = "Field `COUNT` writer - Number of entries"]
pub type COUNT_W<'a, REG> = crate::FieldWriter<'a, REG, 8, u8, crate::Safe>;
impl R {
    #[doc = "Bits 0:15 - Exchange memory address"]
    #[inline(always)]
    pub fn base(&self) -> BASE_R {
        BASE_R::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:23 - Number of entries"]
    #[inline(always)]
    pub fn count(&self) -> COUNT_R {
        COUNT_R::new(((self.bits >> 16) & 0xff) as u8)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("RESOLVE_LIST")
            .field("base", &self.base())
            .field("count", &self.count())
            .finish()
    }
}
impl W {
    #[doc = "Bits 0:15 - Exchange memory address"]
    #[inline(always)]
    pub fn base(&mut self) -> BASE_W<'_, RESOLVE_LIST_SPEC> {
        BASE_W::new(self, 0)
    }
    #[doc = "Bits 16:23 - Number of entries"]
    #[inline(always)]
    pub fn count(&mut self) -> COUNT_W<'_, RESOLVE_LIST_SPEC> {
        COUNT_W::new(self, 16)
    }
}
#[doc = "Resolving list\n\nYou can [`read`](crate::Reg::read) this register and get [`resolve_list::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`resolve_list::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RESOLVE_LIST_SPEC;
impl crate::RegisterSpec for RESOLVE_LIST_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`resolve_list::R`](R) reader structure"]
impl crate::Readable for RESOLVE_LIST_SPEC {}
#[doc = "`write(|w| ..)` method takes [`resolve_list::W`](W) writer structure"]
impl crate::Writable for RESOLVE_LIST_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets RESOLVE_LIST to value 0"]
impl crate::Resettable for RESOLVE_LIST_SPEC {}
