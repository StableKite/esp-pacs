#[doc = "Register `TX_TABLE` reader"]
pub type R = crate::R<TX_TABLE_SPEC>;
#[doc = "Field `BASE` reader - First Wi-Fi transmit gain entry"]
pub type BASE_R = crate::FieldReader;
impl R {
    #[doc = "Bits 18:25 - First Wi-Fi transmit gain entry"]
    #[inline(always)]
    pub fn base(&self) -> BASE_R {
        BASE_R::new(((self.bits >> 18) & 0xff) as u8)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("TX_TABLE")
            .field("base", &self.base())
            .finish()
    }
}
#[doc = "Transmit gain memory selection\n\nYou can [`read`](crate::Reg::read) this register and get [`tx_table::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TX_TABLE_SPEC;
impl crate::RegisterSpec for TX_TABLE_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`tx_table::R`](R) reader structure"]
impl crate::Readable for TX_TABLE_SPEC {}
#[doc = "`reset()` method sets TX_TABLE to value 0"]
impl crate::Resettable for TX_TABLE_SPEC {}
