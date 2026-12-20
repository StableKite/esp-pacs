#[doc = "Register `COEX_TIMER11` reader"]
pub type R = crate::R<COEX_TIMER11_SPEC>;
#[doc = "Register `COEX_TIMER11` writer"]
pub type W = crate::W<COEX_TIMER11_SPEC>;
#[doc = "Field `DURATION` reader - Request duration"]
pub type DURATION_R = crate::FieldReader<u32>;
#[doc = "Field `DURATION` writer - Request duration"]
pub type DURATION_W<'a, REG> = crate::FieldWriter<'a, REG, 24, u32>;
#[doc = "Field `PTI` reader - Request priority"]
pub type PTI_R = crate::FieldReader;
#[doc = "Field `PTI` writer - Request priority"]
pub type PTI_W<'a, REG> = crate::FieldWriter<'a, REG, 4, u8, crate::Safe>;
#[doc = "Field `FORCE` reader - Force request"]
pub type FORCE_R = crate::BitReader;
#[doc = "Field `FORCE` writer - Force request"]
pub type FORCE_W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `BLUETOOTH` reader - Bluetooth owner"]
pub type BLUETOOTH_R = crate::BitReader;
#[doc = "Field `BLUETOOTH` writer - Bluetooth owner"]
pub type BLUETOOTH_W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ENABLE` reader - Enable request"]
pub type ENABLE_R = crate::BitReader;
#[doc = "Field `ENABLE` writer - Enable request"]
pub type ENABLE_W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:23 - Request duration"]
    #[inline(always)]
    pub fn duration(&self) -> DURATION_R {
        DURATION_R::new(self.bits & 0x00ff_ffff)
    }
    #[doc = "Bits 24:27 - Request priority"]
    #[inline(always)]
    pub fn pti(&self) -> PTI_R {
        PTI_R::new(((self.bits >> 24) & 0x0f) as u8)
    }
    #[doc = "Bit 28 - Force request"]
    #[inline(always)]
    pub fn force(&self) -> FORCE_R {
        FORCE_R::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 30 - Bluetooth owner"]
    #[inline(always)]
    pub fn bluetooth(&self) -> BLUETOOTH_R {
        BLUETOOTH_R::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - Enable request"]
    #[inline(always)]
    pub fn enable(&self) -> ENABLE_R {
        ENABLE_R::new(((self.bits >> 31) & 1) != 0)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("COEX_TIMER11")
            .field("duration", &self.duration())
            .field("pti", &self.pti())
            .field("force", &self.force())
            .field("bluetooth", &self.bluetooth())
            .field("enable", &self.enable())
            .finish()
    }
}
impl W {
    #[doc = "Bits 0:23 - Request duration"]
    #[inline(always)]
    pub fn duration(&mut self) -> DURATION_W<'_, COEX_TIMER11_SPEC> {
        DURATION_W::new(self, 0)
    }
    #[doc = "Bits 24:27 - Request priority"]
    #[inline(always)]
    pub fn pti(&mut self) -> PTI_W<'_, COEX_TIMER11_SPEC> {
        PTI_W::new(self, 24)
    }
    #[doc = "Bit 28 - Force request"]
    #[inline(always)]
    pub fn force(&mut self) -> FORCE_W<'_, COEX_TIMER11_SPEC> {
        FORCE_W::new(self, 28)
    }
    #[doc = "Bit 30 - Bluetooth owner"]
    #[inline(always)]
    pub fn bluetooth(&mut self) -> BLUETOOTH_W<'_, COEX_TIMER11_SPEC> {
        BLUETOOTH_W::new(self, 30)
    }
    #[doc = "Bit 31 - Enable request"]
    #[inline(always)]
    pub fn enable(&mut self) -> ENABLE_W<'_, COEX_TIMER11_SPEC> {
        ENABLE_W::new(self, 31)
    }
}
#[doc = "Coexistence timer 11 control\n\nYou can [`read`](crate::Reg::read) this register and get [`coex_timer11::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`coex_timer11::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct COEX_TIMER11_SPEC;
impl crate::RegisterSpec for COEX_TIMER11_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`coex_timer11::R`](R) reader structure"]
impl crate::Readable for COEX_TIMER11_SPEC {}
#[doc = "`write(|w| ..)` method takes [`coex_timer11::W`](W) writer structure"]
impl crate::Writable for COEX_TIMER11_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets COEX_TIMER11 to value 0"]
impl crate::Resettable for COEX_TIMER11_SPEC {}
