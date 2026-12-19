#[doc = "Register `WIFI_RST_EN` reader"]
pub type R = crate::R<WIFI_RST_EN_SPEC>;
#[doc = "Register `WIFI_RST_EN` writer"]
pub type W = crate::W<WIFI_RST_EN_SPEC>;
#[doc = "Field `WIFIBB_RST` reader - Reset the Wi-Fi baseband."]
pub type WIFIBB_RST_R = crate::BitReader;
#[doc = "Field `WIFIBB_RST` writer - Reset the Wi-Fi baseband."]
pub type WIFIBB_RST_W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `FE_RST` reader - Reset the RF front end."]
pub type FE_RST_R = crate::BitReader;
#[doc = "Field `FE_RST` writer - Reset the RF front end."]
pub type FE_RST_W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `MAC_RST` reader - Set this bit to reset MAC module. Clear the bit to release MAC module."]
pub type MAC_RST_R = crate::BitReader;
#[doc = "Field `MAC_RST` writer - Set this bit to reset MAC module. Clear the bit to release MAC module."]
pub type MAC_RST_W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `BTBB_RST` reader - Reset the Bluetooth baseband."]
pub type BTBB_RST_R = crate::BitReader;
#[doc = "Field `BTBB_RST` writer - Reset the Bluetooth baseband."]
pub type BTBB_RST_W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `BTMAC_RST` reader - Reset the Bluetooth MAC."]
pub type BTMAC_RST_R = crate::BitReader;
#[doc = "Field `BTMAC_RST` writer - Reset the Bluetooth MAC."]
pub type BTMAC_RST_W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `RW_BTMAC_RST` reader - Reset the Bluetooth MAC controller."]
pub type RW_BTMAC_RST_R = crate::BitReader;
#[doc = "Field `RW_BTMAC_RST` writer - Reset the Bluetooth MAC controller."]
pub type RW_BTMAC_RST_W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `RW_BTMAC_REG_RST` reader - Reset the Bluetooth MAC registers."]
pub type RW_BTMAC_REG_RST_R = crate::BitReader;
#[doc = "Field `RW_BTMAC_REG_RST` writer - Reset the Bluetooth MAC registers."]
pub type RW_BTMAC_REG_RST_W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `BTBB_REG_RST` reader - Reset the Bluetooth baseband registers."]
pub type BTBB_REG_RST_R = crate::BitReader;
#[doc = "Field `BTBB_REG_RST` writer - Reset the Bluetooth baseband registers."]
pub type BTBB_REG_RST_W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - Reset the Wi-Fi baseband."]
    #[inline(always)]
    pub fn wifibb_rst(&self) -> WIFIBB_RST_R {
        WIFIBB_RST_R::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Reset the RF front end."]
    #[inline(always)]
    pub fn fe_rst(&self) -> FE_RST_R {
        FE_RST_R::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Set this bit to reset MAC module. Clear the bit to release MAC module."]
    #[inline(always)]
    pub fn mac_rst(&self) -> MAC_RST_R {
        MAC_RST_R::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Reset the Bluetooth baseband."]
    #[inline(always)]
    pub fn btbb_rst(&self) -> BTBB_RST_R {
        BTBB_RST_R::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Reset the Bluetooth MAC."]
    #[inline(always)]
    pub fn btmac_rst(&self) -> BTMAC_RST_R {
        BTMAC_RST_R::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 9 - Reset the Bluetooth MAC controller."]
    #[inline(always)]
    pub fn rw_btmac_rst(&self) -> RW_BTMAC_RST_R {
        RW_BTMAC_RST_R::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 11 - Reset the Bluetooth MAC registers."]
    #[inline(always)]
    pub fn rw_btmac_reg_rst(&self) -> RW_BTMAC_REG_RST_R {
        RW_BTMAC_REG_RST_R::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 13 - Reset the Bluetooth baseband registers."]
    #[inline(always)]
    pub fn btbb_reg_rst(&self) -> BTBB_REG_RST_R {
        BTBB_REG_RST_R::new(((self.bits >> 13) & 1) != 0)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("WIFI_RST_EN")
            .field("wifibb_rst", &self.wifibb_rst())
            .field("fe_rst", &self.fe_rst())
            .field("mac_rst", &self.mac_rst())
            .field("btbb_rst", &self.btbb_rst())
            .field("btmac_rst", &self.btmac_rst())
            .field("rw_btmac_rst", &self.rw_btmac_rst())
            .field("rw_btmac_reg_rst", &self.rw_btmac_reg_rst())
            .field("btbb_reg_rst", &self.btbb_reg_rst())
            .finish()
    }
}
impl W {
    #[doc = "Bit 0 - Reset the Wi-Fi baseband."]
    #[inline(always)]
    pub fn wifibb_rst(&mut self) -> WIFIBB_RST_W<'_, WIFI_RST_EN_SPEC> {
        WIFIBB_RST_W::new(self, 0)
    }
    #[doc = "Bit 1 - Reset the RF front end."]
    #[inline(always)]
    pub fn fe_rst(&mut self) -> FE_RST_W<'_, WIFI_RST_EN_SPEC> {
        FE_RST_W::new(self, 1)
    }
    #[doc = "Bit 2 - Set this bit to reset MAC module. Clear the bit to release MAC module."]
    #[inline(always)]
    pub fn mac_rst(&mut self) -> MAC_RST_W<'_, WIFI_RST_EN_SPEC> {
        MAC_RST_W::new(self, 2)
    }
    #[doc = "Bit 3 - Reset the Bluetooth baseband."]
    #[inline(always)]
    pub fn btbb_rst(&mut self) -> BTBB_RST_W<'_, WIFI_RST_EN_SPEC> {
        BTBB_RST_W::new(self, 3)
    }
    #[doc = "Bit 4 - Reset the Bluetooth MAC."]
    #[inline(always)]
    pub fn btmac_rst(&mut self) -> BTMAC_RST_W<'_, WIFI_RST_EN_SPEC> {
        BTMAC_RST_W::new(self, 4)
    }
    #[doc = "Bit 9 - Reset the Bluetooth MAC controller."]
    #[inline(always)]
    pub fn rw_btmac_rst(&mut self) -> RW_BTMAC_RST_W<'_, WIFI_RST_EN_SPEC> {
        RW_BTMAC_RST_W::new(self, 9)
    }
    #[doc = "Bit 11 - Reset the Bluetooth MAC registers."]
    #[inline(always)]
    pub fn rw_btmac_reg_rst(&mut self) -> RW_BTMAC_REG_RST_W<'_, WIFI_RST_EN_SPEC> {
        RW_BTMAC_REG_RST_W::new(self, 11)
    }
    #[doc = "Bit 13 - Reset the Bluetooth baseband registers."]
    #[inline(always)]
    pub fn btbb_reg_rst(&mut self) -> BTBB_REG_RST_W<'_, WIFI_RST_EN_SPEC> {
        BTBB_REG_RST_W::new(self, 13)
    }
}
#[doc = "******* Description ***********\n\nYou can [`read`](crate::Reg::read) this register and get [`wifi_rst_en::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wifi_rst_en::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct WIFI_RST_EN_SPEC;
impl crate::RegisterSpec for WIFI_RST_EN_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`wifi_rst_en::R`](R) reader structure"]
impl crate::Readable for WIFI_RST_EN_SPEC {}
#[doc = "`write(|w| ..)` method takes [`wifi_rst_en::W`](W) writer structure"]
impl crate::Writable for WIFI_RST_EN_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets WIFI_RST_EN to value 0"]
impl crate::Resettable for WIFI_RST_EN_SPEC {}
