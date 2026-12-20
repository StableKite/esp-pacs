#[doc = "Register `MAC_CLOCK` reader"]
pub type R = crate::R<MAC_CLOCK_SPEC>;
#[doc = "Register `MAC_CLOCK` writer"]
pub type W = crate::W<MAC_CLOCK_SPEC>;
#[doc = "Field `CYCLE` reader - MAC clock configuration at bit 0"]
pub type CYCLE_R = crate::FieldReader<u16>;
#[doc = "Field `CYCLE` writer - MAC clock configuration at bit 0"]
pub type CYCLE_W<'a, REG> = crate::FieldWriter<'a, REG, 12, u16, crate::Safe>;
#[doc = "Field `OPTION30` reader - MAC clock configuration at bit 30"]
pub type OPTION30_R = crate::BitReader;
#[doc = "Field `OPTION30` writer - MAC clock configuration at bit 30"]
pub type OPTION30_W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `OPTION31` reader - MAC clock configuration at bit 31"]
pub type OPTION31_R = crate::BitReader;
#[doc = "Field `OPTION31` writer - MAC clock configuration at bit 31"]
pub type OPTION31_W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:11 - MAC clock configuration at bit 0"]
    #[inline(always)]
    pub fn cycle(&self) -> CYCLE_R {
        CYCLE_R::new((self.bits & 0x0fff) as u16)
    }
    #[doc = "Bit 30 - MAC clock configuration at bit 30"]
    #[inline(always)]
    pub fn option30(&self) -> OPTION30_R {
        OPTION30_R::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - MAC clock configuration at bit 31"]
    #[inline(always)]
    pub fn option31(&self) -> OPTION31_R {
        OPTION31_R::new(((self.bits >> 31) & 1) != 0)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("MAC_CLOCK")
            .field("cycle", &self.cycle())
            .field("option30", &self.option30())
            .field("option31", &self.option31())
            .finish()
    }
}
impl W {
    #[doc = "Bits 0:11 - MAC clock configuration at bit 0"]
    #[inline(always)]
    pub fn cycle(&mut self) -> CYCLE_W<'_, MAC_CLOCK_SPEC> {
        CYCLE_W::new(self, 0)
    }
    #[doc = "Bit 30 - MAC clock configuration at bit 30"]
    #[inline(always)]
    pub fn option30(&mut self) -> OPTION30_W<'_, MAC_CLOCK_SPEC> {
        OPTION30_W::new(self, 30)
    }
    #[doc = "Bit 31 - MAC clock configuration at bit 31"]
    #[inline(always)]
    pub fn option31(&mut self) -> OPTION31_W<'_, MAC_CLOCK_SPEC> {
        OPTION31_W::new(self, 31)
    }
}
#[doc = "MAC clock configuration\n\nYou can [`read`](crate::Reg::read) this register and get [`mac_clock::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`mac_clock::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct MAC_CLOCK_SPEC;
impl crate::RegisterSpec for MAC_CLOCK_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`mac_clock::R`](R) reader structure"]
impl crate::Readable for MAC_CLOCK_SPEC {}
#[doc = "`write(|w| ..)` method takes [`mac_clock::W`](W) writer structure"]
impl crate::Writable for MAC_CLOCK_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets MAC_CLOCK to value 0"]
impl crate::Resettable for MAC_CLOCK_SPEC {}
