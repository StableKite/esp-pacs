#[doc = "Register `FINE_CLK` reader"]
pub type R = crate::R<FINE_CLK_SPEC>;
#[doc = "Field `REMAINING` reader - Captured half microsecond downcounter"]
pub type REMAINING_R = crate::FieldReader<u16>;
impl R {
    #[doc = "Bits 0:9 - Captured half microsecond downcounter"]
    #[inline(always)]
    pub fn remaining(&self) -> REMAINING_R {
        REMAINING_R::new((self.bits & 0x03ff) as u16)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("FINE_CLK")
            .field("remaining", &self.remaining())
            .finish()
    }
}
#[doc = "Native clock phase\n\nYou can [`read`](crate::Reg::read) this register and get [`fine_clk::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct FINE_CLK_SPEC;
impl crate::RegisterSpec for FINE_CLK_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`fine_clk::R`](R) reader structure"]
impl crate::Readable for FINE_CLK_SPEC {}
#[doc = "`reset()` method sets FINE_CLK to value 0"]
impl crate::Resettable for FINE_CLK_SPEC {}
