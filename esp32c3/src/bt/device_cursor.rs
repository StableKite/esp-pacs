#[doc = "Register `DEVICE_CURSOR` reader"]
pub type R = crate::R<DEVICE_CURSOR_SPEC>;
#[doc = "Register `DEVICE_CURSOR` writer"]
pub type W = crate::W<DEVICE_CURSOR_SPEC>;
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
        f.debug_struct("DEVICE_CURSOR")
            .field("base", &self.base())
            .finish()
    }
}
impl W {
    #[doc = "Bits 0:15 - Exchange memory address"]
    #[inline(always)]
    pub fn base(&mut self) -> BASE_W<'_, DEVICE_CURSOR_SPEC> {
        BASE_W::new(self, 0)
    }
}
#[doc = "Device address list cursor\n\nYou can [`read`](crate::Reg::read) this register and get [`device_cursor::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`device_cursor::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DEVICE_CURSOR_SPEC;
impl crate::RegisterSpec for DEVICE_CURSOR_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`device_cursor::R`](R) reader structure"]
impl crate::Readable for DEVICE_CURSOR_SPEC {}
#[doc = "`write(|w| ..)` method takes [`device_cursor::W`](W) writer structure"]
impl crate::Writable for DEVICE_CURSOR_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets DEVICE_CURSOR to value 0"]
impl crate::Resettable for DEVICE_CURSOR_SPEC {}
