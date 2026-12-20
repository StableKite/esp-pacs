#[doc = "Register `GAIN_CTRL` reader"]
pub type R = crate::R<GAIN_CTRL_SPEC>;
#[doc = "Register `GAIN_CTRL` writer"]
pub type W = crate::W<GAIN_CTRL_SPEC>;
#[doc = "Field `CONFIG_0` reader - gain ctrl control at bit 0"]
pub type CONFIG_0_R = crate::BitReader;
#[doc = "Field `CONFIG_0` writer - gain ctrl control at bit 0"]
pub type CONFIG_0_W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CONFIG_2` reader - gain ctrl control at bit 2"]
pub type CONFIG_2_R = crate::FieldReader;
#[doc = "Field `CONFIG_2` writer - gain ctrl control at bit 2"]
pub type CONFIG_2_W<'a, REG> = crate::FieldWriter<'a, REG, 7, u8, crate::Safe>;
impl R {
    #[doc = "Bit 0 - gain ctrl control at bit 0"]
    #[inline(always)]
    pub fn config_0(&self) -> CONFIG_0_R {
        CONFIG_0_R::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 2:8 - gain ctrl control at bit 2"]
    #[inline(always)]
    pub fn config_2(&self) -> CONFIG_2_R {
        CONFIG_2_R::new(((self.bits >> 2) & 0x7f) as u8)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("GAIN_CTRL")
            .field("config_0", &self.config_0())
            .field("config_2", &self.config_2())
            .finish()
    }
}
impl W {
    #[doc = "Bit 0 - gain ctrl control at bit 0"]
    #[inline(always)]
    pub fn config_0(&mut self) -> CONFIG_0_W<'_, GAIN_CTRL_SPEC> {
        CONFIG_0_W::new(self, 0)
    }
    #[doc = "Bits 2:8 - gain ctrl control at bit 2"]
    #[inline(always)]
    pub fn config_2(&mut self) -> CONFIG_2_W<'_, GAIN_CTRL_SPEC> {
        CONFIG_2_W::new(self, 2)
    }
}
#[doc = "Receiver gain ctrl\n\nYou can [`read`](crate::Reg::read) this register and get [`gain_ctrl::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gain_ctrl::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct GAIN_CTRL_SPEC;
impl crate::RegisterSpec for GAIN_CTRL_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`gain_ctrl::R`](R) reader structure"]
impl crate::Readable for GAIN_CTRL_SPEC {}
#[doc = "`write(|w| ..)` method takes [`gain_ctrl::W`](W) writer structure"]
impl crate::Writable for GAIN_CTRL_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets GAIN_CTRL to value 0"]
impl crate::Resettable for GAIN_CTRL_SPEC {}
