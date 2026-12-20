#[doc = "Register `IQ_CTRL` reader"]
pub type R = crate::R<IQ_CTRL_SPEC>;
#[doc = "Register `IQ_CTRL` writer"]
pub type W = crate::W<IQ_CTRL_SPEC>;
#[doc = "Field `ENABLE` reader - Enable acquisition"]
pub type ENABLE_R = crate::BitReader;
#[doc = "Field `ENABLE` writer - Enable acquisition"]
pub type ENABLE_W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `START` reader - Start acquisition"]
pub type START_R = crate::BitReader;
#[doc = "Field `START` writer - Start acquisition"]
pub type START_W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `WINDOW` reader - Sample count minus one"]
pub type WINDOW_R = crate::FieldReader<u16>;
#[doc = "Field `WINDOW` writer - Sample count minus one"]
pub type WINDOW_W<'a, REG> = crate::FieldWriter<'a, REG, 15, u16, crate::Safe>;
#[doc = "Field `MODE` reader - Estimator configuration"]
pub type MODE_R = crate::FieldReader;
#[doc = "Field `MODE` writer - Estimator configuration"]
pub type MODE_W<'a, REG> = crate::FieldWriter<'a, REG, 2, u8, crate::Safe>;
impl R {
    #[doc = "Bit 0 - Enable acquisition"]
    #[inline(always)]
    pub fn enable(&self) -> ENABLE_R {
        ENABLE_R::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Start acquisition"]
    #[inline(always)]
    pub fn start(&self) -> START_R {
        START_R::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:16 - Sample count minus one"]
    #[inline(always)]
    pub fn window(&self) -> WINDOW_R {
        WINDOW_R::new(((self.bits >> 2) & 0x7fff) as u16)
    }
    #[doc = "Bits 19:20 - Estimator configuration"]
    #[inline(always)]
    pub fn mode(&self) -> MODE_R {
        MODE_R::new(((self.bits >> 19) & 3) as u8)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("IQ_CTRL")
            .field("enable", &self.enable())
            .field("start", &self.start())
            .field("window", &self.window())
            .field("mode", &self.mode())
            .finish()
    }
}
impl W {
    #[doc = "Bit 0 - Enable acquisition"]
    #[inline(always)]
    pub fn enable(&mut self) -> ENABLE_W<'_, IQ_CTRL_SPEC> {
        ENABLE_W::new(self, 0)
    }
    #[doc = "Bit 1 - Start acquisition"]
    #[inline(always)]
    pub fn start(&mut self) -> START_W<'_, IQ_CTRL_SPEC> {
        START_W::new(self, 1)
    }
    #[doc = "Bits 2:16 - Sample count minus one"]
    #[inline(always)]
    pub fn window(&mut self) -> WINDOW_W<'_, IQ_CTRL_SPEC> {
        WINDOW_W::new(self, 2)
    }
    #[doc = "Bits 19:20 - Estimator configuration"]
    #[inline(always)]
    pub fn mode(&mut self) -> MODE_W<'_, IQ_CTRL_SPEC> {
        MODE_W::new(self, 19)
    }
}
#[doc = "IQ estimator acquisition\n\nYou can [`read`](crate::Reg::read) this register and get [`iq_ctrl::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`iq_ctrl::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct IQ_CTRL_SPEC;
impl crate::RegisterSpec for IQ_CTRL_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`iq_ctrl::R`](R) reader structure"]
impl crate::Readable for IQ_CTRL_SPEC {}
#[doc = "`write(|w| ..)` method takes [`iq_ctrl::W`](W) writer structure"]
impl crate::Writable for IQ_CTRL_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets IQ_CTRL to value 0"]
impl crate::Resettable for IQ_CTRL_SPEC {}
