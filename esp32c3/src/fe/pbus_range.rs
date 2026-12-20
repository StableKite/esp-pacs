#[doc = "Register `PBUS_RANGE%s` reader"]
pub type R = crate::R<PBUS_RANGE_SPEC>;
#[doc = "Register `PBUS_RANGE%s` writer"]
pub type W = crate::W<PBUS_RANGE_SPEC>;
#[doc = "Field `ON_START` reader - First enable command"]
pub type ON_START_R = crate::FieldReader;
#[doc = "Field `ON_START` writer - First enable command"]
pub type ON_START_W<'a, REG> = crate::FieldWriter<'a, REG, 8, u8, crate::Safe>;
#[doc = "Field `ON_END` reader - Last enable command"]
pub type ON_END_R = crate::FieldReader;
#[doc = "Field `ON_END` writer - Last enable command"]
pub type ON_END_W<'a, REG> = crate::FieldWriter<'a, REG, 8, u8, crate::Safe>;
#[doc = "Field `OFF_START` reader - First disable command"]
pub type OFF_START_R = crate::FieldReader;
#[doc = "Field `OFF_START` writer - First disable command"]
pub type OFF_START_W<'a, REG> = crate::FieldWriter<'a, REG, 8, u8, crate::Safe>;
#[doc = "Field `OFF_END` reader - Last disable command"]
pub type OFF_END_R = crate::FieldReader;
#[doc = "Field `OFF_END` writer - Last disable command"]
pub type OFF_END_W<'a, REG> = crate::FieldWriter<'a, REG, 8, u8, crate::Safe>;
impl R {
    #[doc = "Bits 0:7 - First enable command"]
    #[inline(always)]
    pub fn on_start(&self) -> ON_START_R {
        ON_START_R::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15 - Last enable command"]
    #[inline(always)]
    pub fn on_end(&self) -> ON_END_R {
        ON_END_R::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bits 16:23 - First disable command"]
    #[inline(always)]
    pub fn off_start(&self) -> OFF_START_R {
        OFF_START_R::new(((self.bits >> 16) & 0xff) as u8)
    }
    #[doc = "Bits 24:31 - Last disable command"]
    #[inline(always)]
    pub fn off_end(&self) -> OFF_END_R {
        OFF_END_R::new(((self.bits >> 24) & 0xff) as u8)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("PBUS_RANGE")
            .field("on_start", &self.on_start())
            .field("on_end", &self.on_end())
            .field("off_start", &self.off_start())
            .field("off_end", &self.off_end())
            .finish()
    }
}
impl W {
    #[doc = "Bits 0:7 - First enable command"]
    #[inline(always)]
    pub fn on_start(&mut self) -> ON_START_W<'_, PBUS_RANGE_SPEC> {
        ON_START_W::new(self, 0)
    }
    #[doc = "Bits 8:15 - Last enable command"]
    #[inline(always)]
    pub fn on_end(&mut self) -> ON_END_W<'_, PBUS_RANGE_SPEC> {
        ON_END_W::new(self, 8)
    }
    #[doc = "Bits 16:23 - First disable command"]
    #[inline(always)]
    pub fn off_start(&mut self) -> OFF_START_W<'_, PBUS_RANGE_SPEC> {
        OFF_START_W::new(self, 16)
    }
    #[doc = "Bits 24:31 - Last disable command"]
    #[inline(always)]
    pub fn off_end(&mut self) -> OFF_END_W<'_, PBUS_RANGE_SPEC> {
        OFF_END_W::new(self, 24)
    }
}
#[doc = "Parallel bus sequence boundaries\n\nYou can [`read`](crate::Reg::read) this register and get [`pbus_range::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pbus_range::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct PBUS_RANGE_SPEC;
impl crate::RegisterSpec for PBUS_RANGE_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`pbus_range::R`](R) reader structure"]
impl crate::Readable for PBUS_RANGE_SPEC {}
#[doc = "`write(|w| ..)` method takes [`pbus_range::W`](W) writer structure"]
impl crate::Writable for PBUS_RANGE_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets PBUS_RANGE%s to value 0"]
impl crate::Resettable for PBUS_RANGE_SPEC {}
