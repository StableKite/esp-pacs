#[doc = "Register `PBUS_CTRL` reader"]
pub type R = crate::R<PBUS_CTRL_SPEC>;
#[doc = "Register `PBUS_CTRL` writer"]
pub type W = crate::W<PBUS_CTRL_SPEC>;
#[doc = "Field `MANUAL` reader - Select software control"]
pub type MANUAL_R = crate::BitReader;
#[doc = "Field `MANUAL` writer - Select software control"]
pub type MANUAL_W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `START` reader - Issue a transfer"]
pub type START_R = crate::BitReader;
#[doc = "Field `START` writer - Issue a transfer"]
pub type START_W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `BLOCK` reader - Peripheral number"]
pub type BLOCK_R = crate::FieldReader;
#[doc = "Field `BLOCK` writer - Peripheral number"]
pub type BLOCK_W<'a, REG> = crate::FieldWriter<'a, REG, 4, u8, crate::Safe>;
#[doc = "Field `DATA` reader - Nine bit transfer data"]
pub type DATA_R = crate::FieldReader<u16>;
#[doc = "Field `DATA` writer - Nine bit transfer data"]
pub type DATA_W<'a, REG> = crate::FieldWriter<'a, REG, 9, u16, crate::Safe>;
#[doc = "Field `BANK` reader - Peripheral bank"]
pub type BANK_R = crate::FieldReader;
#[doc = "Field `BANK` writer - Peripheral bank"]
pub type BANK_W<'a, REG> = crate::FieldWriter<'a, REG, 2, u8, crate::Safe>;
impl R {
    #[doc = "Bit 0 - Select software control"]
    #[inline(always)]
    pub fn manual(&self) -> MANUAL_R {
        MANUAL_R::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Issue a transfer"]
    #[inline(always)]
    pub fn start(&self) -> START_R {
        START_R::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:5 - Peripheral number"]
    #[inline(always)]
    pub fn block(&self) -> BLOCK_R {
        BLOCK_R::new(((self.bits >> 2) & 0x0f) as u8)
    }
    #[doc = "Bits 6:14 - Nine bit transfer data"]
    #[inline(always)]
    pub fn data(&self) -> DATA_R {
        DATA_R::new(((self.bits >> 6) & 0x01ff) as u16)
    }
    #[doc = "Bits 15:16 - Peripheral bank"]
    #[inline(always)]
    pub fn bank(&self) -> BANK_R {
        BANK_R::new(((self.bits >> 15) & 3) as u8)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("PBUS_CTRL")
            .field("manual", &self.manual())
            .field("start", &self.start())
            .field("block", &self.block())
            .field("data", &self.data())
            .field("bank", &self.bank())
            .finish()
    }
}
impl W {
    #[doc = "Bit 0 - Select software control"]
    #[inline(always)]
    pub fn manual(&mut self) -> MANUAL_W<'_, PBUS_CTRL_SPEC> {
        MANUAL_W::new(self, 0)
    }
    #[doc = "Bit 1 - Issue a transfer"]
    #[inline(always)]
    pub fn start(&mut self) -> START_W<'_, PBUS_CTRL_SPEC> {
        START_W::new(self, 1)
    }
    #[doc = "Bits 2:5 - Peripheral number"]
    #[inline(always)]
    pub fn block(&mut self) -> BLOCK_W<'_, PBUS_CTRL_SPEC> {
        BLOCK_W::new(self, 2)
    }
    #[doc = "Bits 6:14 - Nine bit transfer data"]
    #[inline(always)]
    pub fn data(&mut self) -> DATA_W<'_, PBUS_CTRL_SPEC> {
        DATA_W::new(self, 6)
    }
    #[doc = "Bits 15:16 - Peripheral bank"]
    #[inline(always)]
    pub fn bank(&mut self) -> BANK_W<'_, PBUS_CTRL_SPEC> {
        BANK_W::new(self, 15)
    }
}
#[doc = "Analog parallel bus commands\n\nYou can [`read`](crate::Reg::read) this register and get [`pbus_ctrl::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pbus_ctrl::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct PBUS_CTRL_SPEC;
impl crate::RegisterSpec for PBUS_CTRL_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`pbus_ctrl::R`](R) reader structure"]
impl crate::Readable for PBUS_CTRL_SPEC {}
#[doc = "`write(|w| ..)` method takes [`pbus_ctrl::W`](W) writer structure"]
impl crate::Writable for PBUS_CTRL_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets PBUS_CTRL to value 0"]
impl crate::Resettable for PBUS_CTRL_SPEC {}
