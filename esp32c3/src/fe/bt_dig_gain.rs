#[doc = "Register `BT_DIG_GAIN%s` reader"]
pub type R = crate::R<BT_DIG_GAIN_SPEC>;
#[doc = "Register `BT_DIG_GAIN%s` writer"]
pub type W = crate::W<BT_DIG_GAIN_SPEC>;
#[doc = "Field `LEVELS` reader - Four gain codes in ascending power index order"]
pub type LEVELS_R = crate::FieldReader<u32>;
#[doc = "Field `LEVELS` writer - Four gain codes in ascending power index order"]
pub type LEVELS_W<'a, REG> = crate::FieldWriter<'a, REG, 32, u32, crate::Safe>;
impl R {
    #[doc = "Bits 0:31 - Four gain codes in ascending power index order"]
    #[inline(always)]
    pub fn levels(&self) -> LEVELS_R {
        LEVELS_R::new(self.bits)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("BT_DIG_GAIN")
            .field("levels", &self.levels())
            .finish()
    }
}
impl W {
    #[doc = "Bits 0:31 - Four gain codes in ascending power index order"]
    #[inline(always)]
    pub fn levels(&mut self) -> LEVELS_W<'_, BT_DIG_GAIN_SPEC> {
        LEVELS_W::new(self, 0)
    }
}
#[doc = "Bluetooth transmit digital gains\n\nYou can [`read`](crate::Reg::read) this register and get [`bt_dig_gain::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`bt_dig_gain::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct BT_DIG_GAIN_SPEC;
impl crate::RegisterSpec for BT_DIG_GAIN_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`bt_dig_gain::R`](R) reader structure"]
impl crate::Readable for BT_DIG_GAIN_SPEC {}
#[doc = "`write(|w| ..)` method takes [`bt_dig_gain::W`](W) writer structure"]
impl crate::Writable for BT_DIG_GAIN_SPEC {
    type Safety = crate::Safe;
}
#[doc = "`reset()` method sets BT_DIG_GAIN%s to value 0"]
impl crate::Resettable for BT_DIG_GAIN_SPEC {}
