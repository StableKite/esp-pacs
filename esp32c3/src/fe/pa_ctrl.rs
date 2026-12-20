#[doc = "Register `PA_CTRL` reader"]
pub type R = crate::R<PA_CTRL_SPEC>;
#[doc = "Register `PA_CTRL` writer"]
pub type W = crate::W<PA_CTRL_SPEC>;
#[doc = "Field `PATH_A` reader - Power amplifier path control A"]
pub type PATH_A_R = crate::BitReader;
#[doc = "Field `PATH_A` writer - Power amplifier path control A"]
pub type PATH_A_W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `PATH_B` reader - Power amplifier path control B"]
pub type PATH_B_R = crate::BitReader;
#[doc = "Field `PATH_B` writer - Power amplifier path control B"]
pub type PATH_B_W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `PBUS_AUTO` reader - Parallel bus automatic path"]
pub type PBUS_AUTO_R = crate::BitReader;
#[doc = "Field `PBUS_AUTO` writer - Parallel bus automatic path"]
pub type PBUS_AUTO_W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 2 - Power amplifier path control A"]
    #[inline(always)]
    pub fn path_a(&self) -> PATH_A_R {
        PATH_A_R::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 4 - Power amplifier path control B"]
    #[inline(always)]
    pub fn path_b(&self) -> PATH_B_R {
        PATH_B_R::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 27 - Parallel bus automatic path"]
    #[inline(always)]
    pub fn pbus_auto(&self) -> PBUS_AUTO_R {
        PBUS_AUTO_R::new(((self.bits >> 27) & 1) != 0)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("PA_CTRL")
            .field("path_a", &self.path_a())
            .field("path_b", &self.path_b())
            .field("pbus_auto", &self.pbus_auto())
            .finish()
    }
}
impl W {
    #[doc = "Bit 2 - Power amplifier path control A"]
    #[inline(always)]
    pub fn path_a(&mut self) -> PATH_A_W<'_, PA_CTRL_SPEC> {
        PATH_A_W::new(self, 2)
    }
    #[doc = "Bit 4 - Power amplifier path control B"]
    #[inline(always)]
    pub fn path_b(&mut self) -> PATH_B_W<'_, PA_CTRL_SPEC> {
        PATH_B_W::new(self, 4)
    }
    #[doc = "Bit 27 - Parallel bus automatic path"]
    #[inline(always)]
    pub fn pbus_auto(&mut self) -> PBUS_AUTO_W<'_, PA_CTRL_SPEC> {
        PBUS_AUTO_W::new(self, 27)
    }
}
#[doc = "Power amplifier path controls\n\nYou can [`read`](crate::Reg::read) this register and get [`pa_ctrl::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pa_ctrl::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct PA_CTRL_SPEC;
impl crate::RegisterSpec for PA_CTRL_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`pa_ctrl::R`](R) reader structure"]
impl crate::Readable for PA_CTRL_SPEC {}
#[doc = "`write(|w| ..)` method takes [`pa_ctrl::W`](W) writer structure"]
impl crate::Writable for PA_CTRL_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets PA_CTRL to value 0"]
impl crate::Resettable for PA_CTRL_SPEC {}
