#[doc = "Register `TXDC_CTRL` reader"]
pub type R = crate::R<TXDC_CTRL_SPEC>;
#[doc = "Register `TXDC_CTRL` writer"]
pub type W = crate::W<TXDC_CTRL_SPEC>;
#[doc = "Field `COMMAND` reader - Comparator configuration and conversion trigger"]
pub type COMMAND_R = crate::FieldReader<u32>;
#[doc = "Field `COMMAND` writer - Comparator configuration and conversion trigger"]
pub type COMMAND_W<'a, REG> = crate::FieldWriter<'a, REG, 24, u32, crate::Safe>;
#[doc = "Field `DONE` reader - Comparator result ready"]
pub type DONE_R = crate::BitReader;
#[doc = "Field `Q` reader - Decrease the quadrature offset"]
pub type Q_R = crate::BitReader;
#[doc = "Field `I` reader - Decrease the in-phase offset"]
pub type I_R = crate::BitReader;
impl R {
    #[doc = "Bits 0:23 - Comparator configuration and conversion trigger"]
    #[inline(always)]
    pub fn command(&self) -> COMMAND_R {
        COMMAND_R::new(self.bits & 0x00ff_ffff)
    }
    #[doc = "Bit 24 - Comparator result ready"]
    #[inline(always)]
    pub fn done(&self) -> DONE_R {
        DONE_R::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 30 - Decrease the quadrature offset"]
    #[inline(always)]
    pub fn q(&self) -> Q_R {
        Q_R::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - Decrease the in-phase offset"]
    #[inline(always)]
    pub fn i(&self) -> I_R {
        I_R::new(((self.bits >> 31) & 1) != 0)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("TXDC_CTRL")
            .field("command", &self.command())
            .field("done", &self.done())
            .field("q", &self.q())
            .field("i", &self.i())
            .finish()
    }
}
impl W {
    #[doc = "Bits 0:23 - Comparator configuration and conversion trigger"]
    #[inline(always)]
    pub fn command(&mut self) -> COMMAND_W<'_, TXDC_CTRL_SPEC> {
        COMMAND_W::new(self, 0)
    }
}
#[doc = "Transmit DC offset measurement\n\nYou can [`read`](crate::Reg::read) this register and get [`txdc_ctrl::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`txdc_ctrl::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TXDC_CTRL_SPEC;
impl crate::RegisterSpec for TXDC_CTRL_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`txdc_ctrl::R`](R) reader structure"]
impl crate::Readable for TXDC_CTRL_SPEC {}
#[doc = "`write(|w| ..)` method takes [`txdc_ctrl::W`](W) writer structure"]
impl crate::Writable for TXDC_CTRL_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets TXDC_CTRL to value 0"]
impl crate::Resettable for TXDC_CTRL_SPEC {}
