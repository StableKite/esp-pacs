#[doc = "Register `WIFI_CLK_EN` reader"]
pub type R = crate::R<WIFI_CLK_EN_SPEC>;
#[doc = "Register `WIFI_CLK_EN` writer"]
pub type W = crate::W<WIFI_CLK_EN_SPEC>;
#[doc = "Field `WIFI_BT_COMMON_CLK_EN0` reader - Clock enables shared by Wi-Fi and Bluetooth (low group)."]
pub type WIFI_BT_COMMON_CLK_EN0_R = crate::FieldReader;
#[doc = "Field `WIFI_BT_COMMON_CLK_EN0` writer - Clock enables shared by Wi-Fi and Bluetooth (low group)."]
pub type WIFI_BT_COMMON_CLK_EN0_W<'a, REG> = crate::FieldWriter<'a, REG, 4, u8, crate::Safe>;
#[doc = "Field `I2C_CLK_EN` reader - Set this bit to enable the I2C clock. Clear the bit to disable it."]
pub type I2C_CLK_EN_R = crate::BitReader;
#[doc = "Field `I2C_CLK_EN` writer - Set this bit to enable the I2C clock. Clear the bit to disable it."]
pub type I2C_CLK_EN_W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `WIFI_CLK_EN` reader - Wi-Fi clock enable."]
pub type WIFI_CLK_EN_R = crate::BitReader;
#[doc = "Field `WIFI_CLK_EN` writer - Wi-Fi clock enable."]
pub type WIFI_CLK_EN_W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `WIFI_BT_COMMON_CLK_EN1` reader - Clock enables shared by Wi-Fi and Bluetooth (middle group)."]
pub type WIFI_BT_COMMON_CLK_EN1_R = crate::FieldReader;
#[doc = "Field `WIFI_BT_COMMON_CLK_EN1` writer - Clock enables shared by Wi-Fi and Bluetooth (middle group)."]
pub type WIFI_BT_COMMON_CLK_EN1_W<'a, REG> = crate::FieldWriter<'a, REG, 4, u8, crate::Safe>;
#[doc = "Field `BT_BASEBAND_EN` reader - Bluetooth baseband clock enable."]
pub type BT_BASEBAND_EN_R = crate::BitReader;
#[doc = "Field `BT_BASEBAND_EN` writer - Bluetooth baseband clock enable."]
pub type BT_BASEBAND_EN_W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `UNUSED_BIT12` reader - Unused clock enable bit. ESP-IDF clears it during peripheral clock initialization."]
pub type UNUSED_BIT12_R = crate::BitReader;
#[doc = "Field `UNUSED_BIT12` writer - Unused clock enable bit. ESP-IDF clears it during peripheral clock initialization."]
pub type UNUSED_BIT12_W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `SDIO_HOST_CLK_EN` reader - Set this bit to enable the SD/MMC host clock. Clear the bit to disable it."]
pub type SDIO_HOST_CLK_EN_R = crate::BitReader;
#[doc = "Field `SDIO_HOST_CLK_EN` writer - Set this bit to enable the SD/MMC host clock. Clear the bit to disable it."]
pub type SDIO_HOST_CLK_EN_W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `RNG_CLK_EN` reader - Set this bit to enable the RNG clock. Clear the bit to disable it."]
pub type RNG_CLK_EN_R = crate::BitReader;
#[doc = "Field `RNG_CLK_EN` writer - Set this bit to enable the RNG clock. Clear the bit to disable it."]
pub type RNG_CLK_EN_W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `BT_LC_EN` reader - Bluetooth link controller clock enables."]
pub type BT_LC_EN_R = crate::FieldReader;
#[doc = "Field `BT_LC_EN` writer - Bluetooth link controller clock enables."]
pub type BT_LC_EN_W<'a, REG> = crate::FieldWriter<'a, REG, 2, u8, crate::Safe>;
#[doc = "Field `WIFI_BT_COMMON_CLK_EN2` reader - Clock enables shared by Wi-Fi and Bluetooth (high group)."]
pub type WIFI_BT_COMMON_CLK_EN2_R = crate::FieldReader;
#[doc = "Field `WIFI_BT_COMMON_CLK_EN2` writer - Clock enables shared by Wi-Fi and Bluetooth (high group)."]
pub type WIFI_BT_COMMON_CLK_EN2_W<'a, REG> = crate::FieldWriter<'a, REG, 4, u8, crate::Safe>;
#[doc = "Field `MODEM_CLK_EN23` reader - Modem clock enabled during peripheral initialization."]
pub type MODEM_CLK_EN23_R = crate::BitReader;
#[doc = "Field `MODEM_CLK_EN23` writer - Modem clock enabled during peripheral initialization."]
pub type MODEM_CLK_EN23_W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:3 - Clock enables shared by Wi-Fi and Bluetooth (low group)."]
    #[inline(always)]
    pub fn wifi_bt_common_clk_en0(&self) -> WIFI_BT_COMMON_CLK_EN0_R {
        WIFI_BT_COMMON_CLK_EN0_R::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bit 5 - Set this bit to enable the I2C clock. Clear the bit to disable it."]
    #[inline(always)]
    pub fn i2c_clk_en(&self) -> I2C_CLK_EN_R {
        I2C_CLK_EN_R::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Wi-Fi clock enable."]
    #[inline(always)]
    pub fn wifi_clk_en(&self) -> WIFI_CLK_EN_R {
        WIFI_CLK_EN_R::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bits 7:10 - Clock enables shared by Wi-Fi and Bluetooth (middle group)."]
    #[inline(always)]
    pub fn wifi_bt_common_clk_en1(&self) -> WIFI_BT_COMMON_CLK_EN1_R {
        WIFI_BT_COMMON_CLK_EN1_R::new(((self.bits >> 7) & 0x0f) as u8)
    }
    #[doc = "Bit 11 - Bluetooth baseband clock enable."]
    #[inline(always)]
    pub fn bt_baseband_en(&self) -> BT_BASEBAND_EN_R {
        BT_BASEBAND_EN_R::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - Unused clock enable bit. ESP-IDF clears it during peripheral clock initialization."]
    #[inline(always)]
    pub fn unused_bit12(&self) -> UNUSED_BIT12_R {
        UNUSED_BIT12_R::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - Set this bit to enable the SD/MMC host clock. Clear the bit to disable it."]
    #[inline(always)]
    pub fn sdio_host_clk_en(&self) -> SDIO_HOST_CLK_EN_R {
        SDIO_HOST_CLK_EN_R::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 15 - Set this bit to enable the RNG clock. Clear the bit to disable it."]
    #[inline(always)]
    pub fn rng_clk_en(&self) -> RNG_CLK_EN_R {
        RNG_CLK_EN_R::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bits 16:17 - Bluetooth link controller clock enables."]
    #[inline(always)]
    pub fn bt_lc_en(&self) -> BT_LC_EN_R {
        BT_LC_EN_R::new(((self.bits >> 16) & 3) as u8)
    }
    #[doc = "Bits 19:22 - Clock enables shared by Wi-Fi and Bluetooth (high group)."]
    #[inline(always)]
    pub fn wifi_bt_common_clk_en2(&self) -> WIFI_BT_COMMON_CLK_EN2_R {
        WIFI_BT_COMMON_CLK_EN2_R::new(((self.bits >> 19) & 0x0f) as u8)
    }
    #[doc = "Bit 23 - Modem clock enabled during peripheral initialization."]
    #[inline(always)]
    pub fn modem_clk_en23(&self) -> MODEM_CLK_EN23_R {
        MODEM_CLK_EN23_R::new(((self.bits >> 23) & 1) != 0)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("WIFI_CLK_EN")
            .field("wifi_bt_common_clk_en0", &self.wifi_bt_common_clk_en0())
            .field("i2c_clk_en", &self.i2c_clk_en())
            .field("wifi_clk_en", &self.wifi_clk_en())
            .field("wifi_bt_common_clk_en1", &self.wifi_bt_common_clk_en1())
            .field("bt_baseband_en", &self.bt_baseband_en())
            .field("unused_bit12", &self.unused_bit12())
            .field("sdio_host_clk_en", &self.sdio_host_clk_en())
            .field("rng_clk_en", &self.rng_clk_en())
            .field("bt_lc_en", &self.bt_lc_en())
            .field("wifi_bt_common_clk_en2", &self.wifi_bt_common_clk_en2())
            .field("modem_clk_en23", &self.modem_clk_en23())
            .finish()
    }
}
impl W {
    #[doc = "Bits 0:3 - Clock enables shared by Wi-Fi and Bluetooth (low group)."]
    #[inline(always)]
    pub fn wifi_bt_common_clk_en0(&mut self) -> WIFI_BT_COMMON_CLK_EN0_W<'_, WIFI_CLK_EN_SPEC> {
        WIFI_BT_COMMON_CLK_EN0_W::new(self, 0)
    }
    #[doc = "Bit 5 - Set this bit to enable the I2C clock. Clear the bit to disable it."]
    #[inline(always)]
    pub fn i2c_clk_en(&mut self) -> I2C_CLK_EN_W<'_, WIFI_CLK_EN_SPEC> {
        I2C_CLK_EN_W::new(self, 5)
    }
    #[doc = "Bit 6 - Wi-Fi clock enable."]
    #[inline(always)]
    pub fn wifi_clk_en(&mut self) -> WIFI_CLK_EN_W<'_, WIFI_CLK_EN_SPEC> {
        WIFI_CLK_EN_W::new(self, 6)
    }
    #[doc = "Bits 7:10 - Clock enables shared by Wi-Fi and Bluetooth (middle group)."]
    #[inline(always)]
    pub fn wifi_bt_common_clk_en1(&mut self) -> WIFI_BT_COMMON_CLK_EN1_W<'_, WIFI_CLK_EN_SPEC> {
        WIFI_BT_COMMON_CLK_EN1_W::new(self, 7)
    }
    #[doc = "Bit 11 - Bluetooth baseband clock enable."]
    #[inline(always)]
    pub fn bt_baseband_en(&mut self) -> BT_BASEBAND_EN_W<'_, WIFI_CLK_EN_SPEC> {
        BT_BASEBAND_EN_W::new(self, 11)
    }
    #[doc = "Bit 12 - Unused clock enable bit. ESP-IDF clears it during peripheral clock initialization."]
    #[inline(always)]
    pub fn unused_bit12(&mut self) -> UNUSED_BIT12_W<'_, WIFI_CLK_EN_SPEC> {
        UNUSED_BIT12_W::new(self, 12)
    }
    #[doc = "Bit 13 - Set this bit to enable the SD/MMC host clock. Clear the bit to disable it."]
    #[inline(always)]
    pub fn sdio_host_clk_en(&mut self) -> SDIO_HOST_CLK_EN_W<'_, WIFI_CLK_EN_SPEC> {
        SDIO_HOST_CLK_EN_W::new(self, 13)
    }
    #[doc = "Bit 15 - Set this bit to enable the RNG clock. Clear the bit to disable it."]
    #[inline(always)]
    pub fn rng_clk_en(&mut self) -> RNG_CLK_EN_W<'_, WIFI_CLK_EN_SPEC> {
        RNG_CLK_EN_W::new(self, 15)
    }
    #[doc = "Bits 16:17 - Bluetooth link controller clock enables."]
    #[inline(always)]
    pub fn bt_lc_en(&mut self) -> BT_LC_EN_W<'_, WIFI_CLK_EN_SPEC> {
        BT_LC_EN_W::new(self, 16)
    }
    #[doc = "Bits 19:22 - Clock enables shared by Wi-Fi and Bluetooth (high group)."]
    #[inline(always)]
    pub fn wifi_bt_common_clk_en2(&mut self) -> WIFI_BT_COMMON_CLK_EN2_W<'_, WIFI_CLK_EN_SPEC> {
        WIFI_BT_COMMON_CLK_EN2_W::new(self, 19)
    }
    #[doc = "Bit 23 - Modem clock enabled during peripheral initialization."]
    #[inline(always)]
    pub fn modem_clk_en23(&mut self) -> MODEM_CLK_EN23_W<'_, WIFI_CLK_EN_SPEC> {
        MODEM_CLK_EN23_W::new(self, 23)
    }
}
#[doc = "******* Description ***********\n\nYou can [`read`](crate::Reg::read) this register and get [`wifi_clk_en::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wifi_clk_en::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct WIFI_CLK_EN_SPEC;
impl crate::RegisterSpec for WIFI_CLK_EN_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`wifi_clk_en::R`](R) reader structure"]
impl crate::Readable for WIFI_CLK_EN_SPEC {}
#[doc = "`write(|w| ..)` method takes [`wifi_clk_en::W`](W) writer structure"]
impl crate::Writable for WIFI_CLK_EN_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets WIFI_CLK_EN to value 0xfffc_e030"]
impl crate::Resettable for WIFI_CLK_EN_SPEC {
    const RESET_VALUE: u32 = 0xfffc_e030;
}
