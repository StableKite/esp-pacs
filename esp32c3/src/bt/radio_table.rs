#[doc = "Register `RADIO_TABLE` reader"]
pub type R = crate::R<RADIO_TABLE_SPEC>;
#[doc = "Register `RADIO_TABLE` writer"]
pub type W = crate::W<RADIO_TABLE_SPEC>;
#[doc = "Field `BASE` reader - Radio table offset"]
pub type BASE_R = crate::FieldReader<u16>;
#[doc = "Field `BASE` writer - Radio table offset"]
pub type BASE_W<'a, REG> = crate::FieldWriter<'a, REG, 16, u16, crate::Safe>;
#[doc = "Field `MODE` reader - Radio table mode"]
pub type MODE_R = crate::FieldReader;
#[doc = "Field `MODE` writer - Radio table mode"]
pub type MODE_W<'a, REG> = crate::FieldWriter<'a, REG, 3, u8, crate::Safe>;
#[doc = "Field `CONFIG` reader - Radio table parameters"]
pub type CONFIG_R = crate::FieldReader;
#[doc = "Field `CONFIG` writer - Radio table parameters"]
pub type CONFIG_W<'a, REG> = crate::FieldWriter<'a, REG, 8, u8, crate::Safe>;
impl R {
    #[doc = "Bits 0:15 - Radio table offset"]
    #[inline(always)]
    pub fn base(&self) -> BASE_R {
        BASE_R::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:18 - Radio table mode"]
    #[inline(always)]
    pub fn mode(&self) -> MODE_R {
        MODE_R::new(((self.bits >> 16) & 7) as u8)
    }
    #[doc = "Bits 20:27 - Radio table parameters"]
    #[inline(always)]
    pub fn config(&self) -> CONFIG_R {
        CONFIG_R::new(((self.bits >> 20) & 0xff) as u8)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("RADIO_TABLE")
            .field("base", &self.base())
            .field("mode", &self.mode())
            .field("config", &self.config())
            .finish()
    }
}
impl W {
    #[doc = "Bits 0:15 - Radio table offset"]
    #[inline(always)]
    pub fn base(&mut self) -> BASE_W<'_, RADIO_TABLE_SPEC> {
        BASE_W::new(self, 0)
    }
    #[doc = "Bits 16:18 - Radio table mode"]
    #[inline(always)]
    pub fn mode(&mut self) -> MODE_W<'_, RADIO_TABLE_SPEC> {
        MODE_W::new(self, 16)
    }
    #[doc = "Bits 20:27 - Radio table parameters"]
    #[inline(always)]
    pub fn config(&mut self) -> CONFIG_W<'_, RADIO_TABLE_SPEC> {
        CONFIG_W::new(self, 20)
    }
}
#[doc = "Radio channel table configuration\n\nYou can [`read`](crate::Reg::read) this register and get [`radio_table::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`radio_table::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RADIO_TABLE_SPEC;
impl crate::RegisterSpec for RADIO_TABLE_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`radio_table::R`](R) reader structure"]
impl crate::Readable for RADIO_TABLE_SPEC {}
#[doc = "`write(|w| ..)` method takes [`radio_table::W`](W) writer structure"]
impl crate::Writable for RADIO_TABLE_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets RADIO_TABLE to value 0"]
impl crate::Resettable for RADIO_TABLE_SPEC {}
