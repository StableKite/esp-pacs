#[doc = "Register `LINK_VERSION` reader"]
pub type R = crate::R<LINK_VERSION_SPEC>;
#[doc = "Field `VERSION` reader - Hardware revision"]
pub type VERSION_R = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - Hardware revision"]
    #[inline(always)]
    pub fn version(&self) -> VERSION_R {
        VERSION_R::new(self.bits)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("LINK_VERSION")
            .field("version", &self.version())
            .finish()
    }
}
#[doc = "Bluetooth link layer hardware revision\n\nYou can [`read`](crate::Reg::read) this register and get [`link_version::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct LINK_VERSION_SPEC;
impl crate::RegisterSpec for LINK_VERSION_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`link_version::R`](R) reader structure"]
impl crate::Readable for LINK_VERSION_SPEC {}
#[doc = "`reset()` method sets LINK_VERSION to value 0"]
impl crate::Resettable for LINK_VERSION_SPEC {}
