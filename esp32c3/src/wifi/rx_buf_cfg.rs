#[doc = "Register `RX_BUF_CFG` reader"]
pub type R = crate::R<RX_BUF_CFG_SPEC>;
#[doc = "Register `RX_BUF_CFG` writer"]
pub type W = crate::W<RX_BUF_CFG_SPEC>;
#[doc = "Field `CONFIG0` reader - Receive configuration at bit 0"]
pub type CONFIG0_R = crate::FieldReader;
#[doc = "Field `CONFIG0` writer - Receive configuration at bit 0"]
pub type CONFIG0_W<'a, REG> = crate::FieldWriter<'a, REG, 8, u8, crate::Safe>;
impl R {
    #[doc = "Bits 0:7 - Receive configuration at bit 0"]
    #[inline(always)]
    pub fn config0(&self) -> CONFIG0_R {
        CONFIG0_R::new((self.bits & 0xff) as u8)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("RX_BUF_CFG")
            .field("config0", &self.config0())
            .finish()
    }
}
impl W {
    #[doc = "Bits 0:7 - Receive configuration at bit 0"]
    #[inline(always)]
    pub fn config0(&mut self) -> CONFIG0_W<'_, RX_BUF_CFG_SPEC> {
        CONFIG0_W::new(self, 0)
    }
}
#[doc = "Receive buffer configuration\n\nYou can [`read`](crate::Reg::read) this register and get [`rx_buf_cfg::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rx_buf_cfg::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RX_BUF_CFG_SPEC;
impl crate::RegisterSpec for RX_BUF_CFG_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rx_buf_cfg::R`](R) reader structure"]
impl crate::Readable for RX_BUF_CFG_SPEC {}
#[doc = "`write(|w| ..)` method takes [`rx_buf_cfg::W`](W) writer structure"]
impl crate::Writable for RX_BUF_CFG_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets RX_BUF_CFG to value 0"]
impl crate::Resettable for RX_BUF_CFG_SPEC {}
