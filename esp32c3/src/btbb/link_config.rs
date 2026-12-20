#[doc = "Register `LINK_CONFIG` reader"]
pub type R = crate::R<LINK_CONFIG_SPEC>;
#[doc = "Register `LINK_CONFIG` writer"]
pub type W = crate::W<LINK_CONFIG_SPEC>;
#[doc = "Field `OPTION2` reader - Link configuration bit 2"]
pub type OPTION2_R = crate::BitReader;
#[doc = "Field `OPTION2` writer - Link configuration bit 2"]
pub type OPTION2_W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `FILTER` reader - Bluetooth RX filter select"]
pub type FILTER_R = crate::BitReader;
#[doc = "Field `FILTER` writer - Bluetooth RX filter select"]
pub type FILTER_W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 2 - Link configuration bit 2"]
    #[inline(always)]
    pub fn option2(&self) -> OPTION2_R {
        OPTION2_R::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 4 - Bluetooth RX filter select"]
    #[inline(always)]
    pub fn filter(&self) -> FILTER_R {
        FILTER_R::new(((self.bits >> 4) & 1) != 0)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("LINK_CONFIG")
            .field("option2", &self.option2())
            .field("filter", &self.filter())
            .finish()
    }
}
impl W {
    #[doc = "Bit 2 - Link configuration bit 2"]
    #[inline(always)]
    pub fn option2(&mut self) -> OPTION2_W<'_, LINK_CONFIG_SPEC> {
        OPTION2_W::new(self, 2)
    }
    #[doc = "Bit 4 - Bluetooth RX filter select"]
    #[inline(always)]
    pub fn filter(&mut self) -> FILTER_W<'_, LINK_CONFIG_SPEC> {
        FILTER_W::new(self, 4)
    }
}
#[doc = "Bluetooth link configuration\n\nYou can [`read`](crate::Reg::read) this register and get [`link_config::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`link_config::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct LINK_CONFIG_SPEC;
impl crate::RegisterSpec for LINK_CONFIG_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`link_config::R`](R) reader structure"]
impl crate::Readable for LINK_CONFIG_SPEC {}
#[doc = "`write(|w| ..)` method takes [`link_config::W`](W) writer structure"]
impl crate::Writable for LINK_CONFIG_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets LINK_CONFIG to value 0"]
impl crate::Resettable for LINK_CONFIG_SPEC {}
