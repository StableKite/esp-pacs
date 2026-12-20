#[doc = "Register `RX_CFG` reader"]
pub type R = crate::R<RX_CFG_SPEC>;
#[doc = "Register `RX_CFG` writer"]
pub type W = crate::W<RX_CFG_SPEC>;
#[doc = "Field `TX_IQ_LOW` reader - Signed transmit IQ correction in the low field"]
pub type TX_IQ_LOW_R = crate::FieldReader;
#[doc = "Field `TX_IQ_LOW` writer - Signed transmit IQ correction in the low field"]
pub type TX_IQ_LOW_W<'a, REG> = crate::FieldWriter<'a, REG, 5, u8, crate::Safe>;
#[doc = "Field `TX_IQ_HIGH` reader - Signed transmit IQ correction in the high field"]
pub type TX_IQ_HIGH_R = crate::FieldReader;
#[doc = "Field `TX_IQ_HIGH` writer - Signed transmit IQ correction in the high field"]
pub type TX_IQ_HIGH_W<'a, REG> = crate::FieldWriter<'a, REG, 6, u8, crate::Safe>;
#[doc = "Field `GAIN_CONFIG` reader - Receive gain configuration"]
pub type GAIN_CONFIG_R = crate::FieldReader;
#[doc = "Field `GAIN_CONFIG` writer - Receive gain configuration"]
pub type GAIN_CONFIG_W<'a, REG> = crate::FieldWriter<'a, REG, 2, u8, crate::Safe>;
#[doc = "Field `MODE` reader - Receive calibration mode"]
pub type MODE_R = crate::BitReader;
#[doc = "Field `MODE` writer - Receive calibration mode"]
pub type MODE_W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `GAIN_ENABLE` reader - Enable gain control"]
pub type GAIN_ENABLE_R = crate::BitReader;
#[doc = "Field `GAIN_ENABLE` writer - Enable gain control"]
pub type GAIN_ENABLE_W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:4 - Signed transmit IQ correction in the low field"]
    #[inline(always)]
    pub fn tx_iq_low(&self) -> TX_IQ_LOW_R {
        TX_IQ_LOW_R::new((self.bits & 0x1f) as u8)
    }
    #[doc = "Bits 5:10 - Signed transmit IQ correction in the high field"]
    #[inline(always)]
    pub fn tx_iq_high(&self) -> TX_IQ_HIGH_R {
        TX_IQ_HIGH_R::new(((self.bits >> 5) & 0x3f) as u8)
    }
    #[doc = "Bits 11:12 - Receive gain configuration"]
    #[inline(always)]
    pub fn gain_config(&self) -> GAIN_CONFIG_R {
        GAIN_CONFIG_R::new(((self.bits >> 11) & 3) as u8)
    }
    #[doc = "Bit 27 - Receive calibration mode"]
    #[inline(always)]
    pub fn mode(&self) -> MODE_R {
        MODE_R::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 28 - Enable gain control"]
    #[inline(always)]
    pub fn gain_enable(&self) -> GAIN_ENABLE_R {
        GAIN_ENABLE_R::new(((self.bits >> 28) & 1) != 0)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("RX_CFG")
            .field("tx_iq_low", &self.tx_iq_low())
            .field("tx_iq_high", &self.tx_iq_high())
            .field("gain_config", &self.gain_config())
            .field("gain_enable", &self.gain_enable())
            .field("mode", &self.mode())
            .finish()
    }
}
impl W {
    #[doc = "Bits 0:4 - Signed transmit IQ correction in the low field"]
    #[inline(always)]
    pub fn tx_iq_low(&mut self) -> TX_IQ_LOW_W<'_, RX_CFG_SPEC> {
        TX_IQ_LOW_W::new(self, 0)
    }
    #[doc = "Bits 5:10 - Signed transmit IQ correction in the high field"]
    #[inline(always)]
    pub fn tx_iq_high(&mut self) -> TX_IQ_HIGH_W<'_, RX_CFG_SPEC> {
        TX_IQ_HIGH_W::new(self, 5)
    }
    #[doc = "Bits 11:12 - Receive gain configuration"]
    #[inline(always)]
    pub fn gain_config(&mut self) -> GAIN_CONFIG_W<'_, RX_CFG_SPEC> {
        GAIN_CONFIG_W::new(self, 11)
    }
    #[doc = "Bit 27 - Receive calibration mode"]
    #[inline(always)]
    pub fn mode(&mut self) -> MODE_W<'_, RX_CFG_SPEC> {
        MODE_W::new(self, 27)
    }
    #[doc = "Bit 28 - Enable gain control"]
    #[inline(always)]
    pub fn gain_enable(&mut self) -> GAIN_ENABLE_W<'_, RX_CFG_SPEC> {
        GAIN_ENABLE_W::new(self, 28)
    }
}
#[doc = "Receiver calibration configuration\n\nYou can [`read`](crate::Reg::read) this register and get [`rx_cfg::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rx_cfg::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RX_CFG_SPEC;
impl crate::RegisterSpec for RX_CFG_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rx_cfg::R`](R) reader structure"]
impl crate::Readable for RX_CFG_SPEC {}
#[doc = "`write(|w| ..)` method takes [`rx_cfg::W`](W) writer structure"]
impl crate::Writable for RX_CFG_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets RX_CFG to value 0"]
impl crate::Resettable for RX_CFG_SPEC {}
