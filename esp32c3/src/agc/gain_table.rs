#[doc = "Register `GAIN_TABLE` reader"]
pub type R = crate::R<GAIN_TABLE_SPEC>;
#[doc = "Register `GAIN_TABLE` writer"]
pub type W = crate::W<GAIN_TABLE_SPEC>;
#[doc = "Field `LIMIT_A` reader - Wi-Fi limit a at bit 0"]
pub type LIMIT_A_R = crate::FieldReader;
#[doc = "Field `LIMIT_A` writer - Wi-Fi limit a at bit 0"]
pub type LIMIT_A_W<'a, REG> = crate::FieldWriter<'a, REG, 7, u8, crate::Safe>;
#[doc = "Field `LIMIT_B` reader - Wi-Fi limit b at bit 7"]
pub type LIMIT_B_R = crate::FieldReader;
#[doc = "Field `LIMIT_B` writer - Wi-Fi limit b at bit 7"]
pub type LIMIT_B_W<'a, REG> = crate::FieldWriter<'a, REG, 7, u8, crate::Safe>;
#[doc = "Field `BT_MAX` reader - Maximum Bluetooth receive gain index"]
pub type BT_MAX_R = crate::FieldReader;
#[doc = "Field `BT_MAX` writer - Maximum Bluetooth receive gain index"]
pub type BT_MAX_W<'a, REG> = crate::FieldWriter<'a, REG, 7, u8, crate::Safe>;
impl R {
    #[doc = "Bits 0:6 - Wi-Fi limit a at bit 0"]
    #[inline(always)]
    pub fn limit_a(&self) -> LIMIT_A_R {
        LIMIT_A_R::new((self.bits & 0x7f) as u8)
    }
    #[doc = "Bits 7:13 - Wi-Fi limit b at bit 7"]
    #[inline(always)]
    pub fn limit_b(&self) -> LIMIT_B_R {
        LIMIT_B_R::new(((self.bits >> 7) & 0x7f) as u8)
    }
    #[doc = "Bits 15:21 - Maximum Bluetooth receive gain index"]
    #[inline(always)]
    pub fn bt_max(&self) -> BT_MAX_R {
        BT_MAX_R::new(((self.bits >> 15) & 0x7f) as u8)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("GAIN_TABLE")
            .field("limit_a", &self.limit_a())
            .field("limit_b", &self.limit_b())
            .field("bt_max", &self.bt_max())
            .finish()
    }
}
impl W {
    #[doc = "Bits 0:6 - Wi-Fi limit a at bit 0"]
    #[inline(always)]
    pub fn limit_a(&mut self) -> LIMIT_A_W<'_, GAIN_TABLE_SPEC> {
        LIMIT_A_W::new(self, 0)
    }
    #[doc = "Bits 7:13 - Wi-Fi limit b at bit 7"]
    #[inline(always)]
    pub fn limit_b(&mut self) -> LIMIT_B_W<'_, GAIN_TABLE_SPEC> {
        LIMIT_B_W::new(self, 7)
    }
    #[doc = "Bits 15:21 - Maximum Bluetooth receive gain index"]
    #[inline(always)]
    pub fn bt_max(&mut self) -> BT_MAX_W<'_, GAIN_TABLE_SPEC> {
        BT_MAX_W::new(self, 15)
    }
}
#[doc = "Receiver gain table\n\nYou can [`read`](crate::Reg::read) this register and get [`gain_table::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gain_table::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct GAIN_TABLE_SPEC;
impl crate::RegisterSpec for GAIN_TABLE_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`gain_table::R`](R) reader structure"]
impl crate::Readable for GAIN_TABLE_SPEC {}
#[doc = "`write(|w| ..)` method takes [`gain_table::W`](W) writer structure"]
impl crate::Writable for GAIN_TABLE_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets GAIN_TABLE to value 0"]
impl crate::Resettable for GAIN_TABLE_SPEC {}
