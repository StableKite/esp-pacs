#[doc = "Register `SAR_CTRL` reader"]
pub type R = crate::R<SAR_CTRL_SPEC>;
#[doc = "Register `SAR_CTRL` writer"]
pub type W = crate::W<SAR_CTRL_SPEC>;
#[doc = "Field `MODE` reader - Conversion mode"]
pub type MODE_R = crate::BitReader;
#[doc = "Field `MODE` writer - Conversion mode"]
pub type MODE_W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `START` reader - Trigger a conversion on a rising edge"]
pub type START_R = crate::BitReader;
#[doc = "Field `START` writer - Trigger a conversion on a rising edge"]
pub type START_W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `DIV` reader - Conversion timing selection"]
pub type DIV_R = crate::FieldReader;
#[doc = "Field `DIV` writer - Conversion timing selection"]
pub type DIV_W<'a, REG> = crate::FieldWriter<'a, REG, 3, u8, crate::Safe>;
#[doc = "Field `ENABLE` reader - Conversion enables"]
pub type ENABLE_R = crate::FieldReader;
#[doc = "Field `ENABLE` writer - Conversion enables"]
pub type ENABLE_W<'a, REG> = crate::FieldWriter<'a, REG, 2, u8, crate::Safe>;
#[doc = "Field `STATE` reader - Idle state is seven"]
pub type STATE_R = crate::FieldReader;
impl R {
    #[doc = "Bit 0 - Conversion mode"]
    #[inline(always)]
    pub fn mode(&self) -> MODE_R {
        MODE_R::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Trigger a conversion on a rising edge"]
    #[inline(always)]
    pub fn start(&self) -> START_R {
        START_R::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:4 - Conversion timing selection"]
    #[inline(always)]
    pub fn div(&self) -> DIV_R {
        DIV_R::new(((self.bits >> 2) & 7) as u8)
    }
    #[doc = "Bits 6:7 - Conversion enables"]
    #[inline(always)]
    pub fn enable(&self) -> ENABLE_R {
        ENABLE_R::new(((self.bits >> 6) & 3) as u8)
    }
    #[doc = "Bits 24:26 - Idle state is seven"]
    #[inline(always)]
    pub fn state(&self) -> STATE_R {
        STATE_R::new(((self.bits >> 24) & 7) as u8)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("SAR_CTRL")
            .field("mode", &self.mode())
            .field("start", &self.start())
            .field("div", &self.div())
            .field("enable", &self.enable())
            .field("state", &self.state())
            .finish()
    }
}
impl W {
    #[doc = "Bit 0 - Conversion mode"]
    #[inline(always)]
    pub fn mode(&mut self) -> MODE_W<'_, SAR_CTRL_SPEC> {
        MODE_W::new(self, 0)
    }
    #[doc = "Bit 1 - Trigger a conversion on a rising edge"]
    #[inline(always)]
    pub fn start(&mut self) -> START_W<'_, SAR_CTRL_SPEC> {
        START_W::new(self, 1)
    }
    #[doc = "Bits 2:4 - Conversion timing selection"]
    #[inline(always)]
    pub fn div(&mut self) -> DIV_W<'_, SAR_CTRL_SPEC> {
        DIV_W::new(self, 2)
    }
    #[doc = "Bits 6:7 - Conversion enables"]
    #[inline(always)]
    pub fn enable(&mut self) -> ENABLE_W<'_, SAR_CTRL_SPEC> {
        ENABLE_W::new(self, 6)
    }
}
#[doc = "Modem SAR conversion control and status\n\nYou can [`read`](crate::Reg::read) this register and get [`sar_ctrl::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`sar_ctrl::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct SAR_CTRL_SPEC;
impl crate::RegisterSpec for SAR_CTRL_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`sar_ctrl::R`](R) reader structure"]
impl crate::Readable for SAR_CTRL_SPEC {}
#[doc = "`write(|w| ..)` method takes [`sar_ctrl::W`](W) writer structure"]
impl crate::Writable for SAR_CTRL_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets SAR_CTRL to value 0"]
impl crate::Resettable for SAR_CTRL_SPEC {}
