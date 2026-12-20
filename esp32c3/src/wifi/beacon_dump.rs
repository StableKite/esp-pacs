#[doc = "Register `BEACON_DUMP` reader"]
pub type R = crate::R<BEACON_DUMP_SPEC>;
#[doc = "Register `BEACON_DUMP` writer"]
pub type W = crate::W<BEACON_DUMP_SPEC>;
#[doc = "Field `COUNT` reader - Beacon delivery control at bit 0"]
pub type COUNT_R = crate::FieldReader;
#[doc = "Field `COUNT` writer - Beacon delivery control at bit 0"]
pub type COUNT_W<'a, REG> = crate::FieldWriter<'a, REG, 8, u8, crate::Safe>;
#[doc = "Field `PERIOD` reader - Beacon delivery control at bit 8"]
pub type PERIOD_R = crate::FieldReader;
#[doc = "Field `PERIOD` writer - Beacon delivery control at bit 8"]
pub type PERIOD_W<'a, REG> = crate::FieldWriter<'a, REG, 7, u8, crate::Safe>;
#[doc = "Field `ENABLE` reader - Beacon delivery control at bit 15"]
pub type ENABLE_R = crate::BitReader;
#[doc = "Field `ENABLE` writer - Beacon delivery control at bit 15"]
pub type ENABLE_W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:7 - Beacon delivery control at bit 0"]
    #[inline(always)]
    pub fn count(&self) -> COUNT_R {
        COUNT_R::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:14 - Beacon delivery control at bit 8"]
    #[inline(always)]
    pub fn period(&self) -> PERIOD_R {
        PERIOD_R::new(((self.bits >> 8) & 0x7f) as u8)
    }
    #[doc = "Bit 15 - Beacon delivery control at bit 15"]
    #[inline(always)]
    pub fn enable(&self) -> ENABLE_R {
        ENABLE_R::new(((self.bits >> 15) & 1) != 0)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("BEACON_DUMP")
            .field("count", &self.count())
            .field("period", &self.period())
            .field("enable", &self.enable())
            .finish()
    }
}
impl W {
    #[doc = "Bits 0:7 - Beacon delivery control at bit 0"]
    #[inline(always)]
    pub fn count(&mut self) -> COUNT_W<'_, BEACON_DUMP_SPEC> {
        COUNT_W::new(self, 0)
    }
    #[doc = "Bits 8:14 - Beacon delivery control at bit 8"]
    #[inline(always)]
    pub fn period(&mut self) -> PERIOD_W<'_, BEACON_DUMP_SPEC> {
        PERIOD_W::new(self, 8)
    }
    #[doc = "Bit 15 - Beacon delivery control at bit 15"]
    #[inline(always)]
    pub fn enable(&mut self) -> ENABLE_W<'_, BEACON_DUMP_SPEC> {
        ENABLE_W::new(self, 15)
    }
}
#[doc = "Beacon delivery control\n\nYou can [`read`](crate::Reg::read) this register and get [`beacon_dump::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`beacon_dump::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct BEACON_DUMP_SPEC;
impl crate::RegisterSpec for BEACON_DUMP_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`beacon_dump::R`](R) reader structure"]
impl crate::Readable for BEACON_DUMP_SPEC {}
#[doc = "`write(|w| ..)` method takes [`beacon_dump::W`](W) writer structure"]
impl crate::Writable for BEACON_DUMP_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets BEACON_DUMP to value 0"]
impl crate::Resettable for BEACON_DUMP_SPEC {}
