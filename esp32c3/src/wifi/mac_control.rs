#[doc = "Register `MAC_CONTROL` reader"]
pub type R = crate::R<MAC_CONTROL_SPEC>;
#[doc = "Register `MAC_CONTROL` writer"]
pub type W = crate::W<MAC_CONTROL_SPEC>;
#[doc = "Field `STOP` reader - MAC enable control at bit 4"]
pub type STOP_R = crate::FieldReader;
#[doc = "Field `STOP` writer - MAC enable control at bit 4"]
pub type STOP_W<'a, REG> = crate::FieldWriter<'a, REG, 4, u8, crate::Safe>;
impl R {
    #[doc = "Bits 4:7 - MAC enable control at bit 4"]
    #[inline(always)]
    pub fn stop(&self) -> STOP_R {
        STOP_R::new(((self.bits >> 4) & 0x0f) as u8)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("MAC_CONTROL")
            .field("stop", &self.stop())
            .finish()
    }
}
impl W {
    #[doc = "Bits 4:7 - MAC enable control at bit 4"]
    #[inline(always)]
    pub fn stop(&mut self) -> STOP_W<'_, MAC_CONTROL_SPEC> {
        STOP_W::new(self, 4)
    }
}
#[doc = "MAC enable control\n\nYou can [`read`](crate::Reg::read) this register and get [`mac_control::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`mac_control::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct MAC_CONTROL_SPEC;
impl crate::RegisterSpec for MAC_CONTROL_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`mac_control::R`](R) reader structure"]
impl crate::Readable for MAC_CONTROL_SPEC {}
#[doc = "`write(|w| ..)` method takes [`mac_control::W`](W) writer structure"]
impl crate::Writable for MAC_CONTROL_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets MAC_CONTROL to value 0"]
impl crate::Resettable for MAC_CONTROL_SPEC {}
