#[doc = "Register `RADIO_DELAY` reader"]
pub type R = crate::R<RADIO_DELAY_SPEC>;
#[doc = "Register `RADIO_DELAY` writer"]
pub type W = crate::W<RADIO_DELAY_SPEC>;
#[doc = "Field `VALUE` reader - Radio delay"]
pub type VALUE_R = crate::FieldReader;
#[doc = "Field `VALUE` writer - Radio delay"]
pub type VALUE_W<'a, REG> = crate::FieldWriter<'a, REG, 7, u8, crate::Safe>;
#[doc = "Field `MIDDLE` reader - Radio delay configuration"]
pub type MIDDLE_R = crate::FieldReader<u16>;
#[doc = "Field `MIDDLE` writer - Radio delay configuration"]
pub type MIDDLE_W<'a, REG> = crate::FieldWriter<'a, REG, 9, u16, crate::Safe>;
#[doc = "Field `HIGH` reader - Radio timing configuration"]
pub type HIGH_R = crate::FieldReader<u16>;
#[doc = "Field `HIGH` writer - Radio timing configuration"]
pub type HIGH_W<'a, REG> = crate::FieldWriter<'a, REG, 16, u16, crate::Safe>;
impl R {
    #[doc = "Bits 0:6 - Radio delay"]
    #[inline(always)]
    pub fn value(&self) -> VALUE_R {
        VALUE_R::new((self.bits & 0x7f) as u8)
    }
    #[doc = "Bits 7:15 - Radio delay configuration"]
    #[inline(always)]
    pub fn middle(&self) -> MIDDLE_R {
        MIDDLE_R::new(((self.bits >> 7) & 0x01ff) as u16)
    }
    #[doc = "Bits 16:31 - Radio timing configuration"]
    #[inline(always)]
    pub fn high(&self) -> HIGH_R {
        HIGH_R::new(((self.bits >> 16) & 0xffff) as u16)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("RADIO_DELAY")
            .field("value", &self.value())
            .field("middle", &self.middle())
            .field("high", &self.high())
            .finish()
    }
}
impl W {
    #[doc = "Bits 0:6 - Radio delay"]
    #[inline(always)]
    pub fn value(&mut self) -> VALUE_W<'_, RADIO_DELAY_SPEC> {
        VALUE_W::new(self, 0)
    }
    #[doc = "Bits 7:15 - Radio delay configuration"]
    #[inline(always)]
    pub fn middle(&mut self) -> MIDDLE_W<'_, RADIO_DELAY_SPEC> {
        MIDDLE_W::new(self, 7)
    }
    #[doc = "Bits 16:31 - Radio timing configuration"]
    #[inline(always)]
    pub fn high(&mut self) -> HIGH_W<'_, RADIO_DELAY_SPEC> {
        HIGH_W::new(self, 16)
    }
}
#[doc = "Radio delay for 1M\n\nYou can [`read`](crate::Reg::read) this register and get [`radio_delay::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`radio_delay::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RADIO_DELAY_SPEC;
impl crate::RegisterSpec for RADIO_DELAY_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`radio_delay::R`](R) reader structure"]
impl crate::Readable for RADIO_DELAY_SPEC {}
#[doc = "`write(|w| ..)` method takes [`radio_delay::W`](W) writer structure"]
impl crate::Writable for RADIO_DELAY_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets RADIO_DELAY to value 0"]
impl crate::Resettable for RADIO_DELAY_SPEC {}
