#[doc = "Register `ANA_CONFIG` reader"]
pub type R = crate::R<ANA_CONFIG_SPEC>;
#[doc = "Register `ANA_CONFIG` writer"]
pub type W = crate::W<ANA_CONFIG_SPEC>;
#[doc = "Field `SDM_RD_DIS` reader - Disable analog readback from RF PLL sigma-delta block 0x63"]
pub type SDM_RD_DIS_R = crate::BitReader;
#[doc = "Field `SDM_RD_DIS` writer - Disable analog readback from RF PLL sigma-delta block 0x63"]
pub type SDM_RD_DIS_W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `FILTER_RD_DIS` reader - Disable analog readback from filter block 0x67"]
pub type FILTER_RD_DIS_R = crate::BitReader;
#[doc = "Field `FILTER_RD_DIS` writer - Disable analog readback from filter block 0x67"]
pub type FILTER_RD_DIS_W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `RFPLL_RD_DIS` reader - Disable analog readback from RF PLL block 0x62"]
pub type RFPLL_RD_DIS_R = crate::BitReader;
#[doc = "Field `RFPLL_RD_DIS` writer - Disable analog readback from RF PLL block 0x62"]
pub type RFPLL_RD_DIS_W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `TXRF_RD_DIS` reader - Disable analog readback from TX RF block 0x6B"]
pub type TXRF_RD_DIS_R = crate::BitReader;
#[doc = "Field `TXRF_RD_DIS` writer - Disable analog readback from TX RF block 0x6B"]
pub type TXRF_RD_DIS_W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `BIAS_RD_DIS` reader - Disable analog readback from BIAS"]
pub type BIAS_RD_DIS_R = crate::BitReader;
#[doc = "Field `BIAS_RD_DIS` writer - Disable analog readback from BIAS"]
pub type BIAS_RD_DIS_W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `SAR_FORCE_PU` reader - ?"]
pub type SAR_FORCE_PU_R = crate::BitReader;
#[doc = "Field `SAR_FORCE_PU` writer - ?"]
pub type SAR_FORCE_PU_W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `BBPLL_PD` reader - Clear to enable BBPLL"]
pub type BBPLL_PD_R = crate::BitReader;
#[doc = "Field `BBPLL_PD` writer - Clear to enable BBPLL"]
pub type BBPLL_PD_W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `SAR_FORCE_PD` reader - ?"]
pub type SAR_FORCE_PD_R = crate::BitReader;
#[doc = "Field `SAR_FORCE_PD` writer - ?"]
pub type SAR_FORCE_PD_W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ULP_CAL_RD_DIS` reader - Disable analog readback from ULP calibration"]
pub type ULP_CAL_RD_DIS_R = crate::BitReader;
#[doc = "Field `ULP_CAL_RD_DIS` writer - Disable analog readback from ULP calibration"]
pub type ULP_CAL_RD_DIS_W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 9 - Disable analog readback from RF PLL sigma-delta block 0x63"]
    #[inline(always)]
    pub fn sdm_rd_dis(&self) -> SDM_RD_DIS_R {
        SDM_RD_DIS_R::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - Disable analog readback from filter block 0x67"]
    #[inline(always)]
    pub fn filter_rd_dis(&self) -> FILTER_RD_DIS_R {
        FILTER_RD_DIS_R::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - Disable analog readback from RF PLL block 0x62"]
    #[inline(always)]
    pub fn rfpll_rd_dis(&self) -> RFPLL_RD_DIS_R {
        RFPLL_RD_DIS_R::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - Disable analog readback from TX RF block 0x6B"]
    #[inline(always)]
    pub fn txrf_rd_dis(&self) -> TXRF_RD_DIS_R {
        TXRF_RD_DIS_R::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - Disable analog readback from BIAS"]
    #[inline(always)]
    pub fn bias_rd_dis(&self) -> BIAS_RD_DIS_R {
        BIAS_RD_DIS_R::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 16 - ?"]
    #[inline(always)]
    pub fn sar_force_pu(&self) -> SAR_FORCE_PU_R {
        SAR_FORCE_PU_R::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - Clear to enable BBPLL"]
    #[inline(always)]
    pub fn bbpll_pd(&self) -> BBPLL_PD_R {
        BBPLL_PD_R::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18 - ?"]
    #[inline(always)]
    pub fn sar_force_pd(&self) -> SAR_FORCE_PD_R {
        SAR_FORCE_PD_R::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 22 - Disable analog readback from ULP calibration"]
    #[inline(always)]
    pub fn ulp_cal_rd_dis(&self) -> ULP_CAL_RD_DIS_R {
        ULP_CAL_RD_DIS_R::new(((self.bits >> 22) & 1) != 0)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("ANA_CONFIG")
            .field("sdm_rd_dis", &self.sdm_rd_dis())
            .field("rfpll_rd_dis", &self.rfpll_rd_dis())
            .field("filter_rd_dis", &self.filter_rd_dis())
            .field("txrf_rd_dis", &self.txrf_rd_dis())
            .field("bias_rd_dis", &self.bias_rd_dis())
            .field("ulp_cal_rd_dis", &self.ulp_cal_rd_dis())
            .field("bbpll_pd", &self.bbpll_pd())
            .field("sar_force_pd", &self.sar_force_pd())
            .field("sar_force_pu", &self.sar_force_pu())
            .finish()
    }
}
impl W {
    #[doc = "Bit 9 - Disable analog readback from RF PLL sigma-delta block 0x63"]
    #[inline(always)]
    pub fn sdm_rd_dis(&mut self) -> SDM_RD_DIS_W<'_, ANA_CONFIG_SPEC> {
        SDM_RD_DIS_W::new(self, 9)
    }
    #[doc = "Bit 10 - Disable analog readback from filter block 0x67"]
    #[inline(always)]
    pub fn filter_rd_dis(&mut self) -> FILTER_RD_DIS_W<'_, ANA_CONFIG_SPEC> {
        FILTER_RD_DIS_W::new(self, 10)
    }
    #[doc = "Bit 11 - Disable analog readback from RF PLL block 0x62"]
    #[inline(always)]
    pub fn rfpll_rd_dis(&mut self) -> RFPLL_RD_DIS_W<'_, ANA_CONFIG_SPEC> {
        RFPLL_RD_DIS_W::new(self, 11)
    }
    #[doc = "Bit 12 - Disable analog readback from TX RF block 0x6B"]
    #[inline(always)]
    pub fn txrf_rd_dis(&mut self) -> TXRF_RD_DIS_W<'_, ANA_CONFIG_SPEC> {
        TXRF_RD_DIS_W::new(self, 12)
    }
    #[doc = "Bit 13 - Disable analog readback from BIAS"]
    #[inline(always)]
    pub fn bias_rd_dis(&mut self) -> BIAS_RD_DIS_W<'_, ANA_CONFIG_SPEC> {
        BIAS_RD_DIS_W::new(self, 13)
    }
    #[doc = "Bit 16 - ?"]
    #[inline(always)]
    pub fn sar_force_pu(&mut self) -> SAR_FORCE_PU_W<'_, ANA_CONFIG_SPEC> {
        SAR_FORCE_PU_W::new(self, 16)
    }
    #[doc = "Bit 17 - Clear to enable BBPLL"]
    #[inline(always)]
    pub fn bbpll_pd(&mut self) -> BBPLL_PD_W<'_, ANA_CONFIG_SPEC> {
        BBPLL_PD_W::new(self, 17)
    }
    #[doc = "Bit 18 - ?"]
    #[inline(always)]
    pub fn sar_force_pd(&mut self) -> SAR_FORCE_PD_W<'_, ANA_CONFIG_SPEC> {
        SAR_FORCE_PD_W::new(self, 18)
    }
    #[doc = "Bit 22 - Disable analog readback from ULP calibration"]
    #[inline(always)]
    pub fn ulp_cal_rd_dis(&mut self) -> ULP_CAL_RD_DIS_W<'_, ANA_CONFIG_SPEC> {
        ULP_CAL_RD_DIS_W::new(self, 22)
    }
}
#[doc = "ANA_CONFIG register\n\nYou can [`read`](crate::Reg::read) this register and get [`ana_config::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ana_config::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct ANA_CONFIG_SPEC;
impl crate::RegisterSpec for ANA_CONFIG_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ana_config::R`](R) reader structure"]
impl crate::Readable for ANA_CONFIG_SPEC {}
#[doc = "`write(|w| ..)` method takes [`ana_config::W`](W) writer structure"]
impl crate::Writable for ANA_CONFIG_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets ANA_CONFIG to value 0"]
impl crate::Resettable for ANA_CONFIG_SPEC {}
