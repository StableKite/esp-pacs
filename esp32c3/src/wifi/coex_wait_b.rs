#[doc = "Register `COEX_WAIT_B` reader"]
pub type R = crate::R<COEX_WAIT_B_SPEC>;
#[doc = "Register `COEX_WAIT_B` writer"]
pub type W = crate::W<COEX_WAIT_B_SPEC>;
#[doc = "Field `WINDOW` reader - Timing window"]
pub type WINDOW_R = crate::FieldReader<u16>;
#[doc = "Field `WINDOW` writer - Timing window"]
pub type WINDOW_W<'a, REG> = crate::FieldWriter<'a, REG, 16, u16, crate::Safe>;
#[doc = "Field `WAIT` reader - Second wait time"]
pub type WAIT_R = crate::FieldReader<u16>;
#[doc = "Field `WAIT` writer - Second wait time"]
pub type WAIT_W<'a, REG> = crate::FieldWriter<'a, REG, 16, u16, crate::Safe>;
impl R {
    #[doc = "Bits 0:15 - Timing window"]
    #[inline(always)]
    pub fn window(&self) -> WINDOW_R {
        WINDOW_R::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:31 - Second wait time"]
    #[inline(always)]
    pub fn wait(&self) -> WAIT_R {
        WAIT_R::new(((self.bits >> 16) & 0xffff) as u16)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("COEX_WAIT_B")
            .field("window", &self.window())
            .field("wait", &self.wait())
            .finish()
    }
}
impl W {
    #[doc = "Bits 0:15 - Timing window"]
    #[inline(always)]
    pub fn window(&mut self) -> WINDOW_W<'_, COEX_WAIT_B_SPEC> {
        WINDOW_W::new(self, 0)
    }
    #[doc = "Bits 16:31 - Second wait time"]
    #[inline(always)]
    pub fn wait(&mut self) -> WAIT_W<'_, COEX_WAIT_B_SPEC> {
        WAIT_W::new(self, 16)
    }
}
#[doc = "Coexistence wait timing and window\n\nYou can [`read`](crate::Reg::read) this register and get [`coex_wait_b::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`coex_wait_b::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct COEX_WAIT_B_SPEC;
impl crate::RegisterSpec for COEX_WAIT_B_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`coex_wait_b::R`](R) reader structure"]
impl crate::Readable for COEX_WAIT_B_SPEC {}
#[doc = "`write(|w| ..)` method takes [`coex_wait_b::W`](W) writer structure"]
impl crate::Writable for COEX_WAIT_B_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets COEX_WAIT_B to value 0"]
impl crate::Resettable for COEX_WAIT_B_SPEC {}
