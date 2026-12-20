#[doc = "Register `FREQ_CHANNEL` reader"]
pub type R = crate::R<FREQ_CHANNEL_SPEC>;
#[doc = "Register `FREQ_CHANNEL` writer"]
pub type W = crate::W<FREQ_CHANNEL_SPEC>;
#[doc = "Field `INDEX` reader - Channel index"]
pub type INDEX_R = crate::FieldReader;
#[doc = "Field `INDEX` writer - Channel index"]
pub type INDEX_W<'a, REG> = crate::FieldWriter<'a, REG, 8, u8, crate::Safe>;
impl R {
    #[doc = "Bits 20:27 - Channel index"]
    #[inline(always)]
    pub fn index(&self) -> INDEX_R {
        INDEX_R::new(((self.bits >> 20) & 0xff) as u8)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("FREQ_CHANNEL")
            .field("index", &self.index())
            .finish()
    }
}
impl W {
    #[doc = "Bits 20:27 - Channel index"]
    #[inline(always)]
    pub fn index(&mut self) -> INDEX_W<'_, FREQ_CHANNEL_SPEC> {
        INDEX_W::new(self, 20)
    }
}
#[doc = "Software RF frequency selection\n\nYou can [`read`](crate::Reg::read) this register and get [`freq_channel::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`freq_channel::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct FREQ_CHANNEL_SPEC;
impl crate::RegisterSpec for FREQ_CHANNEL_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`freq_channel::R`](R) reader structure"]
impl crate::Readable for FREQ_CHANNEL_SPEC {}
#[doc = "`write(|w| ..)` method takes [`freq_channel::W`](W) writer structure"]
impl crate::Writable for FREQ_CHANNEL_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets FREQ_CHANNEL to value 0"]
impl crate::Resettable for FREQ_CHANNEL_SPEC {}
