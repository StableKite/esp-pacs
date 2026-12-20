#[doc = "Register `MEM_CTRL` reader"]
pub type R = crate::R<MEM_CTRL_SPEC>;
#[doc = "Register `MEM_CTRL` writer"]
pub type W = crate::W<MEM_CTRL_SPEC>;
#[doc = "Field `BYTE_EN` reader - Gain memory byte enables"]
pub type BYTE_EN_R = crate::FieldReader;
#[doc = "Field `BYTE_EN` writer - Gain memory byte enables"]
pub type BYTE_EN_W<'a, REG> = crate::FieldWriter<'a, REG, 8, u8, crate::Safe>;
#[doc = "Field `INDEX` reader - Table address"]
pub type INDEX_R = crate::FieldReader;
#[doc = "Field `INDEX` writer - Table address"]
pub type INDEX_W<'a, REG> = crate::FieldWriter<'a, REG, 8, u8, crate::Safe>;
#[doc = "Field `GAIN_WR` reader - Write gain entry"]
pub type GAIN_WR_R = crate::BitReader;
#[doc = "Field `GAIN_WR` writer - Write gain entry"]
pub type GAIN_WR_W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `PBUS_WR` reader - Write parallel bus command"]
pub type PBUS_WR_R = crate::BitReader;
#[doc = "Field `PBUS_WR` writer - Write parallel bus command"]
pub type PBUS_WR_W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:7 - Gain memory byte enables"]
    #[inline(always)]
    pub fn byte_en(&self) -> BYTE_EN_R {
        BYTE_EN_R::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15 - Table address"]
    #[inline(always)]
    pub fn index(&self) -> INDEX_R {
        INDEX_R::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bit 16 - Write gain entry"]
    #[inline(always)]
    pub fn gain_wr(&self) -> GAIN_WR_R {
        GAIN_WR_R::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - Write parallel bus command"]
    #[inline(always)]
    pub fn pbus_wr(&self) -> PBUS_WR_R {
        PBUS_WR_R::new(((self.bits >> 17) & 1) != 0)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("MEM_CTRL")
            .field("byte_en", &self.byte_en())
            .field("index", &self.index())
            .field("gain_wr", &self.gain_wr())
            .field("pbus_wr", &self.pbus_wr())
            .finish()
    }
}
impl W {
    #[doc = "Bits 0:7 - Gain memory byte enables"]
    #[inline(always)]
    pub fn byte_en(&mut self) -> BYTE_EN_W<'_, MEM_CTRL_SPEC> {
        BYTE_EN_W::new(self, 0)
    }
    #[doc = "Bits 8:15 - Table address"]
    #[inline(always)]
    pub fn index(&mut self) -> INDEX_W<'_, MEM_CTRL_SPEC> {
        INDEX_W::new(self, 8)
    }
    #[doc = "Bit 16 - Write gain entry"]
    #[inline(always)]
    pub fn gain_wr(&mut self) -> GAIN_WR_W<'_, MEM_CTRL_SPEC> {
        GAIN_WR_W::new(self, 16)
    }
    #[doc = "Bit 17 - Write parallel bus command"]
    #[inline(always)]
    pub fn pbus_wr(&mut self) -> PBUS_WR_W<'_, MEM_CTRL_SPEC> {
        PBUS_WR_W::new(self, 17)
    }
}
#[doc = "Gain and parallel bus memory access\n\nYou can [`read`](crate::Reg::read) this register and get [`mem_ctrl::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`mem_ctrl::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct MEM_CTRL_SPEC;
impl crate::RegisterSpec for MEM_CTRL_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`mem_ctrl::R`](R) reader structure"]
impl crate::Readable for MEM_CTRL_SPEC {}
#[doc = "`write(|w| ..)` method takes [`mem_ctrl::W`](W) writer structure"]
impl crate::Writable for MEM_CTRL_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets MEM_CTRL to value 0"]
impl crate::Resettable for MEM_CTRL_SPEC {}
