#[doc = "Register `EVENT_TIMING` reader"]
pub type R = crate::R<EVENT_TIMING_SPEC>;
#[doc = "Register `EVENT_TIMING` writer"]
pub type W = crate::W<EVENT_TIMING_SPEC>;
#[doc = "Field `FIRST` reader - First timing interval in half microseconds"]
pub type FIRST_R = crate::FieldReader<u16>;
#[doc = "Field `FIRST` writer - First timing interval in half microseconds"]
pub type FIRST_W<'a, REG> = crate::FieldWriter<'a, REG, 9, u16, crate::Safe>;
#[doc = "Field `SECOND` reader - Second timing interval in half microseconds"]
pub type SECOND_R = crate::FieldReader<u16>;
#[doc = "Field `SECOND` writer - Second timing interval in half microseconds"]
pub type SECOND_W<'a, REG> = crate::FieldWriter<'a, REG, 10, u16, crate::Safe>;
impl R {
    #[doc = "Bits 0:8 - First timing interval in half microseconds"]
    #[inline(always)]
    pub fn first(&self) -> FIRST_R {
        FIRST_R::new((self.bits & 0x01ff) as u16)
    }
    #[doc = "Bits 16:25 - Second timing interval in half microseconds"]
    #[inline(always)]
    pub fn second(&self) -> SECOND_R {
        SECOND_R::new(((self.bits >> 16) & 0x03ff) as u16)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("EVENT_TIMING")
            .field("first", &self.first())
            .field("second", &self.second())
            .finish()
    }
}
impl W {
    #[doc = "Bits 0:8 - First timing interval in half microseconds"]
    #[inline(always)]
    pub fn first(&mut self) -> FIRST_W<'_, EVENT_TIMING_SPEC> {
        FIRST_W::new(self, 0)
    }
    #[doc = "Bits 16:25 - Second timing interval in half microseconds"]
    #[inline(always)]
    pub fn second(&mut self) -> SECOND_W<'_, EVENT_TIMING_SPEC> {
        SECOND_W::new(self, 16)
    }
}
#[doc = "Event timing configuration\n\nYou can [`read`](crate::Reg::read) this register and get [`event_timing::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`event_timing::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct EVENT_TIMING_SPEC;
impl crate::RegisterSpec for EVENT_TIMING_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`event_timing::R`](R) reader structure"]
impl crate::Readable for EVENT_TIMING_SPEC {}
#[doc = "`write(|w| ..)` method takes [`event_timing::W`](W) writer structure"]
impl crate::Writable for EVENT_TIMING_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets EVENT_TIMING to value 0"]
impl crate::Resettable for EVENT_TIMING_SPEC {}
