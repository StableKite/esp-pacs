#[doc = "Register `FREQ_LAST` reader"]
pub type R = crate::R<FREQ_LAST_SPEC>;
#[doc = "Field `INDEX` reader - Completed channel index"]
pub type INDEX_R = crate::FieldReader;
impl R {
    #[doc = "Bits 17:23 - Completed channel index"]
    #[inline(always)]
    pub fn index(&self) -> INDEX_R {
        INDEX_R::new(((self.bits >> 17) & 0x7f) as u8)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("FREQ_LAST")
            .field("index", &self.index())
            .finish()
    }
}
#[doc = "Last RF channel selected\n\nYou can [`read`](crate::Reg::read) this register and get [`freq_last::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct FREQ_LAST_SPEC;
impl crate::RegisterSpec for FREQ_LAST_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`freq_last::R`](R) reader structure"]
impl crate::Readable for FREQ_LAST_SPEC {}
#[doc = "`reset()` method sets FREQ_LAST to value 0"]
impl crate::Resettable for FREQ_LAST_SPEC {}
