#[doc = "Register `RX_DESC` reader"]
pub type R = crate::R<RX_DESC_SPEC>;
#[doc = "Register `RX_DESC` writer"]
pub type W = crate::W<RX_DESC_SPEC>;
#[doc = "Field `OFFSET` reader - Byte offset in exchange memory"]
pub type OFFSET_R = crate::FieldReader<u16>;
#[doc = "Field `OFFSET` writer - Byte offset in exchange memory"]
pub type OFFSET_W<'a, REG> = crate::FieldWriter<'a, REG, 15, u16, crate::Safe>;
impl R {
    #[doc = "Bits 0:14 - Byte offset in exchange memory"]
    #[inline(always)]
    pub fn offset(&self) -> OFFSET_R {
        OFFSET_R::new((self.bits & 0x7fff) as u16)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("RX_DESC")
            .field("offset", &self.offset())
            .finish()
    }
}
impl W {
    #[doc = "Bits 0:14 - Byte offset in exchange memory"]
    #[inline(always)]
    pub fn offset(&mut self) -> OFFSET_W<'_, RX_DESC_SPEC> {
        OFFSET_W::new(self, 0)
    }
}
#[doc = "Current receive descriptor\n\nYou can [`read`](crate::Reg::read) this register and get [`rx_desc::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rx_desc::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RX_DESC_SPEC;
impl crate::RegisterSpec for RX_DESC_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rx_desc::R`](R) reader structure"]
impl crate::Readable for RX_DESC_SPEC {}
#[doc = "`write(|w| ..)` method takes [`rx_desc::W`](W) writer structure"]
impl crate::Writable for RX_DESC_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets RX_DESC to value 0"]
impl crate::Resettable for RX_DESC_SPEC {}
