#[doc = "Register `LINK_CTRL` reader"]
pub type R = crate::R<LINK_CTRL_SPEC>;
#[doc = "Register `LINK_CTRL` writer"]
pub type W = crate::W<LINK_CTRL_SPEC>;
#[doc = "Field `LINK_DELAY` reader - Link layer delay setting"]
pub type LINK_DELAY_R = crate::FieldReader;
#[doc = "Field `LINK_DELAY` writer - Link layer delay setting"]
pub type LINK_DELAY_W<'a, REG> = crate::FieldWriter<'a, REG, 8, u8, crate::Safe>;
#[doc = "Field `ENABLE` reader - Enable the link layer"]
pub type ENABLE_R = crate::BitReader;
#[doc = "Field `ENABLE` writer - Enable the link layer"]
pub type ENABLE_W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `LINK_MODE` reader - Link layer mode bits"]
pub type LINK_MODE_R = crate::FieldReader;
#[doc = "Field `LINK_MODE` writer - Link layer mode bits"]
pub type LINK_MODE_W<'a, REG> = crate::FieldWriter<'a, REG, 2, u8, crate::Safe>;
#[doc = "Field `LINK_OPTION` reader - Link layer control option"]
pub type LINK_OPTION_R = crate::BitReader;
#[doc = "Field `LINK_OPTION` writer - Link layer control option"]
pub type LINK_OPTION_W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `SCAN_ABORT` reader - Request termination of the current scan"]
pub type SCAN_ABORT_R = crate::BitReader;
#[doc = "Field `SCAN_ABORT` writer - Request termination of the current scan"]
pub type SCAN_ABORT_W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `SOFT_RESET` reader - Reset link layer, cleared by hardware"]
pub type SOFT_RESET_R = crate::BitReader;
#[doc = "Field `SOFT_RESET` writer - Reset link layer, cleared by hardware"]
pub type SOFT_RESET_W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:7 - Link layer delay setting"]
    #[inline(always)]
    pub fn link_delay(&self) -> LINK_DELAY_R {
        LINK_DELAY_R::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bit 8 - Enable the link layer"]
    #[inline(always)]
    pub fn enable(&self) -> ENABLE_R {
        ENABLE_R::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bits 9:10 - Link layer mode bits"]
    #[inline(always)]
    pub fn link_mode(&self) -> LINK_MODE_R {
        LINK_MODE_R::new(((self.bits >> 9) & 3) as u8)
    }
    #[doc = "Bit 20 - Link layer control option"]
    #[inline(always)]
    pub fn link_option(&self) -> LINK_OPTION_R {
        LINK_OPTION_R::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 24 - Request termination of the current scan"]
    #[inline(always)]
    pub fn scan_abort(&self) -> SCAN_ABORT_R {
        SCAN_ABORT_R::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 31 - Reset link layer, cleared by hardware"]
    #[inline(always)]
    pub fn soft_reset(&self) -> SOFT_RESET_R {
        SOFT_RESET_R::new(((self.bits >> 31) & 1) != 0)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("LINK_CTRL")
            .field("link_delay", &self.link_delay())
            .field("enable", &self.enable())
            .field("link_mode", &self.link_mode())
            .field("link_option", &self.link_option())
            .field("scan_abort", &self.scan_abort())
            .field("soft_reset", &self.soft_reset())
            .finish()
    }
}
impl W {
    #[doc = "Bits 0:7 - Link layer delay setting"]
    #[inline(always)]
    pub fn link_delay(&mut self) -> LINK_DELAY_W<'_, LINK_CTRL_SPEC> {
        LINK_DELAY_W::new(self, 0)
    }
    #[doc = "Bit 8 - Enable the link layer"]
    #[inline(always)]
    pub fn enable(&mut self) -> ENABLE_W<'_, LINK_CTRL_SPEC> {
        ENABLE_W::new(self, 8)
    }
    #[doc = "Bits 9:10 - Link layer mode bits"]
    #[inline(always)]
    pub fn link_mode(&mut self) -> LINK_MODE_W<'_, LINK_CTRL_SPEC> {
        LINK_MODE_W::new(self, 9)
    }
    #[doc = "Bit 20 - Link layer control option"]
    #[inline(always)]
    pub fn link_option(&mut self) -> LINK_OPTION_W<'_, LINK_CTRL_SPEC> {
        LINK_OPTION_W::new(self, 20)
    }
    #[doc = "Bit 24 - Request termination of the current scan"]
    #[inline(always)]
    pub fn scan_abort(&mut self) -> SCAN_ABORT_W<'_, LINK_CTRL_SPEC> {
        SCAN_ABORT_W::new(self, 24)
    }
    #[doc = "Bit 31 - Reset link layer, cleared by hardware"]
    #[inline(always)]
    pub fn soft_reset(&mut self) -> SOFT_RESET_W<'_, LINK_CTRL_SPEC> {
        SOFT_RESET_W::new(self, 31)
    }
}
#[doc = "Bluetooth link layer control\n\nYou can [`read`](crate::Reg::read) this register and get [`link_ctrl::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`link_ctrl::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct LINK_CTRL_SPEC;
impl crate::RegisterSpec for LINK_CTRL_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`link_ctrl::R`](R) reader structure"]
impl crate::Readable for LINK_CTRL_SPEC {}
#[doc = "`write(|w| ..)` method takes [`link_ctrl::W`](W) writer structure"]
impl crate::Writable for LINK_CTRL_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets LINK_CTRL to value 0"]
impl crate::Resettable for LINK_CTRL_SPEC {}
