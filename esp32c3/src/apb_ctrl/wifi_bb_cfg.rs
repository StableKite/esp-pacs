#[doc = "Register `WIFI_BB_CFG` reader"]
pub type R = crate::R<WIFI_BB_CFG_SPEC>;
#[doc = "Register `WIFI_BB_CFG` writer"]
pub type W = crate::W<WIFI_BB_CFG_SPEC>;
#[doc = "Field `WIFI_BB_CFG` reader - reg_wifi_bb_cfg"]
pub type WIFI_BB_CFG_R = crate::FieldReader<u32>;
#[doc = "Field `WIFI_BB_CFG` writer - reg_wifi_bb_cfg"]
pub type WIFI_BB_CFG_W<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
#[doc = "Field `WIFI_ENABLE` reader - Enable Wi-Fi baseband"]
pub type WIFI_ENABLE_R = crate::BitReader;
#[doc = "Field `WIFI_ENABLE` writer - Enable Wi-Fi baseband"]
pub type WIFI_ENABLE_W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `WIFI_BANDWIDTH` reader - Wi-Fi baseband bandwidth selection"]
pub type WIFI_BANDWIDTH_R = crate::FieldReader;
#[doc = "Field `WIFI_BANDWIDTH` writer - Wi-Fi baseband bandwidth selection"]
pub type WIFI_BANDWIDTH_W<'a, REG> = crate::FieldWriter<'a, REG, 2, u8, crate::Safe>;
#[doc = "Field `WIFI_MAC_BB` reader - Baseband control used during Wi-Fi MAC startup"]
pub type WIFI_MAC_BB_R = crate::BitReader;
#[doc = "Field `WIFI_MAC_BB` writer - Baseband control used during Wi-Fi MAC startup"]
pub type WIFI_MAC_BB_W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:31 - reg_wifi_bb_cfg"]
    #[inline(always)]
    pub fn wifi_bb_cfg(&self) -> WIFI_BB_CFG_R {
        WIFI_BB_CFG_R::new(self.bits)
    }
    #[doc = "Bit 1 - Enable Wi-Fi baseband"]
    #[inline(always)]
    pub fn wifi_enable(&self) -> WIFI_ENABLE_R {
        WIFI_ENABLE_R::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:3 - Wi-Fi baseband bandwidth selection"]
    #[inline(always)]
    pub fn wifi_bandwidth(&self) -> WIFI_BANDWIDTH_R {
        WIFI_BANDWIDTH_R::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bit 28 - Baseband control used during Wi-Fi MAC startup"]
    #[inline(always)]
    pub fn wifi_mac_bb(&self) -> WIFI_MAC_BB_R {
        WIFI_MAC_BB_R::new(((self.bits >> 28) & 1) != 0)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("WIFI_BB_CFG")
            .field("wifi_bb_cfg", &self.wifi_bb_cfg())
            .field("wifi_enable", &self.wifi_enable())
            .field("wifi_bandwidth", &self.wifi_bandwidth())
            .field("wifi_mac_bb", &self.wifi_mac_bb())
            .finish()
    }
}
impl W {
    #[doc = "Bits 0:31 - reg_wifi_bb_cfg"]
    #[inline(always)]
    pub fn wifi_bb_cfg(&mut self) -> WIFI_BB_CFG_W<'_, WIFI_BB_CFG_SPEC> {
        WIFI_BB_CFG_W::new(self, 0)
    }
    #[doc = "Bit 1 - Enable Wi-Fi baseband"]
    #[inline(always)]
    pub fn wifi_enable(&mut self) -> WIFI_ENABLE_W<'_, WIFI_BB_CFG_SPEC> {
        WIFI_ENABLE_W::new(self, 1)
    }
    #[doc = "Bits 2:3 - Wi-Fi baseband bandwidth selection"]
    #[inline(always)]
    pub fn wifi_bandwidth(&mut self) -> WIFI_BANDWIDTH_W<'_, WIFI_BB_CFG_SPEC> {
        WIFI_BANDWIDTH_W::new(self, 2)
    }
    #[doc = "Bit 28 - Baseband control used during Wi-Fi MAC startup"]
    #[inline(always)]
    pub fn wifi_mac_bb(&mut self) -> WIFI_MAC_BB_W<'_, WIFI_BB_CFG_SPEC> {
        WIFI_MAC_BB_W::new(self, 28)
    }
}
#[doc = "APB_CTRL_WIFI_BB_CFG_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`wifi_bb_cfg::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wifi_bb_cfg::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct WIFI_BB_CFG_SPEC;
impl crate::RegisterSpec for WIFI_BB_CFG_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`wifi_bb_cfg::R`](R) reader structure"]
impl crate::Readable for WIFI_BB_CFG_SPEC {}
#[doc = "`write(|w| ..)` method takes [`wifi_bb_cfg::W`](W) writer structure"]
impl crate::Writable for WIFI_BB_CFG_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets WIFI_BB_CFG to value 0"]
impl crate::Resettable for WIFI_BB_CFG_SPEC {}
