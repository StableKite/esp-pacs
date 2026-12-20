#[doc = "Register `RX_TIMING` reader"]
pub type R = crate::R<RX_TIMING_SPEC>;
#[doc = "Register `RX_TIMING` writer"]
pub type W = crate::W<RX_TIMING_SPEC>;
#[doc = "Field `OPTION8` reader - MAC timing configuration at bit 8"]
pub type OPTION8_R = crate::BitReader;
#[doc = "Field `OPTION8` writer - MAC timing configuration at bit 8"]
pub type OPTION8_W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `OPTION9` reader - MAC timing configuration at bit 9"]
pub type OPTION9_R = crate::BitReader;
#[doc = "Field `OPTION9` writer - MAC timing configuration at bit 9"]
pub type OPTION9_W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `OPTION13` reader - MAC timing configuration at bit 13"]
pub type OPTION13_R = crate::BitReader;
#[doc = "Field `OPTION13` writer - MAC timing configuration at bit 13"]
pub type OPTION13_W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `OPTION15` reader - MAC timing configuration at bit 15"]
pub type OPTION15_R = crate::BitReader;
#[doc = "Field `OPTION15` writer - MAC timing configuration at bit 15"]
pub type OPTION15_W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `OPTION23` reader - MAC timing configuration at bit 23"]
pub type OPTION23_R = crate::BitReader;
#[doc = "Field `OPTION23` writer - MAC timing configuration at bit 23"]
pub type OPTION23_W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `OPTION28` reader - MAC timing configuration at bit 28"]
pub type OPTION28_R = crate::BitReader;
#[doc = "Field `OPTION28` writer - MAC timing configuration at bit 28"]
pub type OPTION28_W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `OPTION31` reader - MAC timing configuration at bit 31"]
pub type OPTION31_R = crate::BitReader;
#[doc = "Field `OPTION31` writer - MAC timing configuration at bit 31"]
pub type OPTION31_W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 8 - MAC timing configuration at bit 8"]
    #[inline(always)]
    pub fn option8(&self) -> OPTION8_R {
        OPTION8_R::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - MAC timing configuration at bit 9"]
    #[inline(always)]
    pub fn option9(&self) -> OPTION9_R {
        OPTION9_R::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 13 - MAC timing configuration at bit 13"]
    #[inline(always)]
    pub fn option13(&self) -> OPTION13_R {
        OPTION13_R::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 15 - MAC timing configuration at bit 15"]
    #[inline(always)]
    pub fn option15(&self) -> OPTION15_R {
        OPTION15_R::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 23 - MAC timing configuration at bit 23"]
    #[inline(always)]
    pub fn option23(&self) -> OPTION23_R {
        OPTION23_R::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bit 28 - MAC timing configuration at bit 28"]
    #[inline(always)]
    pub fn option28(&self) -> OPTION28_R {
        OPTION28_R::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 31 - MAC timing configuration at bit 31"]
    #[inline(always)]
    pub fn option31(&self) -> OPTION31_R {
        OPTION31_R::new(((self.bits >> 31) & 1) != 0)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("RX_TIMING")
            .field("option8", &self.option8())
            .field("option9", &self.option9())
            .field("option13", &self.option13())
            .field("option15", &self.option15())
            .field("option23", &self.option23())
            .field("option28", &self.option28())
            .field("option31", &self.option31())
            .finish()
    }
}
impl W {
    #[doc = "Bit 8 - MAC timing configuration at bit 8"]
    #[inline(always)]
    pub fn option8(&mut self) -> OPTION8_W<'_, RX_TIMING_SPEC> {
        OPTION8_W::new(self, 8)
    }
    #[doc = "Bit 9 - MAC timing configuration at bit 9"]
    #[inline(always)]
    pub fn option9(&mut self) -> OPTION9_W<'_, RX_TIMING_SPEC> {
        OPTION9_W::new(self, 9)
    }
    #[doc = "Bit 13 - MAC timing configuration at bit 13"]
    #[inline(always)]
    pub fn option13(&mut self) -> OPTION13_W<'_, RX_TIMING_SPEC> {
        OPTION13_W::new(self, 13)
    }
    #[doc = "Bit 15 - MAC timing configuration at bit 15"]
    #[inline(always)]
    pub fn option15(&mut self) -> OPTION15_W<'_, RX_TIMING_SPEC> {
        OPTION15_W::new(self, 15)
    }
    #[doc = "Bit 23 - MAC timing configuration at bit 23"]
    #[inline(always)]
    pub fn option23(&mut self) -> OPTION23_W<'_, RX_TIMING_SPEC> {
        OPTION23_W::new(self, 23)
    }
    #[doc = "Bit 28 - MAC timing configuration at bit 28"]
    #[inline(always)]
    pub fn option28(&mut self) -> OPTION28_W<'_, RX_TIMING_SPEC> {
        OPTION28_W::new(self, 28)
    }
    #[doc = "Bit 31 - MAC timing configuration at bit 31"]
    #[inline(always)]
    pub fn option31(&mut self) -> OPTION31_W<'_, RX_TIMING_SPEC> {
        OPTION31_W::new(self, 31)
    }
}
#[doc = "MAC timing configuration\n\nYou can [`read`](crate::Reg::read) this register and get [`rx_timing::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rx_timing::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RX_TIMING_SPEC;
impl crate::RegisterSpec for RX_TIMING_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rx_timing::R`](R) reader structure"]
impl crate::Readable for RX_TIMING_SPEC {}
#[doc = "`write(|w| ..)` method takes [`rx_timing::W`](W) writer structure"]
impl crate::Writable for RX_TIMING_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets RX_TIMING to value 0"]
impl crate::Resettable for RX_TIMING_SPEC {}
