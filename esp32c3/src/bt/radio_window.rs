#[doc = "Register `RADIO_WINDOW` reader"]
pub type R = crate::R<RADIO_WINDOW_SPEC>;
#[doc = "Register `RADIO_WINDOW` writer"]
pub type W = crate::W<RADIO_WINDOW_SPEC>;
#[doc = "Field `FIRST` reader - First timing parameter"]
pub type FIRST_R = crate::FieldReader;
#[doc = "Field `FIRST` writer - First timing parameter"]
pub type FIRST_W<'a, REG> = crate::FieldWriter<'a, REG, 8, u8, crate::Safe>;
#[doc = "Field `SECOND` reader - Second timing parameter"]
pub type SECOND_R = crate::FieldReader;
#[doc = "Field `SECOND` writer - Second timing parameter"]
pub type SECOND_W<'a, REG> = crate::FieldWriter<'a, REG, 8, u8, crate::Safe>;
impl R {
    #[doc = "Bits 0:7 - First timing parameter"]
    #[inline(always)]
    pub fn first(&self) -> FIRST_R {
        FIRST_R::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 16:23 - Second timing parameter"]
    #[inline(always)]
    pub fn second(&self) -> SECOND_R {
        SECOND_R::new(((self.bits >> 16) & 0xff) as u8)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("RADIO_WINDOW")
            .field("first", &self.first())
            .field("second", &self.second())
            .finish()
    }
}
impl W {
    #[doc = "Bits 0:7 - First timing parameter"]
    #[inline(always)]
    pub fn first(&mut self) -> FIRST_W<'_, RADIO_WINDOW_SPEC> {
        FIRST_W::new(self, 0)
    }
    #[doc = "Bits 16:23 - Second timing parameter"]
    #[inline(always)]
    pub fn second(&mut self) -> SECOND_W<'_, RADIO_WINDOW_SPEC> {
        SECOND_W::new(self, 16)
    }
}
#[doc = "Radio timing for 1M\n\nYou can [`read`](crate::Reg::read) this register and get [`radio_window::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`radio_window::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RADIO_WINDOW_SPEC;
impl crate::RegisterSpec for RADIO_WINDOW_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`radio_window::R`](R) reader structure"]
impl crate::Readable for RADIO_WINDOW_SPEC {}
#[doc = "`write(|w| ..)` method takes [`radio_window::W`](W) writer structure"]
impl crate::Writable for RADIO_WINDOW_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets RADIO_WINDOW to value 0"]
impl crate::Resettable for RADIO_WINDOW_SPEC {}
