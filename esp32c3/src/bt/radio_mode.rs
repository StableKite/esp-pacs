#[doc = "Register `RADIO_MODE` reader"]
pub type R = crate::R<RADIO_MODE_SPEC>;
#[doc = "Register `RADIO_MODE` writer"]
pub type W = crate::W<RADIO_MODE_SPEC>;
#[doc = "Field `OPTION5` reader - Radio mode bit 5"]
pub type OPTION5_R = crate::BitReader;
#[doc = "Field `OPTION5` writer - Radio mode bit 5"]
pub type OPTION5_W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `OPTION12` reader - Radio mode bit 12"]
pub type OPTION12_R = crate::BitReader;
#[doc = "Field `OPTION12` writer - Radio mode bit 12"]
pub type OPTION12_W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `OPTION13` reader - Radio mode bit 13"]
pub type OPTION13_R = crate::BitReader;
#[doc = "Field `OPTION13` writer - Radio mode bit 13"]
pub type OPTION13_W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 5 - Radio mode bit 5"]
    #[inline(always)]
    pub fn option5(&self) -> OPTION5_R {
        OPTION5_R::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 12 - Radio mode bit 12"]
    #[inline(always)]
    pub fn option12(&self) -> OPTION12_R {
        OPTION12_R::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - Radio mode bit 13"]
    #[inline(always)]
    pub fn option13(&self) -> OPTION13_R {
        OPTION13_R::new(((self.bits >> 13) & 1) != 0)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("RADIO_MODE")
            .field("option5", &self.option5())
            .field("option12", &self.option12())
            .field("option13", &self.option13())
            .finish()
    }
}
impl W {
    #[doc = "Bit 5 - Radio mode bit 5"]
    #[inline(always)]
    pub fn option5(&mut self) -> OPTION5_W<'_, RADIO_MODE_SPEC> {
        OPTION5_W::new(self, 5)
    }
    #[doc = "Bit 12 - Radio mode bit 12"]
    #[inline(always)]
    pub fn option12(&mut self) -> OPTION12_W<'_, RADIO_MODE_SPEC> {
        OPTION12_W::new(self, 12)
    }
    #[doc = "Bit 13 - Radio mode bit 13"]
    #[inline(always)]
    pub fn option13(&mut self) -> OPTION13_W<'_, RADIO_MODE_SPEC> {
        OPTION13_W::new(self, 13)
    }
}
#[doc = "Radio interface configuration\n\nYou can [`read`](crate::Reg::read) this register and get [`radio_mode::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`radio_mode::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RADIO_MODE_SPEC;
impl crate::RegisterSpec for RADIO_MODE_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`radio_mode::R`](R) reader structure"]
impl crate::Readable for RADIO_MODE_SPEC {}
#[doc = "`write(|w| ..)` method takes [`radio_mode::W`](W) writer structure"]
impl crate::Writable for RADIO_MODE_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets RADIO_MODE to value 0"]
impl crate::Resettable for RADIO_MODE_SPEC {}
