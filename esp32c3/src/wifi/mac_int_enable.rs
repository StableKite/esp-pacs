#[doc = "Register `MAC_INT_ENABLE` reader"]
pub type R = crate::R<MAC_INT_ENABLE_SPEC>;
#[doc = "Register `MAC_INT_ENABLE` writer"]
pub type W = crate::W<MAC_INT_ENABLE_SPEC>;
#[doc = "Field `EVENT5` reader - MAC interrupt enable at bit 5"]
pub type EVENT5_R = crate::BitReader;
#[doc = "Field `EVENT5` writer - MAC interrupt enable at bit 5"]
pub type EVENT5_W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `EVENT14` reader - MAC interrupt enable at bit 14"]
pub type EVENT14_R = crate::BitReader;
#[doc = "Field `EVENT14` writer - MAC interrupt enable at bit 14"]
pub type EVENT14_W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `EVENT15` reader - MAC interrupt enable at bit 15"]
pub type EVENT15_R = crate::BitReader;
#[doc = "Field `EVENT15` writer - MAC interrupt enable at bit 15"]
pub type EVENT15_W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `EVENT21` reader - MAC interrupt enable at bit 21"]
pub type EVENT21_R = crate::BitReader;
#[doc = "Field `EVENT21` writer - MAC interrupt enable at bit 21"]
pub type EVENT21_W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `EVENT24` reader - MAC interrupt enable at bit 24"]
pub type EVENT24_R = crate::BitReader;
#[doc = "Field `EVENT24` writer - MAC interrupt enable at bit 24"]
pub type EVENT24_W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 5 - MAC interrupt enable at bit 5"]
    #[inline(always)]
    pub fn event5(&self) -> EVENT5_R {
        EVENT5_R::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 14 - MAC interrupt enable at bit 14"]
    #[inline(always)]
    pub fn event14(&self) -> EVENT14_R {
        EVENT14_R::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - MAC interrupt enable at bit 15"]
    #[inline(always)]
    pub fn event15(&self) -> EVENT15_R {
        EVENT15_R::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 21 - MAC interrupt enable at bit 21"]
    #[inline(always)]
    pub fn event21(&self) -> EVENT21_R {
        EVENT21_R::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 24 - MAC interrupt enable at bit 24"]
    #[inline(always)]
    pub fn event24(&self) -> EVENT24_R {
        EVENT24_R::new(((self.bits >> 24) & 1) != 0)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("MAC_INT_ENABLE")
            .field("event5", &self.event5())
            .field("event14", &self.event14())
            .field("event15", &self.event15())
            .field("event21", &self.event21())
            .field("event24", &self.event24())
            .finish()
    }
}
impl W {
    #[doc = "Bit 5 - MAC interrupt enable at bit 5"]
    #[inline(always)]
    pub fn event5(&mut self) -> EVENT5_W<'_, MAC_INT_ENABLE_SPEC> {
        EVENT5_W::new(self, 5)
    }
    #[doc = "Bit 14 - MAC interrupt enable at bit 14"]
    #[inline(always)]
    pub fn event14(&mut self) -> EVENT14_W<'_, MAC_INT_ENABLE_SPEC> {
        EVENT14_W::new(self, 14)
    }
    #[doc = "Bit 15 - MAC interrupt enable at bit 15"]
    #[inline(always)]
    pub fn event15(&mut self) -> EVENT15_W<'_, MAC_INT_ENABLE_SPEC> {
        EVENT15_W::new(self, 15)
    }
    #[doc = "Bit 21 - MAC interrupt enable at bit 21"]
    #[inline(always)]
    pub fn event21(&mut self) -> EVENT21_W<'_, MAC_INT_ENABLE_SPEC> {
        EVENT21_W::new(self, 21)
    }
    #[doc = "Bit 24 - MAC interrupt enable at bit 24"]
    #[inline(always)]
    pub fn event24(&mut self) -> EVENT24_W<'_, MAC_INT_ENABLE_SPEC> {
        EVENT24_W::new(self, 24)
    }
}
#[doc = "MAC interrupt enable\n\nYou can [`read`](crate::Reg::read) this register and get [`mac_int_enable::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`mac_int_enable::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct MAC_INT_ENABLE_SPEC;
impl crate::RegisterSpec for MAC_INT_ENABLE_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`mac_int_enable::R`](R) reader structure"]
impl crate::Readable for MAC_INT_ENABLE_SPEC {}
#[doc = "`write(|w| ..)` method takes [`mac_int_enable::W`](W) writer structure"]
impl crate::Writable for MAC_INT_ENABLE_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets MAC_INT_ENABLE to value 0"]
impl crate::Resettable for MAC_INT_ENABLE_SPEC {}
