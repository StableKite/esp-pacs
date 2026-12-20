#[doc = "Register `COEX_CONFIG` reader"]
pub type R = crate::R<COEX_CONFIG_SPEC>;
#[doc = "Register `COEX_CONFIG` writer"]
pub type W = crate::W<COEX_CONFIG_SPEC>;
#[doc = "Field `ENABLE` reader - Enable coexistence priority interface"]
pub type ENABLE_R = crate::BitReader;
#[doc = "Field `ENABLE` writer - Enable coexistence priority interface"]
pub type ENABLE_W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CONFIG` reader - Priority control settings"]
pub type CONFIG_R = crate::FieldReader<u16>;
#[doc = "Field `CONFIG` writer - Priority control settings"]
pub type CONFIG_W<'a, REG> = crate::FieldWriter<'a, REG, 12, u16, crate::Safe>;
#[doc = "Field `PTI` reader - Priority parameter"]
pub type PTI_R = crate::FieldReader;
#[doc = "Field `PTI` writer - Priority parameter"]
pub type PTI_W<'a, REG> = crate::FieldWriter<'a, REG, 4, u8, crate::Safe>;
impl R {
    #[doc = "Bit 0 - Enable coexistence priority interface"]
    #[inline(always)]
    pub fn enable(&self) -> ENABLE_R {
        ENABLE_R::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 8:19 - Priority control settings"]
    #[inline(always)]
    pub fn config(&self) -> CONFIG_R {
        CONFIG_R::new(((self.bits >> 8) & 0x0fff) as u16)
    }
    #[doc = "Bits 24:27 - Priority parameter"]
    #[inline(always)]
    pub fn pti(&self) -> PTI_R {
        PTI_R::new(((self.bits >> 24) & 0x0f) as u8)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("COEX_CONFIG")
            .field("enable", &self.enable())
            .field("config", &self.config())
            .field("pti", &self.pti())
            .finish()
    }
}
impl W {
    #[doc = "Bit 0 - Enable coexistence priority interface"]
    #[inline(always)]
    pub fn enable(&mut self) -> ENABLE_W<'_, COEX_CONFIG_SPEC> {
        ENABLE_W::new(self, 0)
    }
    #[doc = "Bits 8:19 - Priority control settings"]
    #[inline(always)]
    pub fn config(&mut self) -> CONFIG_W<'_, COEX_CONFIG_SPEC> {
        CONFIG_W::new(self, 8)
    }
    #[doc = "Bits 24:27 - Priority parameter"]
    #[inline(always)]
    pub fn pti(&mut self) -> PTI_W<'_, COEX_CONFIG_SPEC> {
        PTI_W::new(self, 24)
    }
}
#[doc = "Coexistence priority configuration\n\nYou can [`read`](crate::Reg::read) this register and get [`coex_config::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`coex_config::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct COEX_CONFIG_SPEC;
impl crate::RegisterSpec for COEX_CONFIG_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`coex_config::R`](R) reader structure"]
impl crate::Readable for COEX_CONFIG_SPEC {}
#[doc = "`write(|w| ..)` method takes [`coex_config::W`](W) writer structure"]
impl crate::Writable for COEX_CONFIG_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets COEX_CONFIG to value 0"]
impl crate::Resettable for COEX_CONFIG_SPEC {}
