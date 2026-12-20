#[doc = "Register `SAR_MUX` reader"]
pub type R = crate::R<SAR_MUX_SPEC>;
#[doc = "Register `SAR_MUX` writer"]
pub type W = crate::W<SAR_MUX_SPEC>;
#[doc = "Field `BG` reader - Enable the SAR background path"]
pub type BG_R = crate::BitReader;
#[doc = "Field `BG` writer - Enable the SAR background path"]
pub type BG_W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `SOURCE` reader - SAR measurement source"]
pub type SOURCE_R = crate::FieldReader;
#[doc = "Field `SOURCE` writer - SAR measurement source"]
pub type SOURCE_W<'a, REG> = crate::FieldWriter<'a, REG, 2, u8, crate::Safe>;
#[doc = "Field `MODE` reader - SAR input mode"]
pub type MODE_R = crate::BitReader;
#[doc = "Field `MODE` writer - SAR input mode"]
pub type MODE_W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CONFIG` reader - SAR path configuration"]
pub type CONFIG_R = crate::FieldReader<u16>;
#[doc = "Field `CONFIG` writer - SAR path configuration"]
pub type CONFIG_W<'a, REG> = crate::FieldWriter<'a, REG, 16, u16, crate::Safe>;
impl R {
    #[doc = "Bit 1 - Enable the SAR background path"]
    #[inline(always)]
    pub fn bg(&self) -> BG_R {
        BG_R::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 3:4 - SAR measurement source"]
    #[inline(always)]
    pub fn source(&self) -> SOURCE_R {
        SOURCE_R::new(((self.bits >> 3) & 3) as u8)
    }
    #[doc = "Bit 5 - SAR input mode"]
    #[inline(always)]
    pub fn mode(&self) -> MODE_R {
        MODE_R::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bits 8:23 - SAR path configuration"]
    #[inline(always)]
    pub fn config(&self) -> CONFIG_R {
        CONFIG_R::new(((self.bits >> 8) & 0xffff) as u16)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("SAR_MUX")
            .field("bg", &self.bg())
            .field("source", &self.source())
            .field("mode", &self.mode())
            .field("config", &self.config())
            .finish()
    }
}
impl W {
    #[doc = "Bit 1 - Enable the SAR background path"]
    #[inline(always)]
    pub fn bg(&mut self) -> BG_W<'_, SAR_MUX_SPEC> {
        BG_W::new(self, 1)
    }
    #[doc = "Bits 3:4 - SAR measurement source"]
    #[inline(always)]
    pub fn source(&mut self) -> SOURCE_W<'_, SAR_MUX_SPEC> {
        SOURCE_W::new(self, 3)
    }
    #[doc = "Bit 5 - SAR input mode"]
    #[inline(always)]
    pub fn mode(&mut self) -> MODE_W<'_, SAR_MUX_SPEC> {
        MODE_W::new(self, 5)
    }
    #[doc = "Bits 8:23 - SAR path configuration"]
    #[inline(always)]
    pub fn config(&mut self) -> CONFIG_W<'_, SAR_MUX_SPEC> {
        CONFIG_W::new(self, 8)
    }
}
#[doc = "Modem SAR input selection\n\nYou can [`read`](crate::Reg::read) this register and get [`sar_mux::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`sar_mux::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct SAR_MUX_SPEC;
impl crate::RegisterSpec for SAR_MUX_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`sar_mux::R`](R) reader structure"]
impl crate::Readable for SAR_MUX_SPEC {}
#[doc = "`write(|w| ..)` method takes [`sar_mux::W`](W) writer structure"]
impl crate::Writable for SAR_MUX_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets SAR_MUX to value 0"]
impl crate::Resettable for SAR_MUX_SPEC {}
