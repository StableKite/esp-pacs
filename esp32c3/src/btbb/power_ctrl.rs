#[doc = "Register `POWER_CTRL` reader"]
pub type R = crate::R<POWER_CTRL_SPEC>;
#[doc = "Register `POWER_CTRL` writer"]
pub type W = crate::W<POWER_CTRL_SPEC>;
#[doc = "Field `MODE` reader - Channel power control"]
pub type MODE_R = crate::FieldReader;
#[doc = "Field `MODE` writer - Channel power control"]
pub type MODE_W<'a, REG> = crate::FieldWriter<'a, REG, 2, u8, crate::Safe>;
impl R {
    #[doc = "Bits 8:9 - Channel power control"]
    #[inline(always)]
    pub fn mode(&self) -> MODE_R {
        MODE_R::new(((self.bits >> 8) & 3) as u8)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("POWER_CTRL")
            .field("mode", &self.mode())
            .finish()
    }
}
impl W {
    #[doc = "Bits 8:9 - Channel power control"]
    #[inline(always)]
    pub fn mode(&mut self) -> MODE_W<'_, POWER_CTRL_SPEC> {
        MODE_W::new(self, 8)
    }
}
#[doc = "Bluetooth channel power sampling\n\nYou can [`read`](crate::Reg::read) this register and get [`power_ctrl::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`power_ctrl::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct POWER_CTRL_SPEC;
impl crate::RegisterSpec for POWER_CTRL_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`power_ctrl::R`](R) reader structure"]
impl crate::Readable for POWER_CTRL_SPEC {}
#[doc = "`write(|w| ..)` method takes [`power_ctrl::W`](W) writer structure"]
impl crate::Writable for POWER_CTRL_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets POWER_CTRL to value 0"]
impl crate::Resettable for POWER_CTRL_SPEC {}
