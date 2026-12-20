#[doc = "Register `FREQ_CTRL` reader"]
pub type R = crate::R<FREQ_CTRL_SPEC>;
#[doc = "Register `FREQ_CTRL` writer"]
pub type W = crate::W<FREQ_CTRL_SPEC>;
#[doc = "Field `ADDR` reader - Table word address"]
pub type ADDR_R = crate::FieldReader;
#[doc = "Field `ADDR` writer - Table word address"]
pub type ADDR_W<'a, REG> = crate::FieldWriter<'a, REG, 8, u8, crate::Safe>;
#[doc = "Field `START` reader - Trigger the selected RF channel sequence"]
pub type START_R = crate::BitReader;
#[doc = "Field `START` writer - Trigger the selected RF channel sequence"]
pub type START_W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `WR` reader - Write the table word"]
pub type WR_R = crate::BitReader;
#[doc = "Field `WR` writer - Write the table word"]
pub type WR_W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `COUNT` reader - Number of operations"]
pub type COUNT_R = crate::FieldReader;
#[doc = "Field `COUNT` writer - Number of operations"]
pub type COUNT_W<'a, REG> = crate::FieldWriter<'a, REG, 5, u8, crate::Safe>;
#[doc = "Field `WAIT1` reader - First sequence delay"]
pub type WAIT1_R = crate::FieldReader;
#[doc = "Field `WAIT1` writer - First sequence delay"]
pub type WAIT1_W<'a, REG> = crate::FieldWriter<'a, REG, 4, u8, crate::Safe>;
#[doc = "Field `WAIT2` reader - Second sequence delay"]
pub type WAIT2_R = crate::FieldReader;
#[doc = "Field `WAIT2` writer - Second sequence delay"]
pub type WAIT2_W<'a, REG> = crate::FieldWriter<'a, REG, 4, u8, crate::Safe>;
#[doc = "Field `EN` reader - Enable the frequency sequencer"]
pub type EN_R = crate::BitReader;
#[doc = "Field `EN` writer - Enable the frequency sequencer"]
pub type EN_W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `DIS` reader - Inhibit hardware frequency changes"]
pub type DIS_R = crate::BitReader;
#[doc = "Field `DIS` writer - Inhibit hardware frequency changes"]
pub type DIS_W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `MODE` reader - Sequence mode"]
pub type MODE_R = crate::BitReader;
#[doc = "Field `MODE` writer - Sequence mode"]
pub type MODE_W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ACTIVE` reader - Enable RF table operation"]
pub type ACTIVE_R = crate::BitReader;
#[doc = "Field `ACTIVE` writer - Enable RF table operation"]
pub type ACTIVE_W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:7 - Table word address"]
    #[inline(always)]
    pub fn addr(&self) -> ADDR_R {
        ADDR_R::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bit 8 - Trigger the selected RF channel sequence"]
    #[inline(always)]
    pub fn start(&self) -> START_R {
        START_R::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Write the table word"]
    #[inline(always)]
    pub fn wr(&self) -> WR_R {
        WR_R::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bits 10:14 - Number of operations"]
    #[inline(always)]
    pub fn count(&self) -> COUNT_R {
        COUNT_R::new(((self.bits >> 10) & 0x1f) as u8)
    }
    #[doc = "Bits 16:19 - First sequence delay"]
    #[inline(always)]
    pub fn wait1(&self) -> WAIT1_R {
        WAIT1_R::new(((self.bits >> 16) & 0x0f) as u8)
    }
    #[doc = "Bits 20:23 - Second sequence delay"]
    #[inline(always)]
    pub fn wait2(&self) -> WAIT2_R {
        WAIT2_R::new(((self.bits >> 20) & 0x0f) as u8)
    }
    #[doc = "Bit 24 - Enable the frequency sequencer"]
    #[inline(always)]
    pub fn en(&self) -> EN_R {
        EN_R::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25 - Inhibit hardware frequency changes"]
    #[inline(always)]
    pub fn dis(&self) -> DIS_R {
        DIS_R::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 29 - Sequence mode"]
    #[inline(always)]
    pub fn mode(&self) -> MODE_R {
        MODE_R::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30 - Enable RF table operation"]
    #[inline(always)]
    pub fn active(&self) -> ACTIVE_R {
        ACTIVE_R::new(((self.bits >> 30) & 1) != 0)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("FREQ_CTRL")
            .field("addr", &self.addr())
            .field("start", &self.start())
            .field("wr", &self.wr())
            .field("count", &self.count())
            .field("wait1", &self.wait1())
            .field("wait2", &self.wait2())
            .field("en", &self.en())
            .field("dis", &self.dis())
            .field("mode", &self.mode())
            .field("active", &self.active())
            .finish()
    }
}
impl W {
    #[doc = "Bits 0:7 - Table word address"]
    #[inline(always)]
    pub fn addr(&mut self) -> ADDR_W<'_, FREQ_CTRL_SPEC> {
        ADDR_W::new(self, 0)
    }
    #[doc = "Bit 8 - Trigger the selected RF channel sequence"]
    #[inline(always)]
    pub fn start(&mut self) -> START_W<'_, FREQ_CTRL_SPEC> {
        START_W::new(self, 8)
    }
    #[doc = "Bit 9 - Write the table word"]
    #[inline(always)]
    pub fn wr(&mut self) -> WR_W<'_, FREQ_CTRL_SPEC> {
        WR_W::new(self, 9)
    }
    #[doc = "Bits 10:14 - Number of operations"]
    #[inline(always)]
    pub fn count(&mut self) -> COUNT_W<'_, FREQ_CTRL_SPEC> {
        COUNT_W::new(self, 10)
    }
    #[doc = "Bits 16:19 - First sequence delay"]
    #[inline(always)]
    pub fn wait1(&mut self) -> WAIT1_W<'_, FREQ_CTRL_SPEC> {
        WAIT1_W::new(self, 16)
    }
    #[doc = "Bits 20:23 - Second sequence delay"]
    #[inline(always)]
    pub fn wait2(&mut self) -> WAIT2_W<'_, FREQ_CTRL_SPEC> {
        WAIT2_W::new(self, 20)
    }
    #[doc = "Bit 24 - Enable the frequency sequencer"]
    #[inline(always)]
    pub fn en(&mut self) -> EN_W<'_, FREQ_CTRL_SPEC> {
        EN_W::new(self, 24)
    }
    #[doc = "Bit 25 - Inhibit hardware frequency changes"]
    #[inline(always)]
    pub fn dis(&mut self) -> DIS_W<'_, FREQ_CTRL_SPEC> {
        DIS_W::new(self, 25)
    }
    #[doc = "Bit 29 - Sequence mode"]
    #[inline(always)]
    pub fn mode(&mut self) -> MODE_W<'_, FREQ_CTRL_SPEC> {
        MODE_W::new(self, 29)
    }
    #[doc = "Bit 30 - Enable RF table operation"]
    #[inline(always)]
    pub fn active(&mut self) -> ACTIVE_W<'_, FREQ_CTRL_SPEC> {
        ACTIVE_W::new(self, 30)
    }
}
#[doc = "RF frequency table and sequence control\n\nYou can [`read`](crate::Reg::read) this register and get [`freq_ctrl::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`freq_ctrl::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct FREQ_CTRL_SPEC;
impl crate::RegisterSpec for FREQ_CTRL_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`freq_ctrl::R`](R) reader structure"]
impl crate::Readable for FREQ_CTRL_SPEC {}
#[doc = "`write(|w| ..)` method takes [`freq_ctrl::W`](W) writer structure"]
impl crate::Writable for FREQ_CTRL_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets FREQ_CTRL to value 0"]
impl crate::Resettable for FREQ_CTRL_SPEC {}
