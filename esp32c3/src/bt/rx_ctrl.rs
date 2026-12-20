#[doc = "Register `RX_CTRL` reader"]
pub type R = crate::R<RX_CTRL_SPEC>;
#[doc = "Register `RX_CTRL` writer"]
pub type W = crate::W<RX_CTRL_SPEC>;
#[doc = "Field `LOW` reader - Low configuration word"]
pub type LOW_R = crate::FieldReader<u16>;
#[doc = "Field `LOW` writer - Low configuration word"]
pub type LOW_W<'a, REG> = crate::FieldWriter<'a, REG, 16, u16, crate::Safe>;
#[doc = "Field `HIGH` reader - High configuration word"]
pub type HIGH_R = crate::FieldReader<u16>;
#[doc = "Field `HIGH` writer - High configuration word"]
pub type HIGH_W<'a, REG> = crate::FieldWriter<'a, REG, 16, u16, crate::Safe>;
impl R {
    #[doc = "Bits 0:15 - Low configuration word"]
    #[inline(always)]
    pub fn low(&self) -> LOW_R {
        LOW_R::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:31 - High configuration word"]
    #[inline(always)]
    pub fn high(&self) -> HIGH_R {
        HIGH_R::new(((self.bits >> 16) & 0xffff) as u16)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("RX_CTRL")
            .field("low", &self.low())
            .field("high", &self.high())
            .finish()
    }
}
impl W {
    #[doc = "Bits 0:15 - Low configuration word"]
    #[inline(always)]
    pub fn low(&mut self) -> LOW_W<'_, RX_CTRL_SPEC> {
        LOW_W::new(self, 0)
    }
    #[doc = "Bits 16:31 - High configuration word"]
    #[inline(always)]
    pub fn high(&mut self) -> HIGH_W<'_, RX_CTRL_SPEC> {
        HIGH_W::new(self, 16)
    }
}
#[doc = "Receive configuration\n\nYou can [`read`](crate::Reg::read) this register and get [`rx_ctrl::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rx_ctrl::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RX_CTRL_SPEC;
impl crate::RegisterSpec for RX_CTRL_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rx_ctrl::R`](R) reader structure"]
impl crate::Readable for RX_CTRL_SPEC {}
#[doc = "`write(|w| ..)` method takes [`rx_ctrl::W`](W) writer structure"]
impl crate::Writable for RX_CTRL_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets RX_CTRL to value 0"]
impl crate::Resettable for RX_CTRL_SPEC {}
