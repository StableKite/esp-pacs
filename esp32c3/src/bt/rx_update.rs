#[doc = "Register `RX_UPDATE` reader"]
pub type R = crate::R<RX_UPDATE_SPEC>;
#[doc = "Field `OFFSET` reader - Receive descriptor byte offset"]
pub type OFFSET_R = crate::FieldReader<u16>;
#[doc = "Field `PENDING` reader - Update pending"]
pub type PENDING_R = crate::BitReader;
impl R {
    #[doc = "Bits 0:14 - Receive descriptor byte offset"]
    #[inline(always)]
    pub fn offset(&self) -> OFFSET_R {
        OFFSET_R::new((self.bits & 0x7fff) as u16)
    }
    #[doc = "Bit 15 - Update pending"]
    #[inline(always)]
    pub fn pending(&self) -> PENDING_R {
        PENDING_R::new(((self.bits >> 15) & 1) != 0)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("RX_UPDATE")
            .field("offset", &self.offset())
            .field("pending", &self.pending())
            .finish()
    }
}
#[doc = "Receive descriptor update\n\nYou can [`read`](crate::Reg::read) this register and get [`rx_update::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RX_UPDATE_SPEC;
impl crate::RegisterSpec for RX_UPDATE_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rx_update::R`](R) reader structure"]
impl crate::Readable for RX_UPDATE_SPEC {}
#[doc = "`reset()` method sets RX_UPDATE to value 0"]
impl crate::Resettable for RX_UPDATE_SPEC {}
