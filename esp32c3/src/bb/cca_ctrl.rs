#[doc = "Register `CCA_CTRL` reader"]
pub type R = crate::R<CCA_CTRL_SPEC>;
#[doc = "Register `CCA_CTRL` writer"]
pub type W = crate::W<CCA_CTRL_SPEC>;
#[doc = "Field `WINDOW` reader - Channel assessment interval"]
pub type WINDOW_R = crate::FieldReader<u32>;
#[doc = "Field `WINDOW` writer - Channel assessment interval"]
pub type WINDOW_W<'a, REG> = crate::FieldWriter<'a, REG, 27, u32, crate::Safe>;
#[doc = "Field `ARM` reader - Channel assessment request at bit 27"]
pub type ARM_R = crate::BitReader;
#[doc = "Field `ARM` writer - Channel assessment request at bit 27"]
pub type ARM_W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ENABLE` reader - Channel assessment request at bit 28"]
pub type ENABLE_R = crate::BitReader;
#[doc = "Field `ENABLE` writer - Channel assessment request at bit 28"]
pub type ENABLE_W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:26 - Channel assessment interval"]
    #[inline(always)]
    pub fn window(&self) -> WINDOW_R {
        WINDOW_R::new(self.bits & 0x07ff_ffff)
    }
    #[doc = "Bit 27 - Channel assessment request at bit 27"]
    #[inline(always)]
    pub fn arm(&self) -> ARM_R {
        ARM_R::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 28 - Channel assessment request at bit 28"]
    #[inline(always)]
    pub fn enable(&self) -> ENABLE_R {
        ENABLE_R::new(((self.bits >> 28) & 1) != 0)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("CCA_CTRL")
            .field("window", &self.window())
            .field("arm", &self.arm())
            .field("enable", &self.enable())
            .finish()
    }
}
impl W {
    #[doc = "Bits 0:26 - Channel assessment interval"]
    #[inline(always)]
    pub fn window(&mut self) -> WINDOW_W<'_, CCA_CTRL_SPEC> {
        WINDOW_W::new(self, 0)
    }
    #[doc = "Bit 27 - Channel assessment request at bit 27"]
    #[inline(always)]
    pub fn arm(&mut self) -> ARM_W<'_, CCA_CTRL_SPEC> {
        ARM_W::new(self, 27)
    }
    #[doc = "Bit 28 - Channel assessment request at bit 28"]
    #[inline(always)]
    pub fn enable(&mut self) -> ENABLE_W<'_, CCA_CTRL_SPEC> {
        ENABLE_W::new(self, 28)
    }
}
#[doc = "Channel assessment control\n\nYou can [`read`](crate::Reg::read) this register and get [`cca_ctrl::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cca_ctrl::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CCA_CTRL_SPEC;
impl crate::RegisterSpec for CCA_CTRL_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cca_ctrl::R`](R) reader structure"]
impl crate::Readable for CCA_CTRL_SPEC {}
#[doc = "`write(|w| ..)` method takes [`cca_ctrl::W`](W) writer structure"]
impl crate::Writable for CCA_CTRL_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CCA_CTRL to value 0"]
impl crate::Resettable for CCA_CTRL_SPEC {}
