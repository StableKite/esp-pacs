#[doc = "Register `EM_ACTIVE` reader"]
pub type R = crate::R<EM_ACTIVE_SPEC>;
#[doc = "Register `EM_ACTIVE` writer"]
pub type W = crate::W<EM_ACTIVE_SPEC>;
#[doc = "Field `EVENT` reader - Event table mapping enable"]
pub type EVENT_R = crate::BitReader;
#[doc = "Field `EVENT` writer - Event table mapping enable"]
pub type EVENT_W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CONTROL` reader - Link control structure mapping enable"]
pub type CONTROL_R = crate::BitReader;
#[doc = "Field `CONTROL` writer - Link control structure mapping enable"]
pub type CONTROL_W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `LIST` reader - Address list mapping enable"]
pub type LIST_R = crate::BitReader;
#[doc = "Field `LIST` writer - Address list mapping enable"]
pub type LIST_W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `RX_DESC` reader - Receive descriptor mapping enable"]
pub type RX_DESC_R = crate::BitReader;
#[doc = "Field `RX_DESC` writer - Receive descriptor mapping enable"]
pub type RX_DESC_W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `TX_DESC` reader - Transmit descriptor mapping enable"]
pub type TX_DESC_R = crate::BitReader;
#[doc = "Field `TX_DESC` writer - Transmit descriptor mapping enable"]
pub type TX_DESC_W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ADV_DATA` reader - Advertising data mapping enable"]
pub type ADV_DATA_R = crate::BitReader;
#[doc = "Field `ADV_DATA` writer - Advertising data mapping enable"]
pub type ADV_DATA_W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `RX_BUF` reader - Receive buffer mapping enables"]
pub type RX_BUF_R = crate::FieldReader<u16>;
#[doc = "Field `RX_BUF` writer - Receive buffer mapping enables"]
pub type RX_BUF_W<'a, REG> = crate::FieldWriter<'a, REG, 9, u16, crate::Safe>;
impl R {
    #[doc = "Bit 0 - Event table mapping enable"]
    #[inline(always)]
    pub fn event(&self) -> EVENT_R {
        EVENT_R::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Link control structure mapping enable"]
    #[inline(always)]
    pub fn control(&self) -> CONTROL_R {
        CONTROL_R::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Address list mapping enable"]
    #[inline(always)]
    pub fn list(&self) -> LIST_R {
        LIST_R::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Receive descriptor mapping enable"]
    #[inline(always)]
    pub fn rx_desc(&self) -> RX_DESC_R {
        RX_DESC_R::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Transmit descriptor mapping enable"]
    #[inline(always)]
    pub fn tx_desc(&self) -> TX_DESC_R {
        TX_DESC_R::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 6 - Advertising data mapping enable"]
    #[inline(always)]
    pub fn adv_data(&self) -> ADV_DATA_R {
        ADV_DATA_R::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bits 18:26 - Receive buffer mapping enables"]
    #[inline(always)]
    pub fn rx_buf(&self) -> RX_BUF_R {
        RX_BUF_R::new(((self.bits >> 18) & 0x01ff) as u16)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("EM_ACTIVE")
            .field("event", &self.event())
            .field("control", &self.control())
            .field("list", &self.list())
            .field("rx_desc", &self.rx_desc())
            .field("tx_desc", &self.tx_desc())
            .field("adv_data", &self.adv_data())
            .field("rx_buf", &self.rx_buf())
            .finish()
    }
}
impl W {
    #[doc = "Bit 0 - Event table mapping enable"]
    #[inline(always)]
    pub fn event(&mut self) -> EVENT_W<'_, EM_ACTIVE_SPEC> {
        EVENT_W::new(self, 0)
    }
    #[doc = "Bit 1 - Link control structure mapping enable"]
    #[inline(always)]
    pub fn control(&mut self) -> CONTROL_W<'_, EM_ACTIVE_SPEC> {
        CONTROL_W::new(self, 1)
    }
    #[doc = "Bit 2 - Address list mapping enable"]
    #[inline(always)]
    pub fn list(&mut self) -> LIST_W<'_, EM_ACTIVE_SPEC> {
        LIST_W::new(self, 2)
    }
    #[doc = "Bit 3 - Receive descriptor mapping enable"]
    #[inline(always)]
    pub fn rx_desc(&mut self) -> RX_DESC_W<'_, EM_ACTIVE_SPEC> {
        RX_DESC_W::new(self, 3)
    }
    #[doc = "Bit 4 - Transmit descriptor mapping enable"]
    #[inline(always)]
    pub fn tx_desc(&mut self) -> TX_DESC_W<'_, EM_ACTIVE_SPEC> {
        TX_DESC_W::new(self, 4)
    }
    #[doc = "Bit 6 - Advertising data mapping enable"]
    #[inline(always)]
    pub fn adv_data(&mut self) -> ADV_DATA_W<'_, EM_ACTIVE_SPEC> {
        ADV_DATA_W::new(self, 6)
    }
    #[doc = "Bits 18:26 - Receive buffer mapping enables"]
    #[inline(always)]
    pub fn rx_buf(&mut self) -> RX_BUF_W<'_, EM_ACTIVE_SPEC> {
        RX_BUF_W::new(self, 18)
    }
}
#[doc = "Exchange memory mapping enables\n\nYou can [`read`](crate::Reg::read) this register and get [`em_active::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`em_active::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct EM_ACTIVE_SPEC;
impl crate::RegisterSpec for EM_ACTIVE_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`em_active::R`](R) reader structure"]
impl crate::Readable for EM_ACTIVE_SPEC {}
#[doc = "`write(|w| ..)` method takes [`em_active::W`](W) writer structure"]
impl crate::Writable for EM_ACTIVE_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets EM_ACTIVE to value 0"]
impl crate::Resettable for EM_ACTIVE_SPEC {}
