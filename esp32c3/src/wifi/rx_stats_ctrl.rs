#[doc = "Register `RX_STATS_CTRL` reader"]
pub type R = crate::R<RX_STATS_CTRL_SPEC>;
#[doc = "Register `RX_STATS_CTRL` writer"]
pub type W = crate::W<RX_STATS_CTRL_SPEC>;
#[doc = "Field `OPTION1` reader - Configuration at bit 1"]
pub type OPTION1_R = crate::BitReader;
#[doc = "Field `OPTION1` writer - Configuration at bit 1"]
pub type OPTION1_W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 1 - Configuration at bit 1"]
    #[inline(always)]
    pub fn option1(&self) -> OPTION1_R {
        OPTION1_R::new(((self.bits >> 1) & 1) != 0)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("RX_STATS_CTRL")
            .field("option1", &self.option1())
            .finish()
    }
}
impl W {
    #[doc = "Bit 1 - Configuration at bit 1"]
    #[inline(always)]
    pub fn option1(&mut self) -> OPTION1_W<'_, RX_STATS_CTRL_SPEC> {
        OPTION1_W::new(self, 1)
    }
}
#[doc = "MAC configuration at 0x2b8\n\nYou can [`read`](crate::Reg::read) this register and get [`rx_stats_ctrl::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rx_stats_ctrl::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RX_STATS_CTRL_SPEC;
impl crate::RegisterSpec for RX_STATS_CTRL_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rx_stats_ctrl::R`](R) reader structure"]
impl crate::Readable for RX_STATS_CTRL_SPEC {}
#[doc = "`write(|w| ..)` method takes [`rx_stats_ctrl::W`](W) writer structure"]
impl crate::Writable for RX_STATS_CTRL_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets RX_STATS_CTRL to value 0"]
impl crate::Resettable for RX_STATS_CTRL_SPEC {}
