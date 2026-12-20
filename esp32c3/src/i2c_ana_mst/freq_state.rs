#[doc = "Register `FREQ_STATE` reader"]
pub type R = crate::R<FREQ_STATE_SPEC>;
#[doc = "Field `BUSY` reader - The frequency sequence is active"]
pub type BUSY_R = crate::BitReader;
impl R {
    #[doc = "Bit 31 - The frequency sequence is active"]
    #[inline(always)]
    pub fn busy(&self) -> BUSY_R {
        BUSY_R::new(((self.bits >> 31) & 1) != 0)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("FREQ_STATE")
            .field("busy", &self.busy())
            .finish()
    }
}
#[doc = "RF sequence status\n\nYou can [`read`](crate::Reg::read) this register and get [`freq_state::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct FREQ_STATE_SPEC;
impl crate::RegisterSpec for FREQ_STATE_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`freq_state::R`](R) reader structure"]
impl crate::Readable for FREQ_STATE_SPEC {}
#[doc = "`reset()` method sets FREQ_STATE to value 0"]
impl crate::Resettable for FREQ_STATE_SPEC {}
