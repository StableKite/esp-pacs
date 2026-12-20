#[doc = "Register `GAIN_TABLE` reader"]
pub type R = crate::R<GAIN_TABLE_SPEC>;
#[doc = "Field `LEVELS` reader - Receive gain reference levels"]
pub type LEVELS_R = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - Receive gain reference levels"]
    #[inline(always)]
    pub fn levels(&self) -> LEVELS_R {
        LEVELS_R::new(self.bits)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("GAIN_TABLE")
            .field("levels", &self.levels())
            .finish()
    }
}
#[doc = "Receiver gain table\n\nYou can [`read`](crate::Reg::read) this register and get [`gain_table::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct GAIN_TABLE_SPEC;
impl crate::RegisterSpec for GAIN_TABLE_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`gain_table::R`](R) reader structure"]
impl crate::Readable for GAIN_TABLE_SPEC {}
#[doc = "`reset()` method sets GAIN_TABLE to value 0"]
impl crate::Resettable for GAIN_TABLE_SPEC {}
