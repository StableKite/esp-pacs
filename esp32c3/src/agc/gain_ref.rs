#[doc = "Register `GAIN_REF` reader"]
pub type R = crate::R<GAIN_REF_SPEC>;
#[doc = "Register `GAIN_REF` writer"]
pub type W = crate::W<GAIN_REF_SPEC>;
#[doc = "Field `CONFIG_0` reader - gain ref control at bit 0"]
pub type CONFIG_0_R = crate::FieldReader<u16>;
#[doc = "Field `CONFIG_0` writer - gain ref control at bit 0"]
pub type CONFIG_0_W<'a, REG> = crate::FieldWriter<'a, REG, 9, u16, crate::Safe>;
#[doc = "Field `BT_BASE` reader - Bluetooth gain table start index"]
pub type BT_BASE_R = crate::FieldReader;
#[doc = "Field `BT_BASE` writer - Bluetooth gain table start index"]
pub type BT_BASE_W<'a, REG> = crate::FieldWriter<'a, REG, 8, u8, crate::Safe>;
impl R {
    #[doc = "Bits 0:8 - gain ref control at bit 0"]
    #[inline(always)]
    pub fn config_0(&self) -> CONFIG_0_R {
        CONFIG_0_R::new((self.bits & 0x01ff) as u16)
    }
    #[doc = "Bits 17:24 - Bluetooth gain table start index"]
    #[inline(always)]
    pub fn bt_base(&self) -> BT_BASE_R {
        BT_BASE_R::new(((self.bits >> 17) & 0xff) as u8)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("GAIN_REF")
            .field("bt_base", &self.bt_base())
            .field("config_0", &self.config_0())
            .finish()
    }
}
impl W {
    #[doc = "Bits 0:8 - gain ref control at bit 0"]
    #[inline(always)]
    pub fn config_0(&mut self) -> CONFIG_0_W<'_, GAIN_REF_SPEC> {
        CONFIG_0_W::new(self, 0)
    }
    #[doc = "Bits 17:24 - Bluetooth gain table start index"]
    #[inline(always)]
    pub fn bt_base(&mut self) -> BT_BASE_W<'_, GAIN_REF_SPEC> {
        BT_BASE_W::new(self, 17)
    }
}
#[doc = "Receiver gain ref\n\nYou can [`read`](crate::Reg::read) this register and get [`gain_ref::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gain_ref::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct GAIN_REF_SPEC;
impl crate::RegisterSpec for GAIN_REF_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`gain_ref::R`](R) reader structure"]
impl crate::Readable for GAIN_REF_SPEC {}
#[doc = "`write(|w| ..)` method takes [`gain_ref::W`](W) writer structure"]
impl crate::Writable for GAIN_REF_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets GAIN_REF to value 0"]
impl crate::Resettable for GAIN_REF_SPEC {}
