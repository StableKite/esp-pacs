#[doc = "Register `EM_UPPER%s` reader"]
pub type R = crate::R<EM_UPPER_SPEC>;
#[doc = "Register `EM_UPPER%s` writer"]
pub type W = crate::W<EM_UPPER_SPEC>;
#[doc = "Field `WORD` reader - Backing RAM word address"]
pub type WORD_R = crate::FieldReader<u32>;
#[doc = "Field `WORD` writer - Backing RAM word address"]
pub type WORD_W<'a, REG> = crate::FieldWriter<'a, REG, 18, u32, crate::Safe>;
#[doc = "Field `OFFSET` reader - Exchange memory word offset"]
pub type OFFSET_R = crate::FieldReader<u16>;
#[doc = "Field `OFFSET` writer - Exchange memory word offset"]
pub type OFFSET_W<'a, REG> = crate::FieldWriter<'a, REG, 14, u16, crate::Safe>;
impl R {
    #[doc = "Bits 0:17 - Backing RAM word address"]
    #[inline(always)]
    pub fn word(&self) -> WORD_R {
        WORD_R::new(self.bits & 0x0003_ffff)
    }
    #[doc = "Bits 18:31 - Exchange memory word offset"]
    #[inline(always)]
    pub fn offset(&self) -> OFFSET_R {
        OFFSET_R::new(((self.bits >> 18) & 0x3fff) as u16)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("EM_UPPER")
            .field("word", &self.word())
            .field("offset", &self.offset())
            .finish()
    }
}
impl W {
    #[doc = "Bits 0:17 - Backing RAM word address"]
    #[inline(always)]
    pub fn word(&mut self) -> WORD_W<'_, EM_UPPER_SPEC> {
        WORD_W::new(self, 0)
    }
    #[doc = "Bits 18:31 - Exchange memory word offset"]
    #[inline(always)]
    pub fn offset(&mut self) -> OFFSET_W<'_, EM_UPPER_SPEC> {
        OFFSET_W::new(self, 18)
    }
}
#[doc = "Exchange memory mapping for entries 27 through 38\n\nYou can [`read`](crate::Reg::read) this register and get [`em_upper::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`em_upper::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct EM_UPPER_SPEC;
impl crate::RegisterSpec for EM_UPPER_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`em_upper::R`](R) reader structure"]
impl crate::Readable for EM_UPPER_SPEC {}
#[doc = "`write(|w| ..)` method takes [`em_upper::W`](W) writer structure"]
impl crate::Writable for EM_UPPER_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets EM_UPPER%s to value 0"]
impl crate::Resettable for EM_UPPER_SPEC {}
