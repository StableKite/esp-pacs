#[doc = "Register `RX_OPTIONS` reader"]
pub type R = crate::R<RX_OPTIONS_SPEC>;
#[doc = "Register `RX_OPTIONS` writer"]
pub type W = crate::W<RX_OPTIONS_SPEC>;
#[doc = "Field `OPTION0` reader - Receive configuration at bit 0"]
pub type OPTION0_R = crate::FieldReader;
#[doc = "Field `OPTION0` writer - Receive configuration at bit 0"]
pub type OPTION0_W<'a, REG> = crate::FieldWriter<'a, REG, 8, u8, crate::Safe>;
#[doc = "Field `OPTION8` reader - Receive configuration at bit 8"]
pub type OPTION8_R = crate::FieldReader;
#[doc = "Field `OPTION8` writer - Receive configuration at bit 8"]
pub type OPTION8_W<'a, REG> = crate::FieldWriter<'a, REG, 8, u8, crate::Safe>;
#[doc = "Field `OPTION20` reader - Receive configuration at bit 20"]
pub type OPTION20_R = crate::BitReader;
#[doc = "Field `OPTION20` writer - Receive configuration at bit 20"]
pub type OPTION20_W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `OPTION27` reader - Receive configuration at bit 27"]
pub type OPTION27_R = crate::BitReader;
#[doc = "Field `OPTION27` writer - Receive configuration at bit 27"]
pub type OPTION27_W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:7 - Receive configuration at bit 0"]
    #[inline(always)]
    pub fn option0(&self) -> OPTION0_R {
        OPTION0_R::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15 - Receive configuration at bit 8"]
    #[inline(always)]
    pub fn option8(&self) -> OPTION8_R {
        OPTION8_R::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bit 20 - Receive configuration at bit 20"]
    #[inline(always)]
    pub fn option20(&self) -> OPTION20_R {
        OPTION20_R::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 27 - Receive configuration at bit 27"]
    #[inline(always)]
    pub fn option27(&self) -> OPTION27_R {
        OPTION27_R::new(((self.bits >> 27) & 1) != 0)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("RX_OPTIONS")
            .field("option0", &self.option0())
            .field("option8", &self.option8())
            .field("option20", &self.option20())
            .field("option27", &self.option27())
            .finish()
    }
}
impl W {
    #[doc = "Bits 0:7 - Receive configuration at bit 0"]
    #[inline(always)]
    pub fn option0(&mut self) -> OPTION0_W<'_, RX_OPTIONS_SPEC> {
        OPTION0_W::new(self, 0)
    }
    #[doc = "Bits 8:15 - Receive configuration at bit 8"]
    #[inline(always)]
    pub fn option8(&mut self) -> OPTION8_W<'_, RX_OPTIONS_SPEC> {
        OPTION8_W::new(self, 8)
    }
    #[doc = "Bit 20 - Receive configuration at bit 20"]
    #[inline(always)]
    pub fn option20(&mut self) -> OPTION20_W<'_, RX_OPTIONS_SPEC> {
        OPTION20_W::new(self, 20)
    }
    #[doc = "Bit 27 - Receive configuration at bit 27"]
    #[inline(always)]
    pub fn option27(&mut self) -> OPTION27_W<'_, RX_OPTIONS_SPEC> {
        OPTION27_W::new(self, 27)
    }
}
#[doc = "Receive configuration\n\nYou can [`read`](crate::Reg::read) this register and get [`rx_options::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rx_options::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RX_OPTIONS_SPEC;
impl crate::RegisterSpec for RX_OPTIONS_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rx_options::R`](R) reader structure"]
impl crate::Readable for RX_OPTIONS_SPEC {}
#[doc = "`write(|w| ..)` method takes [`rx_options::W`](W) writer structure"]
impl crate::Writable for RX_OPTIONS_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets RX_OPTIONS to value 0"]
impl crate::Resettable for RX_OPTIONS_SPEC {}
