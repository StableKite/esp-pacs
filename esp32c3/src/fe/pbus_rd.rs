#[doc = "Register `PBUS_RD%s` reader"]
pub type R = crate::R<PBUS_RD_SPEC>;
#[doc = "Field `VALUE` reader - Packed peripheral values"]
pub type VALUE_R = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - Packed peripheral values"]
    #[inline(always)]
    pub fn value(&self) -> VALUE_R {
        VALUE_R::new(self.bits)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("PBUS_RD")
            .field("value", &self.value())
            .finish()
    }
}
#[doc = "Parallel bus readback\n\nYou can [`read`](crate::Reg::read) this register and get [`pbus_rd::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct PBUS_RD_SPEC;
impl crate::RegisterSpec for PBUS_RD_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`pbus_rd::R`](R) reader structure"]
impl crate::Readable for PBUS_RD_SPEC {}
#[doc = "`reset()` method sets PBUS_RD%s to value 0"]
impl crate::Resettable for PBUS_RD_SPEC {}
