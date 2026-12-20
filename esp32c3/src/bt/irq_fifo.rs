#[doc = "Register `IRQ_FIFO` reader"]
pub type R = crate::R<IRQ_FIFO_SPEC>;
#[doc = "Register `IRQ_FIFO` writer"]
pub type W = crate::W<IRQ_FIFO_SPEC>;
#[doc = "Field `POP` reader - Remove head entry"]
pub type POP_R = crate::BitReader;
#[doc = "Field `POP` writer - Remove head entry"]
pub type POP_W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `LIMIT` reader - Interrupt FIFO threshold"]
pub type LIMIT_R = crate::FieldReader;
#[doc = "Field `LIMIT` writer - Interrupt FIFO threshold"]
pub type LIMIT_W<'a, REG> = crate::FieldWriter<'a, REG, 4, u8, crate::Safe>;
#[doc = "Field `COUNT` reader - Number of queued interrupts"]
pub type COUNT_R = crate::FieldReader;
#[doc = "Field `FLAGS` reader - Interrupts at the FIFO head"]
pub type FLAGS_R = crate::FieldReader<u32>;
#[doc = "Field `CLEAR` reader - Clear interrupt FIFO"]
pub type CLEAR_R = crate::BitReader;
#[doc = "Field `CLEAR` writer - Clear interrupt FIFO"]
pub type CLEAR_W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - Remove head entry"]
    #[inline(always)]
    pub fn pop(&self) -> POP_R {
        POP_R::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 1:4 - Interrupt FIFO threshold"]
    #[inline(always)]
    pub fn limit(&self) -> LIMIT_R {
        LIMIT_R::new(((self.bits >> 1) & 0x0f) as u8)
    }
    #[doc = "Bits 5:9 - Number of queued interrupts"]
    #[inline(always)]
    pub fn count(&self) -> COUNT_R {
        COUNT_R::new(((self.bits >> 5) & 0x1f) as u8)
    }
    #[doc = "Bits 10:30 - Interrupts at the FIFO head"]
    #[inline(always)]
    pub fn flags(&self) -> FLAGS_R {
        FLAGS_R::new((self.bits >> 10) & 0x001f_ffff)
    }
    #[doc = "Bit 31 - Clear interrupt FIFO"]
    #[inline(always)]
    pub fn clear(&self) -> CLEAR_R {
        CLEAR_R::new(((self.bits >> 31) & 1) != 0)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("IRQ_FIFO")
            .field("pop", &self.pop())
            .field("limit", &self.limit())
            .field("count", &self.count())
            .field("flags", &self.flags())
            .field("clear", &self.clear())
            .finish()
    }
}
impl W {
    #[doc = "Bit 0 - Remove head entry"]
    #[inline(always)]
    pub fn pop(&mut self) -> POP_W<'_, IRQ_FIFO_SPEC> {
        POP_W::new(self, 0)
    }
    #[doc = "Bits 1:4 - Interrupt FIFO threshold"]
    #[inline(always)]
    pub fn limit(&mut self) -> LIMIT_W<'_, IRQ_FIFO_SPEC> {
        LIMIT_W::new(self, 1)
    }
    #[doc = "Bit 31 - Clear interrupt FIFO"]
    #[inline(always)]
    pub fn clear(&mut self) -> CLEAR_W<'_, IRQ_FIFO_SPEC> {
        CLEAR_W::new(self, 31)
    }
}
#[doc = "Link layer interrupt FIFO\n\nYou can [`read`](crate::Reg::read) this register and get [`irq_fifo::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`irq_fifo::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct IRQ_FIFO_SPEC;
impl crate::RegisterSpec for IRQ_FIFO_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`irq_fifo::R`](R) reader structure"]
impl crate::Readable for IRQ_FIFO_SPEC {}
#[doc = "`write(|w| ..)` method takes [`irq_fifo::W`](W) writer structure"]
impl crate::Writable for IRQ_FIFO_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets IRQ_FIFO to value 0"]
impl crate::Resettable for IRQ_FIFO_SPEC {}
