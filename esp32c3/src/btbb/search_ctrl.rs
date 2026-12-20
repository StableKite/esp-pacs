#[doc = "Register `SEARCH_CTRL` reader"]
pub type R = crate::R<SEARCH_CTRL_SPEC>;
#[doc = "Register `SEARCH_CTRL` writer"]
pub type W = crate::W<SEARCH_CTRL_SPEC>;
#[doc = "Field `CONFIG_18` reader - search ctrl control at bit 18"]
pub type CONFIG_18_R = crate::BitReader;
#[doc = "Field `CONFIG_18` writer - search ctrl control at bit 18"]
pub type CONFIG_18_W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CONFIG_28` reader - search ctrl control at bit 28"]
pub type CONFIG_28_R = crate::FieldReader;
#[doc = "Field `CONFIG_28` writer - search ctrl control at bit 28"]
pub type CONFIG_28_W<'a, REG> = crate::FieldWriter<'a, REG, 2, u8, crate::Safe>;
impl R {
    #[doc = "Bit 18 - search ctrl control at bit 18"]
    #[inline(always)]
    pub fn config_18(&self) -> CONFIG_18_R {
        CONFIG_18_R::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bits 28:29 - search ctrl control at bit 28"]
    #[inline(always)]
    pub fn config_28(&self) -> CONFIG_28_R {
        CONFIG_28_R::new(((self.bits >> 28) & 3) as u8)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("SEARCH_CTRL")
            .field("config_18", &self.config_18())
            .field("config_28", &self.config_28())
            .finish()
    }
}
impl W {
    #[doc = "Bit 18 - search ctrl control at bit 18"]
    #[inline(always)]
    pub fn config_18(&mut self) -> CONFIG_18_W<'_, SEARCH_CTRL_SPEC> {
        CONFIG_18_W::new(self, 18)
    }
    #[doc = "Bits 28:29 - search ctrl control at bit 28"]
    #[inline(always)]
    pub fn config_28(&mut self) -> CONFIG_28_W<'_, SEARCH_CTRL_SPEC> {
        CONFIG_28_W::new(self, 28)
    }
}
#[doc = "Receiver search ctrl\n\nYou can [`read`](crate::Reg::read) this register and get [`search_ctrl::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`search_ctrl::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct SEARCH_CTRL_SPEC;
impl crate::RegisterSpec for SEARCH_CTRL_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`search_ctrl::R`](R) reader structure"]
impl crate::Readable for SEARCH_CTRL_SPEC {}
#[doc = "`write(|w| ..)` method takes [`search_ctrl::W`](W) writer structure"]
impl crate::Writable for SEARCH_CTRL_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets SEARCH_CTRL to value 0"]
impl crate::Resettable for SEARCH_CTRL_SPEC {}
