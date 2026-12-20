#[doc = "Register `FREQ_RDATA` reader"]
pub type R = crate::R<FREQ_RDATA_SPEC>;
#[doc = "Field `DATA` reader - Packed values"]
pub type DATA_R = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - Packed values"]
    #[inline(always)]
    pub fn data(&self) -> DATA_R {
        DATA_R::new(self.bits)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("FREQ_RDATA")
            .field("data", &self.data())
            .finish()
    }
}
#[doc = "RF frequency table read data\n\nYou can [`read`](crate::Reg::read) this register and get [`freq_rdata::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct FREQ_RDATA_SPEC;
impl crate::RegisterSpec for FREQ_RDATA_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`freq_rdata::R`](R) reader structure"]
impl crate::Readable for FREQ_RDATA_SPEC {}
#[doc = "`reset()` method sets FREQ_RDATA to value 0"]
impl crate::Resettable for FREQ_RDATA_SPEC {}
