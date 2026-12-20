#[doc = "Register `GAIN_HOLD` reader"]
pub type R = crate::R<GAIN_HOLD_SPEC>;
#[doc = "Register `GAIN_HOLD` writer"]
pub type W = crate::W<GAIN_HOLD_SPEC>;
#[doc = "Field `CONFIG_0` reader - gain hold control at bit 0"]
pub type CONFIG_0_R = crate::FieldReader<u16>;
#[doc = "Field `CONFIG_0` writer - gain hold control at bit 0"]
pub type CONFIG_0_W<'a, REG> = crate::FieldWriter<'a, REG, 16, u16, crate::Safe>;
#[doc = "Field `CONFIG_16` reader - gain hold control at bit 16"]
pub type CONFIG_16_R = crate::FieldReader;
#[doc = "Field `CONFIG_16` writer - gain hold control at bit 16"]
pub type CONFIG_16_W<'a, REG> = crate::FieldWriter<'a, REG, 3, u8, crate::Safe>;
#[doc = "Field `CONFIG_26` reader - gain hold control at bit 26"]
pub type CONFIG_26_R = crate::BitReader;
#[doc = "Field `CONFIG_26` writer - gain hold control at bit 26"]
pub type CONFIG_26_W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:15 - gain hold control at bit 0"]
    #[inline(always)]
    pub fn config_0(&self) -> CONFIG_0_R {
        CONFIG_0_R::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:18 - gain hold control at bit 16"]
    #[inline(always)]
    pub fn config_16(&self) -> CONFIG_16_R {
        CONFIG_16_R::new(((self.bits >> 16) & 7) as u8)
    }
    #[doc = "Bit 26 - gain hold control at bit 26"]
    #[inline(always)]
    pub fn config_26(&self) -> CONFIG_26_R {
        CONFIG_26_R::new(((self.bits >> 26) & 1) != 0)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("GAIN_HOLD")
            .field("config_0", &self.config_0())
            .field("config_16", &self.config_16())
            .field("config_26", &self.config_26())
            .finish()
    }
}
impl W {
    #[doc = "Bits 0:15 - gain hold control at bit 0"]
    #[inline(always)]
    pub fn config_0(&mut self) -> CONFIG_0_W<'_, GAIN_HOLD_SPEC> {
        CONFIG_0_W::new(self, 0)
    }
    #[doc = "Bits 16:18 - gain hold control at bit 16"]
    #[inline(always)]
    pub fn config_16(&mut self) -> CONFIG_16_W<'_, GAIN_HOLD_SPEC> {
        CONFIG_16_W::new(self, 16)
    }
    #[doc = "Bit 26 - gain hold control at bit 26"]
    #[inline(always)]
    pub fn config_26(&mut self) -> CONFIG_26_W<'_, GAIN_HOLD_SPEC> {
        CONFIG_26_W::new(self, 26)
    }
}
#[doc = "Receiver gain hold\n\nYou can [`read`](crate::Reg::read) this register and get [`gain_hold::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gain_hold::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct GAIN_HOLD_SPEC;
impl crate::RegisterSpec for GAIN_HOLD_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`gain_hold::R`](R) reader structure"]
impl crate::Readable for GAIN_HOLD_SPEC {}
#[doc = "`write(|w| ..)` method takes [`gain_hold::W`](W) writer structure"]
impl crate::Writable for GAIN_HOLD_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets GAIN_HOLD to value 0"]
impl crate::Resettable for GAIN_HOLD_SPEC {}
