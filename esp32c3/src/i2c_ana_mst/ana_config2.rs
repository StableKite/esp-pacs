#[doc = "Register `ANA_CONFIG2` reader"]
pub type R = crate::R<ANA_CONFIG2_SPEC>;
#[doc = "Register `ANA_CONFIG2` writer"]
pub type W = crate::W<ANA_CONFIG2_SPEC>;
#[doc = "Field `SDM_MST0` reader - Route RF PLL sigma-delta block 0x63 to analog I2C master 0"]
pub type SDM_MST0_R = crate::BitReader;
#[doc = "Field `SDM_MST0` writer - Route RF PLL sigma-delta block 0x63 to analog I2C master 0"]
pub type SDM_MST0_W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `FILTER_MST0` reader - Route filter block 0x67 to analog I2C master 0"]
pub type FILTER_MST0_R = crate::BitReader;
#[doc = "Field `FILTER_MST0` writer - Route filter block 0x67 to analog I2C master 0"]
pub type FILTER_MST0_W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `RFPLL_MST0` reader - Route RF PLL block 0x62 to analog I2C master 0"]
pub type RFPLL_MST0_R = crate::BitReader;
#[doc = "Field `RFPLL_MST0` writer - Route RF PLL block 0x62 to analog I2C master 0"]
pub type RFPLL_MST0_W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `TXRF_MST0` reader - Route TX RF block 0x6B to analog I2C master 0"]
pub type TXRF_MST0_R = crate::BitReader;
#[doc = "Field `TXRF_MST0` writer - Route TX RF block 0x6B to analog I2C master 0"]
pub type TXRF_MST0_W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `BIAS_MST0` reader - Route BIAS to analog I2C master 0"]
pub type BIAS_MST0_R = crate::BitReader;
#[doc = "Field `BIAS_MST0` writer - Route BIAS to analog I2C master 0"]
pub type BIAS_MST0_W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `BBPLL_MST0` reader - Route the baseband PLL to analog I2C master 0"]
pub type BBPLL_MST0_R = crate::BitReader;
#[doc = "Field `BBPLL_MST0` writer - Route the baseband PLL to analog I2C master 0"]
pub type BBPLL_MST0_W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ULP_CAL_MST0` reader - Route ULP calibration to analog I2C master 0"]
pub type ULP_CAL_MST0_R = crate::BitReader;
#[doc = "Field `ULP_CAL_MST0` writer - Route ULP calibration to analog I2C master 0"]
pub type ULP_CAL_MST0_W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `SAR_FORCE_PU` reader - ?"]
pub type SAR_FORCE_PU_R = crate::BitReader;
#[doc = "Field `SAR_FORCE_PU` writer - ?"]
pub type SAR_FORCE_PU_W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `SAR_FORCE_PD` reader - ?"]
pub type SAR_FORCE_PD_R = crate::BitReader;
#[doc = "Field `SAR_FORCE_PD` writer - ?"]
pub type SAR_FORCE_PD_W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 5 - Route RF PLL sigma-delta block 0x63 to analog I2C master 0"]
    #[inline(always)]
    pub fn sdm_mst0(&self) -> SDM_MST0_R {
        SDM_MST0_R::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Route filter block 0x67 to analog I2C master 0"]
    #[inline(always)]
    pub fn filter_mst0(&self) -> FILTER_MST0_R {
        FILTER_MST0_R::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Route RF PLL block 0x62 to analog I2C master 0"]
    #[inline(always)]
    pub fn rfpll_mst0(&self) -> RFPLL_MST0_R {
        RFPLL_MST0_R::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - Route TX RF block 0x6B to analog I2C master 0"]
    #[inline(always)]
    pub fn txrf_mst0(&self) -> TXRF_MST0_R {
        TXRF_MST0_R::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Route BIAS to analog I2C master 0"]
    #[inline(always)]
    pub fn bias_mst0(&self) -> BIAS_MST0_R {
        BIAS_MST0_R::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 14 - Route the baseband PLL to analog I2C master 0"]
    #[inline(always)]
    pub fn bbpll_mst0(&self) -> BBPLL_MST0_R {
        BBPLL_MST0_R::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - Route ULP calibration to analog I2C master 0"]
    #[inline(always)]
    pub fn ulp_cal_mst0(&self) -> ULP_CAL_MST0_R {
        ULP_CAL_MST0_R::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16 - ?"]
    #[inline(always)]
    pub fn sar_force_pu(&self) -> SAR_FORCE_PU_R {
        SAR_FORCE_PU_R::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 18 - ?"]
    #[inline(always)]
    pub fn sar_force_pd(&self) -> SAR_FORCE_PD_R {
        SAR_FORCE_PD_R::new(((self.bits >> 18) & 1) != 0)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("ANA_CONFIG2")
            .field("sdm_mst0", &self.sdm_mst0())
            .field("rfpll_mst0", &self.rfpll_mst0())
            .field("filter_mst0", &self.filter_mst0())
            .field("txrf_mst0", &self.txrf_mst0())
            .field("bias_mst0", &self.bias_mst0())
            .field("ulp_cal_mst0", &self.ulp_cal_mst0())
            .field("bbpll_mst0", &self.bbpll_mst0())
            .field("sar_force_pd", &self.sar_force_pd())
            .field("sar_force_pu", &self.sar_force_pu())
            .finish()
    }
}
impl W {
    #[doc = "Bit 5 - Route RF PLL sigma-delta block 0x63 to analog I2C master 0"]
    #[inline(always)]
    pub fn sdm_mst0(&mut self) -> SDM_MST0_W<'_, ANA_CONFIG2_SPEC> {
        SDM_MST0_W::new(self, 5)
    }
    #[doc = "Bit 6 - Route filter block 0x67 to analog I2C master 0"]
    #[inline(always)]
    pub fn filter_mst0(&mut self) -> FILTER_MST0_W<'_, ANA_CONFIG2_SPEC> {
        FILTER_MST0_W::new(self, 6)
    }
    #[doc = "Bit 7 - Route RF PLL block 0x62 to analog I2C master 0"]
    #[inline(always)]
    pub fn rfpll_mst0(&mut self) -> RFPLL_MST0_W<'_, ANA_CONFIG2_SPEC> {
        RFPLL_MST0_W::new(self, 7)
    }
    #[doc = "Bit 8 - Route TX RF block 0x6B to analog I2C master 0"]
    #[inline(always)]
    pub fn txrf_mst0(&mut self) -> TXRF_MST0_W<'_, ANA_CONFIG2_SPEC> {
        TXRF_MST0_W::new(self, 8)
    }
    #[doc = "Bit 9 - Route BIAS to analog I2C master 0"]
    #[inline(always)]
    pub fn bias_mst0(&mut self) -> BIAS_MST0_W<'_, ANA_CONFIG2_SPEC> {
        BIAS_MST0_W::new(self, 9)
    }
    #[doc = "Bit 14 - Route the baseband PLL to analog I2C master 0"]
    #[inline(always)]
    pub fn bbpll_mst0(&mut self) -> BBPLL_MST0_W<'_, ANA_CONFIG2_SPEC> {
        BBPLL_MST0_W::new(self, 14)
    }
    #[doc = "Bit 15 - Route ULP calibration to analog I2C master 0"]
    #[inline(always)]
    pub fn ulp_cal_mst0(&mut self) -> ULP_CAL_MST0_W<'_, ANA_CONFIG2_SPEC> {
        ULP_CAL_MST0_W::new(self, 15)
    }
    #[doc = "Bit 16 - ?"]
    #[inline(always)]
    pub fn sar_force_pu(&mut self) -> SAR_FORCE_PU_W<'_, ANA_CONFIG2_SPEC> {
        SAR_FORCE_PU_W::new(self, 16)
    }
    #[doc = "Bit 18 - ?"]
    #[inline(always)]
    pub fn sar_force_pd(&mut self) -> SAR_FORCE_PD_W<'_, ANA_CONFIG2_SPEC> {
        SAR_FORCE_PD_W::new(self, 18)
    }
}
#[doc = "ANA_CONFIG2 register\n\nYou can [`read`](crate::Reg::read) this register and get [`ana_config2::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ana_config2::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct ANA_CONFIG2_SPEC;
impl crate::RegisterSpec for ANA_CONFIG2_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ana_config2::R`](R) reader structure"]
impl crate::Readable for ANA_CONFIG2_SPEC {}
#[doc = "`write(|w| ..)` method takes [`ana_config2::W`](W) writer structure"]
impl crate::Writable for ANA_CONFIG2_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets ANA_CONFIG2 to value 0"]
impl crate::Resettable for ANA_CONFIG2_SPEC {}
