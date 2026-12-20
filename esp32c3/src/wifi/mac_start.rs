#[doc = "Register `MAC_START` reader"]
pub type R = crate::R<MAC_START_SPEC>;
#[doc = "Register `MAC_START` writer"]
pub type W = crate::W<MAC_START_SPEC>;
#[doc = "Field `READY` reader - MAC startup at bit 0"]
pub type READY_R = crate::BitReader;
#[doc = "Field `REQUEST` reader - MAC startup at bit 1"]
pub type REQUEST_R = crate::BitReader;
#[doc = "Field `REQUEST` writer - MAC startup at bit 1"]
pub type REQUEST_W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - MAC startup at bit 0"]
    #[inline(always)]
    pub fn ready(&self) -> READY_R {
        READY_R::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - MAC startup at bit 1"]
    #[inline(always)]
    pub fn request(&self) -> REQUEST_R {
        REQUEST_R::new(((self.bits >> 1) & 1) != 0)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("MAC_START")
            .field("ready", &self.ready())
            .field("request", &self.request())
            .finish()
    }
}
impl W {
    #[doc = "Bit 1 - MAC startup at bit 1"]
    #[inline(always)]
    pub fn request(&mut self) -> REQUEST_W<'_, MAC_START_SPEC> {
        REQUEST_W::new(self, 1)
    }
}
#[doc = "MAC startup\n\nYou can [`read`](crate::Reg::read) this register and get [`mac_start::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`mac_start::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct MAC_START_SPEC;
impl crate::RegisterSpec for MAC_START_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`mac_start::R`](R) reader structure"]
impl crate::Readable for MAC_START_SPEC {}
#[doc = "`write(|w| ..)` method takes [`mac_start::W`](W) writer structure"]
impl crate::Writable for MAC_START_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets MAC_START to value 0"]
impl crate::Resettable for MAC_START_SPEC {}
