#[doc = "Register `CCA_CONFIG` reader"]
pub type R = crate::R<CCA_CONFIG_SPEC>;
#[doc = "Register `CCA_CONFIG` writer"]
pub type W = crate::W<CCA_CONFIG_SPEC>;
#[doc = "Field `THRESHOLD` reader - Receive correction threshold"]
pub type THRESHOLD_R = crate::FieldReader;
#[doc = "Field `THRESHOLD` writer - Receive correction threshold"]
pub type THRESHOLD_W<'a, REG> = crate::FieldWriter<'a, REG, 5, u8, crate::Safe>;
#[doc = "Field `OPTION5` reader - CCA configuration bit 5"]
pub type OPTION5_R = crate::BitReader;
#[doc = "Field `OPTION5` writer - CCA configuration bit 5"]
pub type OPTION5_W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `MODE` reader - CCA configuration bits 11 through 13"]
pub type MODE_R = crate::FieldReader;
#[doc = "Field `MODE` writer - CCA configuration bits 11 through 13"]
pub type MODE_W<'a, REG> = crate::FieldWriter<'a, REG, 3, u8, crate::Safe>;
impl R {
    #[doc = "Bits 0:4 - Receive correction threshold"]
    #[inline(always)]
    pub fn threshold(&self) -> THRESHOLD_R {
        THRESHOLD_R::new((self.bits & 0x1f) as u8)
    }
    #[doc = "Bit 5 - CCA configuration bit 5"]
    #[inline(always)]
    pub fn option5(&self) -> OPTION5_R {
        OPTION5_R::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bits 11:13 - CCA configuration bits 11 through 13"]
    #[inline(always)]
    pub fn mode(&self) -> MODE_R {
        MODE_R::new(((self.bits >> 11) & 7) as u8)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("CCA_CONFIG")
            .field("threshold", &self.threshold())
            .field("option5", &self.option5())
            .field("mode", &self.mode())
            .finish()
    }
}
impl W {
    #[doc = "Bits 0:4 - Receive correction threshold"]
    #[inline(always)]
    pub fn threshold(&mut self) -> THRESHOLD_W<'_, CCA_CONFIG_SPEC> {
        THRESHOLD_W::new(self, 0)
    }
    #[doc = "Bit 5 - CCA configuration bit 5"]
    #[inline(always)]
    pub fn option5(&mut self) -> OPTION5_W<'_, CCA_CONFIG_SPEC> {
        OPTION5_W::new(self, 5)
    }
    #[doc = "Bits 11:13 - CCA configuration bits 11 through 13"]
    #[inline(always)]
    pub fn mode(&mut self) -> MODE_W<'_, CCA_CONFIG_SPEC> {
        MODE_W::new(self, 11)
    }
}
#[doc = "Bluetooth clear channel assessment\n\nYou can [`read`](crate::Reg::read) this register and get [`cca_config::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cca_config::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CCA_CONFIG_SPEC;
impl crate::RegisterSpec for CCA_CONFIG_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cca_config::R`](R) reader structure"]
impl crate::Readable for CCA_CONFIG_SPEC {}
#[doc = "`write(|w| ..)` method takes [`cca_config::W`](W) writer structure"]
impl crate::Writable for CCA_CONFIG_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CCA_CONFIG to value 0"]
impl crate::Resettable for CCA_CONFIG_SPEC {}
