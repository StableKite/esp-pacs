#[doc = "Register `CHANNEL_POWER` reader"]
pub type R = crate::R<CHANNEL_POWER_SPEC>;
#[doc = "Field `VALUE` reader - Signed channel power code"]
pub type VALUE_R = crate::FieldReader;
impl R {
    #[doc = "Bits 0:7 - Signed channel power code"]
    #[inline(always)]
    pub fn value(&self) -> VALUE_R {
        VALUE_R::new((self.bits & 0xff) as u8)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("CHANNEL_POWER")
            .field("value", &self.value())
            .finish()
    }
}
#[doc = "Bluetooth channel power readout\n\nYou can [`read`](crate::Reg::read) this register and get [`channel_power::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CHANNEL_POWER_SPEC;
impl crate::RegisterSpec for CHANNEL_POWER_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`channel_power::R`](R) reader structure"]
impl crate::Readable for CHANNEL_POWER_SPEC {}
#[doc = "`reset()` method sets CHANNEL_POWER to value 0"]
impl crate::Resettable for CHANNEL_POWER_SPEC {}
