#[doc = "Register `COEX_LINK` reader"]
pub type R = crate::R<COEX_LINK_SPEC>;
#[doc = "Register `COEX_LINK` writer"]
pub type W = crate::W<COEX_LINK_SPEC>;
#[doc = "Field `PTI` reader - Link priority"]
pub type PTI_R = crate::FieldReader;
#[doc = "Field `PTI` writer - Link priority"]
pub type PTI_W<'a, REG> = crate::FieldWriter<'a, REG, 4, u8, crate::Safe>;
#[doc = "Field `ENABLE` reader - Link priority enable"]
pub type ENABLE_R = crate::BitReader;
#[doc = "Field `ENABLE` writer - Link priority enable"]
pub type ENABLE_W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 4:7 - Link priority"]
    #[inline(always)]
    pub fn pti(&self) -> PTI_R {
        PTI_R::new(((self.bits >> 4) & 0x0f) as u8)
    }
    #[doc = "Bit 8 - Link priority enable"]
    #[inline(always)]
    pub fn enable(&self) -> ENABLE_R {
        ENABLE_R::new(((self.bits >> 8) & 1) != 0)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("COEX_LINK")
            .field("pti", &self.pti())
            .field("enable", &self.enable())
            .finish()
    }
}
impl W {
    #[doc = "Bits 4:7 - Link priority"]
    #[inline(always)]
    pub fn pti(&mut self) -> PTI_W<'_, COEX_LINK_SPEC> {
        PTI_W::new(self, 4)
    }
    #[doc = "Bit 8 - Link priority enable"]
    #[inline(always)]
    pub fn enable(&mut self) -> ENABLE_W<'_, COEX_LINK_SPEC> {
        ENABLE_W::new(self, 8)
    }
}
#[doc = "Link priority configuration\n\nYou can [`read`](crate::Reg::read) this register and get [`coex_link::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`coex_link::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct COEX_LINK_SPEC;
impl crate::RegisterSpec for COEX_LINK_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`coex_link::R`](R) reader structure"]
impl crate::Readable for COEX_LINK_SPEC {}
#[doc = "`write(|w| ..)` method takes [`coex_link::W`](W) writer structure"]
impl crate::Writable for COEX_LINK_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets COEX_LINK to value 0"]
impl crate::Resettable for COEX_LINK_SPEC {}
