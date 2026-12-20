#[doc = "Register `SAR_WAIT` reader"]
pub type R = crate::R<SAR_WAIT_SPEC>;
#[doc = "Register `SAR_WAIT` writer"]
pub type W = crate::W<SAR_WAIT_SPEC>;
#[doc = "Field `WAIT` reader - Settling interval"]
pub type WAIT_R = crate::FieldReader;
#[doc = "Field `WAIT` writer - Settling interval"]
pub type WAIT_W<'a, REG> = crate::FieldWriter<'a, REG, 8, u8, crate::Safe>;
#[doc = "Field `LIMIT` reader - Settling limit"]
pub type LIMIT_R = crate::FieldReader;
#[doc = "Field `LIMIT` writer - Settling limit"]
pub type LIMIT_W<'a, REG> = crate::FieldWriter<'a, REG, 8, u8, crate::Safe>;
impl R {
    #[doc = "Bits 0:7 - Settling interval"]
    #[inline(always)]
    pub fn wait(&self) -> WAIT_R {
        WAIT_R::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 16:23 - Settling limit"]
    #[inline(always)]
    pub fn limit(&self) -> LIMIT_R {
        LIMIT_R::new(((self.bits >> 16) & 0xff) as u8)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("SAR_WAIT")
            .field("wait", &self.wait())
            .field("limit", &self.limit())
            .finish()
    }
}
impl W {
    #[doc = "Bits 0:7 - Settling interval"]
    #[inline(always)]
    pub fn wait(&mut self) -> WAIT_W<'_, SAR_WAIT_SPEC> {
        WAIT_W::new(self, 0)
    }
    #[doc = "Bits 16:23 - Settling limit"]
    #[inline(always)]
    pub fn limit(&mut self) -> LIMIT_W<'_, SAR_WAIT_SPEC> {
        LIMIT_W::new(self, 16)
    }
}
#[doc = "Modem SAR settling parameters\n\nYou can [`read`](crate::Reg::read) this register and get [`sar_wait::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`sar_wait::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct SAR_WAIT_SPEC;
impl crate::RegisterSpec for SAR_WAIT_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`sar_wait::R`](R) reader structure"]
impl crate::Readable for SAR_WAIT_SPEC {}
#[doc = "`write(|w| ..)` method takes [`sar_wait::W`](W) writer structure"]
impl crate::Writable for SAR_WAIT_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets SAR_WAIT to value 0"]
impl crate::Resettable for SAR_WAIT_SPEC {}
