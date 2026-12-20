#[doc = "Register `MEM_STATUS%s` reader"]
pub type R = crate::R<MEM_STATUS_SPEC>;
#[doc = "Field `VALUE` reader - Status word"]
pub type VALUE_R = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - Status word"]
    #[inline(always)]
    pub fn value(&self) -> VALUE_R {
        VALUE_R::new(self.bits)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("MEM_STATUS")
            .field("value", &self.value())
            .finish()
    }
}
#[doc = "Front end memory status\n\nYou can [`read`](crate::Reg::read) this register and get [`mem_status::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct MEM_STATUS_SPEC;
impl crate::RegisterSpec for MEM_STATUS_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`mem_status::R`](R) reader structure"]
impl crate::Readable for MEM_STATUS_SPEC {}
#[doc = "`reset()` method sets MEM_STATUS%s to value 0"]
impl crate::Resettable for MEM_STATUS_SPEC {}
