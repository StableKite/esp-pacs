#[doc = "Register `TX_DIG_GAIN%s` reader"]
pub type R = crate::R<TX_DIG_GAIN_SPEC>;
#[doc = "Register `TX_DIG_GAIN%s` writer"]
pub type W = crate::W<TX_DIG_GAIN_SPEC>;
#[doc = "Field `RATES` reader - Four gain codes in ascending rate index order"]
pub type RATES_R = crate::FieldReader<u32>;
#[doc = "Field `RATES` writer - Four gain codes in ascending rate index order"]
pub type RATES_W<'a, REG> = crate::FieldWriter<'a, REG, 32, u32, crate::Safe>;
impl R {
    #[doc = "Bits 0:31 - Four gain codes in ascending rate index order"]
    #[inline(always)]
    pub fn rates(&self) -> RATES_R {
        RATES_R::new(self.bits)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("TX_DIG_GAIN")
            .field("rates", &self.rates())
            .finish()
    }
}
impl W {
    #[doc = "Bits 0:31 - Four gain codes in ascending rate index order"]
    #[inline(always)]
    pub fn rates(&mut self) -> RATES_W<'_, TX_DIG_GAIN_SPEC> {
        RATES_W::new(self, 0)
    }
}
#[doc = "Wi-Fi transmit digital gains\n\nYou can [`read`](crate::Reg::read) this register and get [`tx_dig_gain::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tx_dig_gain::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TX_DIG_GAIN_SPEC;
impl crate::RegisterSpec for TX_DIG_GAIN_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`tx_dig_gain::R`](R) reader structure"]
impl crate::Readable for TX_DIG_GAIN_SPEC {}
#[doc = "`write(|w| ..)` method takes [`tx_dig_gain::W`](W) writer structure"]
impl crate::Writable for TX_DIG_GAIN_SPEC {
    type Safety = crate::Safe;
}
#[doc = "`reset()` method sets TX_DIG_GAIN%s to value 0"]
impl crate::Resettable for TX_DIG_GAIN_SPEC {}
