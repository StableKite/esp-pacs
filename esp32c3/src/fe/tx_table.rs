#[doc = "Register `TX_TABLE` reader"]
pub type R = crate::R<TX_TABLE_SPEC>;
#[doc = "Register `TX_TABLE` writer"]
pub type W = crate::W<TX_TABLE_SPEC>;
#[doc = "Field `BASE` reader - First Wi-Fi transmit gain entry"]
pub type BASE_R = crate::FieldReader;
#[doc = "Field `TONE_BYPASS` reader - Bypass the transmit calibration tone"]
pub type TONE_BYPASS_R = crate::BitReader;
#[doc = "Field `TONE_BYPASS` writer - Bypass the transmit calibration tone"]
pub type TONE_BYPASS_W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 18:25 - First Wi-Fi transmit gain entry"]
    #[inline(always)]
    pub fn base(&self) -> BASE_R {
        BASE_R::new(((self.bits >> 18) & 0xff) as u8)
    }
    #[doc = "Bit 26 - Bypass the transmit calibration tone"]
    #[inline(always)]
    pub fn tone_bypass(&self) -> TONE_BYPASS_R {
        TONE_BYPASS_R::new(((self.bits >> 26) & 1) != 0)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("TX_TABLE")
            .field("base", &self.base())
            .field("tone_bypass", &self.tone_bypass())
            .finish()
    }
}
impl W {
    #[doc = "Bit 26 - Bypass the transmit calibration tone"]
    #[inline(always)]
    pub fn tone_bypass(&mut self) -> TONE_BYPASS_W<'_, TX_TABLE_SPEC> {
        TONE_BYPASS_W::new(self, 26)
    }
}
#[doc = "Transmit gain memory selection\n\nYou can [`read`](crate::Reg::read) this register and get [`tx_table::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tx_table::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TX_TABLE_SPEC;
impl crate::RegisterSpec for TX_TABLE_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`tx_table::R`](R) reader structure"]
impl crate::Readable for TX_TABLE_SPEC {}
#[doc = "`write(|w| ..)` method takes [`tx_table::W`](W) writer structure"]
impl crate::Writable for TX_TABLE_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets TX_TABLE to value 0"]
impl crate::Resettable for TX_TABLE_SPEC {}
