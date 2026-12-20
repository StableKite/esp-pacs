#[doc = "Register `SAR_PATTERN` reader"]
pub type R = crate::R<SAR_PATTERN_SPEC>;
#[doc = "Register `SAR_PATTERN` writer"]
pub type W = crate::W<SAR_PATTERN_SPEC>;
#[doc = "Field `PATTERN` reader - Sequence of eight two-bit selections"]
pub type PATTERN_R = crate::FieldReader<u16>;
#[doc = "Field `PATTERN` writer - Sequence of eight two-bit selections"]
pub type PATTERN_W<'a, REG> = crate::FieldWriter<'a, REG, 16, u16, crate::Safe>;
#[doc = "Field `FORCE` reader - Force software conversion"]
pub type FORCE_R = crate::BitReader;
#[doc = "Field `FORCE` writer - Force software conversion"]
pub type FORCE_W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `AUTO` reader - Automatic measurement control"]
pub type AUTO_R = crate::BitReader;
#[doc = "Field `AUTO` writer - Automatic measurement control"]
pub type AUTO_W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `SELECT` reader - Select software conversion"]
pub type SELECT_R = crate::BitReader;
#[doc = "Field `SELECT` writer - Select software conversion"]
pub type SELECT_W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:15 - Sequence of eight two-bit selections"]
    #[inline(always)]
    pub fn pattern(&self) -> PATTERN_R {
        PATTERN_R::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bit 19 - Force software conversion"]
    #[inline(always)]
    pub fn force(&self) -> FORCE_R {
        FORCE_R::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 21 - Automatic measurement control"]
    #[inline(always)]
    pub fn auto(&self) -> AUTO_R {
        AUTO_R::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 23 - Select software conversion"]
    #[inline(always)]
    pub fn select(&self) -> SELECT_R {
        SELECT_R::new(((self.bits >> 23) & 1) != 0)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("SAR_PATTERN")
            .field("pattern", &self.pattern())
            .field("force", &self.force())
            .field("auto", &self.auto())
            .field("select", &self.select())
            .finish()
    }
}
impl W {
    #[doc = "Bits 0:15 - Sequence of eight two-bit selections"]
    #[inline(always)]
    pub fn pattern(&mut self) -> PATTERN_W<'_, SAR_PATTERN_SPEC> {
        PATTERN_W::new(self, 0)
    }
    #[doc = "Bit 19 - Force software conversion"]
    #[inline(always)]
    pub fn force(&mut self) -> FORCE_W<'_, SAR_PATTERN_SPEC> {
        FORCE_W::new(self, 19)
    }
    #[doc = "Bit 21 - Automatic measurement control"]
    #[inline(always)]
    pub fn auto(&mut self) -> AUTO_W<'_, SAR_PATTERN_SPEC> {
        AUTO_W::new(self, 21)
    }
    #[doc = "Bit 23 - Select software conversion"]
    #[inline(always)]
    pub fn select(&mut self) -> SELECT_W<'_, SAR_PATTERN_SPEC> {
        SELECT_W::new(self, 23)
    }
}
#[doc = "Modem SAR sequence and software control\n\nYou can [`read`](crate::Reg::read) this register and get [`sar_pattern::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`sar_pattern::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct SAR_PATTERN_SPEC;
impl crate::RegisterSpec for SAR_PATTERN_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`sar_pattern::R`](R) reader structure"]
impl crate::Readable for SAR_PATTERN_SPEC {}
#[doc = "`write(|w| ..)` method takes [`sar_pattern::W`](W) writer structure"]
impl crate::Writable for SAR_PATTERN_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets SAR_PATTERN to value 0"]
impl crate::Resettable for SAR_PATTERN_SPEC {}
