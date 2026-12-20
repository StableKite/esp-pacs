#[doc = "Register `COEX_LE` reader"]
pub type R = crate::R<COEX_LE_SPEC>;
#[doc = "Register `COEX_LE` writer"]
pub type W = crate::W<COEX_LE_SPEC>;
#[doc = "Field `ENABLE` reader - Priority signaling enable"]
pub type ENABLE_R = crate::BitReader;
#[doc = "Field `ENABLE` writer - Priority signaling enable"]
pub type ENABLE_W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `WLAN` reader - Wireless LAN coexistence"]
pub type WLAN_R = crate::BitReader;
#[doc = "Field `WLAN` writer - Wireless LAN coexistence"]
pub type WLAN_W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `PTI` reader - Packet traffic information"]
pub type PTI_R = crate::FieldReader;
#[doc = "Field `PTI` writer - Packet traffic information"]
pub type PTI_W<'a, REG> = crate::FieldWriter<'a, REG, 4, u8, crate::Safe>;
impl R {
    #[doc = "Bit 0 - Priority signaling enable"]
    #[inline(always)]
    pub fn enable(&self) -> ENABLE_R {
        ENABLE_R::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Wireless LAN coexistence"]
    #[inline(always)]
    pub fn wlan(&self) -> WLAN_R {
        WLAN_R::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 4:7 - Packet traffic information"]
    #[inline(always)]
    pub fn pti(&self) -> PTI_R {
        PTI_R::new(((self.bits >> 4) & 0x0f) as u8)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("COEX_LE")
            .field("enable", &self.enable())
            .field("pti", &self.pti())
            .field("wlan", &self.wlan())
            .finish()
    }
}
impl W {
    #[doc = "Bit 0 - Priority signaling enable"]
    #[inline(always)]
    pub fn enable(&mut self) -> ENABLE_W<'_, COEX_LE_SPEC> {
        ENABLE_W::new(self, 0)
    }
    #[doc = "Bit 1 - Wireless LAN coexistence"]
    #[inline(always)]
    pub fn wlan(&mut self) -> WLAN_W<'_, COEX_LE_SPEC> {
        WLAN_W::new(self, 1)
    }
    #[doc = "Bits 4:7 - Packet traffic information"]
    #[inline(always)]
    pub fn pti(&mut self) -> PTI_W<'_, COEX_LE_SPEC> {
        PTI_W::new(self, 4)
    }
}
#[doc = "Low energy coexistence interface\n\nYou can [`read`](crate::Reg::read) this register and get [`coex_le::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`coex_le::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct COEX_LE_SPEC;
impl crate::RegisterSpec for COEX_LE_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`coex_le::R`](R) reader structure"]
impl crate::Readable for COEX_LE_SPEC {}
#[doc = "`write(|w| ..)` method takes [`coex_le::W`](W) writer structure"]
impl crate::Writable for COEX_LE_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets COEX_LE to value 0"]
impl crate::Resettable for COEX_LE_SPEC {}
