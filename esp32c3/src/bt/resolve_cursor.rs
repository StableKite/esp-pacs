#[doc = "Register `RESOLVE_CURSOR` reader"]
pub type R = crate::R<RESOLVE_CURSOR_SPEC>;
#[doc = "Register `RESOLVE_CURSOR` writer"]
pub type W = crate::W<RESOLVE_CURSOR_SPEC>;
#[doc = "Field `BASE` reader - Exchange memory address"]
pub type BASE_R = crate::FieldReader<u16>;
#[doc = "Field `BASE` writer - Exchange memory address"]
pub type BASE_W<'a, REG> = crate::FieldWriter<'a, REG, 16, u16, crate::Safe>;
impl R {
    #[doc = "Bits 0:15 - Exchange memory address"]
    #[inline(always)]
    pub fn base(&self) -> BASE_R {
        BASE_R::new((self.bits & 0xffff) as u16)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("RESOLVE_CURSOR")
            .field("base", &self.base())
            .finish()
    }
}
impl W {
    #[doc = "Bits 0:15 - Exchange memory address"]
    #[inline(always)]
    pub fn base(&mut self) -> BASE_W<'_, RESOLVE_CURSOR_SPEC> {
        BASE_W::new(self, 0)
    }
}
#[doc = "Resolving list cursor\n\nYou can [`read`](crate::Reg::read) this register and get [`resolve_cursor::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`resolve_cursor::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RESOLVE_CURSOR_SPEC;
impl crate::RegisterSpec for RESOLVE_CURSOR_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`resolve_cursor::R`](R) reader structure"]
impl crate::Readable for RESOLVE_CURSOR_SPEC {}
#[doc = "`write(|w| ..)` method takes [`resolve_cursor::W`](W) writer structure"]
impl crate::Writable for RESOLVE_CURSOR_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets RESOLVE_CURSOR to value 0"]
impl crate::Resettable for RESOLVE_CURSOR_SPEC {}
