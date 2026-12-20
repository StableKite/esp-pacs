#[doc = "Register `GAIN_INDEX` reader"]
pub type R = crate::R<GAIN_INDEX_SPEC>;
#[doc = "Register `GAIN_INDEX` writer"]
pub type W = crate::W<GAIN_INDEX_SPEC>;
#[doc = "Field `INITIAL` reader - Wi-Fi initial at bit 8"]
pub type INITIAL_R = crate::FieldReader;
#[doc = "Field `INITIAL` writer - Wi-Fi initial at bit 8"]
pub type INITIAL_W<'a, REG> = crate::FieldWriter<'a, REG, 7, u8, crate::Safe>;
#[doc = "Field `CONFIG15` reader - Wi-Fi config15 at bit 15"]
pub type CONFIG15_R = crate::FieldReader;
#[doc = "Field `CONFIG15` writer - Wi-Fi config15 at bit 15"]
pub type CONFIG15_W<'a, REG> = crate::FieldWriter<'a, REG, 8, u8, crate::Safe>;
#[doc = "Field `FORCE` reader - Override gain index"]
pub type FORCE_R = crate::BitReader;
#[doc = "Field `FORCE` writer - Override gain index"]
pub type FORCE_W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `INDEX` reader - Forced gain index"]
pub type INDEX_R = crate::FieldReader;
#[doc = "Field `INDEX` writer - Forced gain index"]
pub type INDEX_W<'a, REG> = crate::FieldWriter<'a, REG, 8, u8, crate::Safe>;
impl R {
    #[doc = "Bits 8:14 - Wi-Fi initial at bit 8"]
    #[inline(always)]
    pub fn initial(&self) -> INITIAL_R {
        INITIAL_R::new(((self.bits >> 8) & 0x7f) as u8)
    }
    #[doc = "Bits 15:22 - Wi-Fi config15 at bit 15"]
    #[inline(always)]
    pub fn config15(&self) -> CONFIG15_R {
        CONFIG15_R::new(((self.bits >> 15) & 0xff) as u8)
    }
    #[doc = "Bit 23 - Override gain index"]
    #[inline(always)]
    pub fn force(&self) -> FORCE_R {
        FORCE_R::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bits 24:31 - Forced gain index"]
    #[inline(always)]
    pub fn index(&self) -> INDEX_R {
        INDEX_R::new(((self.bits >> 24) & 0xff) as u8)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("GAIN_INDEX")
            .field("initial", &self.initial())
            .field("config15", &self.config15())
            .field("force", &self.force())
            .field("index", &self.index())
            .finish()
    }
}
impl W {
    #[doc = "Bits 8:14 - Wi-Fi initial at bit 8"]
    #[inline(always)]
    pub fn initial(&mut self) -> INITIAL_W<'_, GAIN_INDEX_SPEC> {
        INITIAL_W::new(self, 8)
    }
    #[doc = "Bits 15:22 - Wi-Fi config15 at bit 15"]
    #[inline(always)]
    pub fn config15(&mut self) -> CONFIG15_W<'_, GAIN_INDEX_SPEC> {
        CONFIG15_W::new(self, 15)
    }
    #[doc = "Bit 23 - Override gain index"]
    #[inline(always)]
    pub fn force(&mut self) -> FORCE_W<'_, GAIN_INDEX_SPEC> {
        FORCE_W::new(self, 23)
    }
    #[doc = "Bits 24:31 - Forced gain index"]
    #[inline(always)]
    pub fn index(&mut self) -> INDEX_W<'_, GAIN_INDEX_SPEC> {
        INDEX_W::new(self, 24)
    }
}
#[doc = "Receiver gain selection\n\nYou can [`read`](crate::Reg::read) this register and get [`gain_index::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gain_index::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct GAIN_INDEX_SPEC;
impl crate::RegisterSpec for GAIN_INDEX_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`gain_index::R`](R) reader structure"]
impl crate::Readable for GAIN_INDEX_SPEC {}
#[doc = "`write(|w| ..)` method takes [`gain_index::W`](W) writer structure"]
impl crate::Writable for GAIN_INDEX_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets GAIN_INDEX to value 0"]
impl crate::Resettable for GAIN_INDEX_SPEC {}
