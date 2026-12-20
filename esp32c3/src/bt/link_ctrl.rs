#[doc = "Register `LINK_CTRL` reader"]
pub type R = crate::R<LINK_CTRL_SPEC>;
#[doc = "Register `LINK_CTRL` writer"]
pub type W = crate::W<LINK_CTRL_SPEC>;
#[doc = "Field `ENABLE` reader - Enable the link layer"]
pub type ENABLE_R = crate::BitReader;
#[doc = "Field `ENABLE` writer - Enable the link layer"]
pub type ENABLE_W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 8 - Enable the link layer"]
    #[inline(always)]
    pub fn enable(&self) -> ENABLE_R {
        ENABLE_R::new(((self.bits >> 8) & 1) != 0)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("LINK_CTRL")
            .field("enable", &self.enable())
            .finish()
    }
}
impl W {
    #[doc = "Bit 8 - Enable the link layer"]
    #[inline(always)]
    pub fn enable(&mut self) -> ENABLE_W<'_, LINK_CTRL_SPEC> {
        ENABLE_W::new(self, 8)
    }
}
#[doc = "Bluetooth link layer control\n\nYou can [`read`](crate::Reg::read) this register and get [`link_ctrl::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`link_ctrl::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct LINK_CTRL_SPEC;
impl crate::RegisterSpec for LINK_CTRL_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`link_ctrl::R`](R) reader structure"]
impl crate::Readable for LINK_CTRL_SPEC {}
#[doc = "`write(|w| ..)` method takes [`link_ctrl::W`](W) writer structure"]
impl crate::Writable for LINK_CTRL_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets LINK_CTRL to value 0"]
impl crate::Resettable for LINK_CTRL_SPEC {}
