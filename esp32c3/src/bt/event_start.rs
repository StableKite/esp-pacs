#[doc = "Register `EVENT_START` writer"]
pub type W = crate::W<EVENT_START_SPEC>;
#[doc = "Field `INDEX` writer - Event table index"]
pub type INDEX_W<'a, REG> = crate::FieldWriter<'a, REG, 4, u8, crate::Safe>;
#[doc = "Field `PUSH` writer - Submit event table entry"]
pub type PUSH_W<'a, REG> = crate::BitWriter<'a, REG>;
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for crate::generic::Reg<EVENT_START_SPEC> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "(not readable)")
    }
}
impl W {
    #[doc = "Bits 0:3 - Event table index"]
    #[inline(always)]
    pub fn index(&mut self) -> INDEX_W<'_, EVENT_START_SPEC> {
        INDEX_W::new(self, 0)
    }
    #[doc = "Bit 31 - Submit event table entry"]
    #[inline(always)]
    pub fn push(&mut self) -> PUSH_W<'_, EVENT_START_SPEC> {
        PUSH_W::new(self, 31)
    }
}
#[doc = "Submit an event table entry\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`event_start::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct EVENT_START_SPEC;
impl crate::RegisterSpec for EVENT_START_SPEC {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`event_start::W`](W) writer structure"]
impl crate::Writable for EVENT_START_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets EVENT_START to value 0"]
impl crate::Resettable for EVENT_START_SPEC {}
