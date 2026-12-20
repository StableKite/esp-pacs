#[doc = "Register `CTRL` reader"]
pub type R = crate::R<CTRL_SPEC>;
#[doc = "Register `CTRL` writer"]
pub type W = crate::W<CTRL_SPEC>;
#[doc = "Field `STOP12` reader - MAC startup control at bit 12"]
pub type STOP12_R = crate::BitReader;
#[doc = "Field `STOP12` writer - MAC startup control at bit 12"]
pub type STOP12_W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `STOP16` reader - MAC startup control at bit 16"]
pub type STOP16_R = crate::FieldReader;
#[doc = "Field `STOP16` writer - MAC startup control at bit 16"]
pub type STOP16_W<'a, REG> = crate::FieldWriter<'a, REG, 8, u8, crate::Safe>;
impl R {
    #[doc = "Bit 12 - MAC startup control at bit 12"]
    #[inline(always)]
    pub fn stop12(&self) -> STOP12_R {
        STOP12_R::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bits 16:23 - MAC startup control at bit 16"]
    #[inline(always)]
    pub fn stop16(&self) -> STOP16_R {
        STOP16_R::new(((self.bits >> 16) & 0xff) as u8)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("CTRL")
            .field("stop12", &self.stop12())
            .field("stop16", &self.stop16())
            .finish()
    }
}
impl W {
    #[doc = "Bit 12 - MAC startup control at bit 12"]
    #[inline(always)]
    pub fn stop12(&mut self) -> STOP12_W<'_, CTRL_SPEC> {
        STOP12_W::new(self, 12)
    }
    #[doc = "Bits 16:23 - MAC startup control at bit 16"]
    #[inline(always)]
    pub fn stop16(&mut self) -> STOP16_W<'_, CTRL_SPEC> {
        STOP16_W::new(self, 16)
    }
}
#[doc = "MAC startup control\n\nYou can [`read`](crate::Reg::read) this register and get [`ctrl::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctrl::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CTRL_SPEC;
impl crate::RegisterSpec for CTRL_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ctrl::R`](R) reader structure"]
impl crate::Readable for CTRL_SPEC {}
#[doc = "`write(|w| ..)` method takes [`ctrl::W`](W) writer structure"]
impl crate::Writable for CTRL_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CTRL to value 0"]
impl crate::Resettable for CTRL_SPEC {}
