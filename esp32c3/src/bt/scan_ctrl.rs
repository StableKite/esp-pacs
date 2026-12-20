#[doc = "Register `SCAN_CTRL` reader"]
pub type R = crate::R<SCAN_CTRL_SPEC>;
#[doc = "Register `SCAN_CTRL` writer"]
pub type W = crate::W<SCAN_CTRL_SPEC>;
#[doc = "Field `OPTION12` reader - Link layer option at bit 12"]
pub type OPTION12_R = crate::BitReader;
#[doc = "Field `OPTION12` writer - Link layer option at bit 12"]
pub type OPTION12_W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 12 - Link layer option at bit 12"]
    #[inline(always)]
    pub fn option12(&self) -> OPTION12_R {
        OPTION12_R::new(((self.bits >> 12) & 1) != 0)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("SCAN_CTRL")
            .field("option12", &self.option12())
            .finish()
    }
}
impl W {
    #[doc = "Bit 12 - Link layer option at bit 12"]
    #[inline(always)]
    pub fn option12(&mut self) -> OPTION12_W<'_, SCAN_CTRL_SPEC> {
        OPTION12_W::new(self, 12)
    }
}
#[doc = "Scan configuration\n\nYou can [`read`](crate::Reg::read) this register and get [`scan_ctrl::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`scan_ctrl::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct SCAN_CTRL_SPEC;
impl crate::RegisterSpec for SCAN_CTRL_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`scan_ctrl::R`](R) reader structure"]
impl crate::Readable for SCAN_CTRL_SPEC {}
#[doc = "`write(|w| ..)` method takes [`scan_ctrl::W`](W) writer structure"]
impl crate::Writable for SCAN_CTRL_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets SCAN_CTRL to value 0"]
impl crate::Resettable for SCAN_CTRL_SPEC {}
