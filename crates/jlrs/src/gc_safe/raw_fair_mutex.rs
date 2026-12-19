use std::time::{Duration, Instant};

use jlrs_sys::{jlrs_gc_safe_enter, jlrs_gc_safe_leave};
use parking_lot::RawMutex;

use crate::memory::get_tls;

/// See [`parking_lot::RawFairMutex`] for more information.
pub struct RawGcSafeFairMutex {
    inner: RawMutex,
}

unsafe impl parking_lot::lock_api::RawMutex for RawGcSafeFairMutex {
    const INIT: Self = RawGcSafeFairMutex {
        inner: <RawMutex as parking_lot::lock_api::RawMutex>::INIT,
    };

    type Guard = <RawMutex as parking_lot::lock_api::RawMutex>::Guard;

    #[inline]
    fn lock(&self) -> Self::Guard {
        unsafe {
            if let Some(guard) = self.try_lock() {
                return guard;
            }

            let ptls = get_tls();
            let state = jlrs_gc_safe_enter(ptls);
            let guard = self.inner.lock();
            jlrs_gc_safe_leave(ptls, state);
            guard
        }
    }

    #[inline]
    fn try_lock(&self) -> Option<Self::Guard> {
        self.inner.try_lock()
    }

    #[inline]
    unsafe fn unlock(&self, guard: Self::Guard) {
        unsafe { self.inner.unlock(guard) }
    }

    #[inline]
    fn is_locked(&self) -> bool {
        self.inner.is_locked()
    }
}

unsafe impl parking_lot::lock_api::RawMutexFair for RawGcSafeFairMutex {
    #[inline]
    unsafe fn unlock_fair(&self, guard: Self::Guard) {
        unsafe { self.inner.unlock_fair(guard) }
    }

    #[inline]
    unsafe fn bump(&self, guard: &mut Self::Guard) {
        unsafe { self.inner.bump(guard) }
    }
}

unsafe impl parking_lot::lock_api::RawMutexTimed for RawGcSafeFairMutex {
    type Duration = Duration;
    type Instant = Instant;

    #[inline]
    fn try_lock_until(&self, timeout: Instant) -> Option<Self::Guard> {
        self.inner.try_lock_until(timeout)
    }

    #[inline]
    fn try_lock_for(&self, timeout: Duration) -> Option<Self::Guard> {
        self.inner.try_lock_for(timeout)
    }
}
