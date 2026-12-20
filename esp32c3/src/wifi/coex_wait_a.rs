#[doc = "Register `COEX_WAIT_A` reader"]
pub type R = crate::R<COEX_WAIT_A_SPEC>;
#[doc = "Register `COEX_WAIT_A` writer"]
pub type W = crate::W<COEX_WAIT_A_SPEC>;
#[doc = "Field `WAIT` reader - First wait time"]
pub type WAIT_R = crate::FieldReader<u16>;
#[doc = "Field `WAIT` writer - First wait time"]
pub type WAIT_W<'a, REG> = crate::FieldWriter<'a, REG, 16, u16, crate::Safe>;
impl R {
    #[doc = "Bits 16:31 - First wait time"]
    #[inline(always)]
    pub fn wait(&self) -> WAIT_R {
        WAIT_R::new(((self.bits >> 16) & 0xffff) as u16)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("COEX_WAIT_A")
            .field("wait", &self.wait())
            .finish()
    }
}
impl W {
    #[doc = "Bits 16:31 - First wait time"]
    #[inline(always)]
    pub fn wait(&mut self) -> WAIT_W<'_, COEX_WAIT_A_SPEC> {
        WAIT_W::new(self, 16)
    }
}
#[doc = "Coexistence wait timing\n\nYou can [`read`](crate::Reg::read) this register and get [`coex_wait_a::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`coex_wait_a::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct COEX_WAIT_A_SPEC;
impl crate::RegisterSpec for COEX_WAIT_A_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`coex_wait_a::R`](R) reader structure"]
impl crate::Readable for COEX_WAIT_A_SPEC {}
#[doc = "`write(|w| ..)` method takes [`coex_wait_a::W`](W) writer structure"]
impl crate::Writable for COEX_WAIT_A_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets COEX_WAIT_A to value 0"]
impl crate::Resettable for COEX_WAIT_A_SPEC {}
