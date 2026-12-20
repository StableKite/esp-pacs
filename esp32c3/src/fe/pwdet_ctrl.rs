#[doc = "Register `PWDET_CTRL` reader"]
pub type R = crate::R<PWDET_CTRL_SPEC>;
#[doc = "Register `PWDET_CTRL` writer"]
pub type W = crate::W<PWDET_CTRL_SPEC>;
#[doc = "Field `PWDET_EN` reader - Enable the power detector path"]
pub type PWDET_EN_R = crate::BitReader;
#[doc = "Field `PWDET_EN` writer - Enable the power detector path"]
pub type PWDET_EN_W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 7 - Enable the power detector path"]
    #[inline(always)]
    pub fn pwdet_en(&self) -> PWDET_EN_R {
        PWDET_EN_R::new(((self.bits >> 7) & 1) != 0)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("PWDET_CTRL")
            .field("pwdet_en", &self.pwdet_en())
            .finish()
    }
}
impl W {
    #[doc = "Bit 7 - Enable the power detector path"]
    #[inline(always)]
    pub fn pwdet_en(&mut self) -> PWDET_EN_W<'_, PWDET_CTRL_SPEC> {
        PWDET_EN_W::new(self, 7)
    }
}
#[doc = "Power detector control\n\nYou can [`read`](crate::Reg::read) this register and get [`pwdet_ctrl::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pwdet_ctrl::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct PWDET_CTRL_SPEC;
impl crate::RegisterSpec for PWDET_CTRL_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`pwdet_ctrl::R`](R) reader structure"]
impl crate::Readable for PWDET_CTRL_SPEC {}
#[doc = "`write(|w| ..)` method takes [`pwdet_ctrl::W`](W) writer structure"]
impl crate::Writable for PWDET_CTRL_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets PWDET_CTRL to value 0"]
impl crate::Resettable for PWDET_CTRL_SPEC {}
