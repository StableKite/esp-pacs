#[doc = "Register `TONE` reader"]
pub type R = crate::R<TONE_SPEC>;
#[doc = "Register `TONE` writer"]
pub type W = crate::W<TONE_SPEC>;
#[doc = "Field `STEP` reader - Phase increment"]
pub type STEP_R = crate::FieldReader<u16>;
#[doc = "Field `STEP` writer - Phase increment"]
pub type STEP_W<'a, REG> = crate::FieldWriter<'a, REG, 10, u16, crate::Safe>;
#[doc = "Field `LEVEL` reader - Signed tone level code"]
pub type LEVEL_R = crate::FieldReader;
#[doc = "Field `LEVEL` writer - Signed tone level code"]
pub type LEVEL_W<'a, REG> = crate::FieldWriter<'a, REG, 8, u8, crate::Safe>;
#[doc = "Field `ENABLE` reader - Enable first tone during a detector conversion"]
pub type ENABLE_R = crate::BitReader;
#[doc = "Field `ENABLE` writer - Enable first tone during a detector conversion"]
pub type ENABLE_W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `FINE` reader - Two additional low phase bits in TONE_STEP"]
pub type FINE_R = crate::BitReader;
impl R {
    #[doc = "Bits 0:9 - Phase increment"]
    #[inline(always)]
    pub fn step(&self) -> STEP_R {
        STEP_R::new((self.bits & 0x03ff) as u16)
    }
    #[doc = "Bits 10:17 - Signed tone level code"]
    #[inline(always)]
    pub fn level(&self) -> LEVEL_R {
        LEVEL_R::new(((self.bits >> 10) & 0xff) as u8)
    }
    #[doc = "Bit 18 - Enable first tone during a detector conversion"]
    #[inline(always)]
    pub fn enable(&self) -> ENABLE_R {
        ENABLE_R::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 29 - Two additional low phase bits in TONE_STEP"]
    #[inline(always)]
    pub fn fine(&self) -> FINE_R {
        FINE_R::new(((self.bits >> 29) & 1) != 0)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("TONE")
            .field("step", &self.step())
            .field("level", &self.level())
            .field("enable", &self.enable())
            .field("fine", &self.fine())
            .finish()
    }
}
impl W {
    #[doc = "Bits 0:9 - Phase increment"]
    #[inline(always)]
    pub fn step(&mut self) -> STEP_W<'_, TONE_SPEC> {
        STEP_W::new(self, 0)
    }
    #[doc = "Bits 10:17 - Signed tone level code"]
    #[inline(always)]
    pub fn level(&mut self) -> LEVEL_W<'_, TONE_SPEC> {
        LEVEL_W::new(self, 10)
    }
    #[doc = "Bit 18 - Enable first tone during a detector conversion"]
    #[inline(always)]
    pub fn enable(&mut self) -> ENABLE_W<'_, TONE_SPEC> {
        ENABLE_W::new(self, 18)
    }
}
#[doc = "First transmit calibration tone\n\nYou can [`read`](crate::Reg::read) this register and get [`tone::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tone::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TONE_SPEC;
impl crate::RegisterSpec for TONE_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`tone::R`](R) reader structure"]
impl crate::Readable for TONE_SPEC {}
#[doc = "`write(|w| ..)` method takes [`tone::W`](W) writer structure"]
impl crate::Writable for TONE_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets TONE to value 0"]
impl crate::Resettable for TONE_SPEC {}
