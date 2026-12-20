#[doc = "Register `RF_INIT` reader"]
pub type R = crate::R<RF_INIT_SPEC>;
#[doc = "Register `RF_INIT` writer"]
pub type W = crate::W<RF_INIT_SPEC>;
#[doc = "Field `INIT` reader - RF initialization signal"]
pub type INIT_R = crate::BitReader;
#[doc = "Field `INIT` writer - RF initialization signal"]
pub type INIT_W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 17 - RF initialization signal"]
    #[inline(always)]
    pub fn init(&self) -> INIT_R {
        INIT_R::new(((self.bits >> 17) & 1) != 0)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("RF_INIT")
            .field("init", &self.init())
            .finish()
    }
}
impl W {
    #[doc = "Bit 17 - RF initialization signal"]
    #[inline(always)]
    pub fn init(&mut self) -> INIT_W<'_, RF_INIT_SPEC> {
        INIT_W::new(self, 17)
    }
}
#[doc = "Analog RF initialization\n\nYou can [`read`](crate::Reg::read) this register and get [`rf_init::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rf_init::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RF_INIT_SPEC;
impl crate::RegisterSpec for RF_INIT_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rf_init::R`](R) reader structure"]
impl crate::Readable for RF_INIT_SPEC {}
#[doc = "`write(|w| ..)` method takes [`rf_init::W`](W) writer structure"]
impl crate::Writable for RF_INIT_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets RF_INIT to value 0"]
impl crate::Resettable for RF_INIT_SPEC {}
