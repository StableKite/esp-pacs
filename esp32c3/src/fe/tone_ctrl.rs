#[doc = "Register `TONE_CTRL` reader"]
pub type R = crate::R<TONE_CTRL_SPEC>;
#[doc = "Register `TONE_CTRL` writer"]
pub type W = crate::W<TONE_CTRL_SPEC>;
#[doc = "Field `ACTIVE` reader - Select the calibration tone generator"]
pub type ACTIVE_R = crate::BitReader;
#[doc = "Field `ACTIVE` writer - Select the calibration tone generator"]
pub type ACTIVE_W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 10 - Select the calibration tone generator"]
    #[inline(always)]
    pub fn active(&self) -> ACTIVE_R {
        ACTIVE_R::new(((self.bits >> 10) & 1) != 0)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("TONE_CTRL")
            .field("active", &self.active())
            .finish()
    }
}
impl W {
    #[doc = "Bit 10 - Select the calibration tone generator"]
    #[inline(always)]
    pub fn active(&mut self) -> ACTIVE_W<'_, TONE_CTRL_SPEC> {
        ACTIVE_W::new(self, 10)
    }
}
#[doc = "Transmit calibration tone control\n\nYou can [`read`](crate::Reg::read) this register and get [`tone_ctrl::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tone_ctrl::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TONE_CTRL_SPEC;
impl crate::RegisterSpec for TONE_CTRL_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`tone_ctrl::R`](R) reader structure"]
impl crate::Readable for TONE_CTRL_SPEC {}
#[doc = "`write(|w| ..)` method takes [`tone_ctrl::W`](W) writer structure"]
impl crate::Writable for TONE_CTRL_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets TONE_CTRL to value 0"]
impl crate::Resettable for TONE_CTRL_SPEC {}
