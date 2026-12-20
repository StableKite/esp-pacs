#[doc = "Register `RF_GATE` reader"]
pub type R = crate::R<RF_GATE_SPEC>;
#[doc = "Register `RF_GATE` writer"]
pub type W = crate::W<RF_GATE_SPEC>;
#[doc = "Field `RX` reader - Receiver override"]
pub type RX_R = crate::FieldReader;
#[doc = "Field `RX` writer - Receiver override"]
pub type RX_W<'a, REG> = crate::FieldWriter<'a, REG, 2, u8, crate::Safe>;
#[doc = "Field `TX` reader - Transmitter override"]
pub type TX_R = crate::FieldReader;
#[doc = "Field `TX` writer - Transmitter override"]
pub type TX_W<'a, REG> = crate::FieldWriter<'a, REG, 2, u8, crate::Safe>;
#[doc = "Field `RX_CLOCK` reader - Receive clock override"]
pub type RX_CLOCK_R = crate::FieldReader;
#[doc = "Field `RX_CLOCK` writer - Receive clock override"]
pub type RX_CLOCK_W<'a, REG> = crate::FieldWriter<'a, REG, 2, u8, crate::Safe>;
#[doc = "Field `TX_CLOCK` reader - Transmit clock override"]
pub type TX_CLOCK_R = crate::FieldReader;
#[doc = "Field `TX_CLOCK` writer - Transmit clock override"]
pub type TX_CLOCK_W<'a, REG> = crate::FieldWriter<'a, REG, 2, u8, crate::Safe>;
#[doc = "Field `SAMPLE_EN` reader - RF front end sampling control"]
pub type SAMPLE_EN_R = crate::BitReader;
#[doc = "Field `SAMPLE_EN` writer - RF front end sampling control"]
pub type SAMPLE_EN_W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `BUSY` reader - Parallel bus in use"]
pub type BUSY_R = crate::BitReader;
impl R {
    #[doc = "Bits 8:9 - Receiver override"]
    #[inline(always)]
    pub fn rx(&self) -> RX_R {
        RX_R::new(((self.bits >> 8) & 3) as u8)
    }
    #[doc = "Bits 10:11 - Transmitter override"]
    #[inline(always)]
    pub fn tx(&self) -> TX_R {
        TX_R::new(((self.bits >> 10) & 3) as u8)
    }
    #[doc = "Bits 14:15 - Receive clock override"]
    #[inline(always)]
    pub fn rx_clock(&self) -> RX_CLOCK_R {
        RX_CLOCK_R::new(((self.bits >> 14) & 3) as u8)
    }
    #[doc = "Bits 16:17 - Transmit clock override"]
    #[inline(always)]
    pub fn tx_clock(&self) -> TX_CLOCK_R {
        TX_CLOCK_R::new(((self.bits >> 16) & 3) as u8)
    }
    #[doc = "Bit 24 - RF front end sampling control"]
    #[inline(always)]
    pub fn sample_en(&self) -> SAMPLE_EN_R {
        SAMPLE_EN_R::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 31 - Parallel bus in use"]
    #[inline(always)]
    pub fn busy(&self) -> BUSY_R {
        BUSY_R::new(((self.bits >> 31) & 1) != 0)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("RF_GATE")
            .field("rx", &self.rx())
            .field("tx", &self.tx())
            .field("rx_clock", &self.rx_clock())
            .field("tx_clock", &self.tx_clock())
            .field("sample_en", &self.sample_en())
            .field("busy", &self.busy())
            .finish()
    }
}
impl W {
    #[doc = "Bits 8:9 - Receiver override"]
    #[inline(always)]
    pub fn rx(&mut self) -> RX_W<'_, RF_GATE_SPEC> {
        RX_W::new(self, 8)
    }
    #[doc = "Bits 10:11 - Transmitter override"]
    #[inline(always)]
    pub fn tx(&mut self) -> TX_W<'_, RF_GATE_SPEC> {
        TX_W::new(self, 10)
    }
    #[doc = "Bits 14:15 - Receive clock override"]
    #[inline(always)]
    pub fn rx_clock(&mut self) -> RX_CLOCK_W<'_, RF_GATE_SPEC> {
        RX_CLOCK_W::new(self, 14)
    }
    #[doc = "Bits 16:17 - Transmit clock override"]
    #[inline(always)]
    pub fn tx_clock(&mut self) -> TX_CLOCK_W<'_, RF_GATE_SPEC> {
        TX_CLOCK_W::new(self, 16)
    }
    #[doc = "Bit 24 - RF front end sampling control"]
    #[inline(always)]
    pub fn sample_en(&mut self) -> SAMPLE_EN_W<'_, RF_GATE_SPEC> {
        SAMPLE_EN_W::new(self, 24)
    }
}
#[doc = "RF front end overrides\n\nYou can [`read`](crate::Reg::read) this register and get [`rf_gate::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rf_gate::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RF_GATE_SPEC;
impl crate::RegisterSpec for RF_GATE_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rf_gate::R`](R) reader structure"]
impl crate::Readable for RF_GATE_SPEC {}
#[doc = "`write(|w| ..)` method takes [`rf_gate::W`](W) writer structure"]
impl crate::Writable for RF_GATE_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets RF_GATE to value 0"]
impl crate::Resettable for RF_GATE_SPEC {}
