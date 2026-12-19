use std::time::{Duration, Instant};

use jlrs_sys::{jlrs_gc_safe_enter, jlrs_gc_safe_leave};
use parking_lot::RawRwLock;

use crate::memory::get_tls;

/// See [`parking_lot::RawRwLock`] for more information.
pub struct RawGcSafeRwLock<const R: bool = false> {
    inner: RawRwLock<R>,
}

unsafe impl<const R: bool> parking_lot::lock_api::RawRwLock for RawGcSafeRwLock<R> {
    const INIT: Self = RawGcSafeRwLock {
        inner: RawRwLock::INIT,
    };

    type ExclusiveGuard = <RawRwLock as parking_lot::lock_api::RawRwLock>::ExclusiveGuard;
    type SharedGuard = <RawRwLock as parking_lot::lock_api::RawRwLock>::SharedGuard;

    #[inline]
    fn lock_shared(&self) -> Self::SharedGuard {
        unsafe {
            if let Some(guard) = self.try_lock_shared() {
                return guard;
            }

            let ptls = get_tls();
            let state = jlrs_gc_safe_enter(ptls);
            let guard = self.inner.lock_shared();
            jlrs_gc_safe_leave(ptls, state);
            guard
        }
    }

    #[inline]
    fn try_lock_shared(&self) -> Option<Self::SharedGuard> {
        self.inner.try_lock_shared()
    }

    #[inline]
    unsafe fn unlock_shared(&self, guard: Self::SharedGuard) {
        unsafe {
            self.inner.unlock_shared(guard);
        }
    }

    #[inline]
    fn lock_exclusive(&self) -> Self::ExclusiveGuard {
        unsafe {
            if let Some(guard) = self.try_lock_exclusive() {
                return guard;
            }

            let ptls = get_tls();
            let state = jlrs_gc_safe_enter(ptls);
            let guard = self.inner.lock_exclusive();
            jlrs_gc_safe_leave(ptls, state);
            guard
        }
    }

    #[inline]
    fn try_lock_exclusive(&self) -> Option<Self::ExclusiveGuard> {
        self.inner.try_lock_exclusive()
    }

    #[inline]
    unsafe fn unlock_exclusive(&self, guard: Self::ExclusiveGuard) {
        unsafe {
            self.inner.unlock_exclusive(guard);
        }
    }

    #[inline]
    fn is_locked(&self) -> bool {
        self.inner.is_locked()
    }

    #[inline]
    fn is_locked_exclusive(&self) -> bool {
        self.inner.is_locked_exclusive()
    }
}

unsafe impl<const R: bool> parking_lot::lock_api::RawRwLockFair for RawGcSafeRwLock<R> {
    #[inline]
    unsafe fn unlock_shared_fair(&self, guard: Self::SharedGuard) {
        unsafe { self.inner.unlock_shared_fair(guard) }
    }

    #[inline]
    unsafe fn unlock_exclusive_fair(&self, guard: Self::ExclusiveGuard) {
        unsafe { self.inner.unlock_exclusive_fair(guard) }
    }

    #[inline]
    unsafe fn bump_shared(&self, guard: &mut Self::SharedGuard) {
        unsafe { self.inner.bump_shared(guard) }
    }

    #[inline]
    unsafe fn bump_exclusive(&self, guard: &mut Self::ExclusiveGuard) {
        unsafe { self.inner.bump_exclusive(guard) }
    }
}

unsafe impl<const R: bool> parking_lot::lock_api::RawRwLockDowngrade for RawGcSafeRwLock<R> {
    #[inline]
    unsafe fn downgrade(&self, guard: Self::ExclusiveGuard) -> Self::SharedGuard {
        unsafe { self.inner.downgrade(guard) }
    }
}

unsafe impl<const R: bool> parking_lot::lock_api::RawRwLockTimed for RawGcSafeRwLock<R> {
    type Duration = Duration;
    type Instant = Instant;

    #[inline]
    fn try_lock_shared_for(&self, timeout: Self::Duration) -> Option<Self::SharedGuard> {
        self.inner.try_lock_shared_for(timeout)
    }

    #[inline]
    fn try_lock_shared_until(&self, timeout: Self::Instant) -> Option<Self::SharedGuard> {
        self.inner.try_lock_shared_until(timeout)
    }

    #[inline]
    fn try_lock_exclusive_for(&self, timeout: Duration) -> Option<Self::ExclusiveGuard> {
        self.inner.try_lock_exclusive_for(timeout)
    }

    #[inline]
    fn try_lock_exclusive_until(&self, timeout: Instant) -> Option<Self::ExclusiveGuard> {
        self.inner.try_lock_exclusive_until(timeout)
    }
}

unsafe impl<const R: bool> parking_lot::lock_api::RawRwLockUpgrade for RawGcSafeRwLock<R> {
    type UpgradableGuard = <RawRwLock as parking_lot::lock_api::RawRwLockUpgrade>::UpgradableGuard;
    #[inline]
    fn lock_upgradable(&self) -> Self::UpgradableGuard {
        unsafe {
            if let Some(guard) = self.try_lock_upgradable() {
                return guard;
            }

            let ptls = get_tls();
            let state = jlrs_gc_safe_enter(ptls);
            let guard = self.inner.lock_upgradable();
            jlrs_gc_safe_leave(ptls, state);
            guard
        }
    }

    #[inline]
    fn try_lock_upgradable(&self) -> Option<Self::UpgradableGuard> {
        self.inner.try_lock_upgradable()
    }

    #[inline]
    unsafe fn unlock_upgradable(&self, guard: Self::UpgradableGuard) {
        unsafe { self.inner.unlock_upgradable(guard) }
    }

    #[inline]
    unsafe fn upgrade(&self, guard: Self::UpgradableGuard) -> Self::ExclusiveGuard {
        unsafe {
            match self.try_upgrade(guard) {
                Ok(guard) => guard,
                Err(guard) => {
                    let ptls = get_tls();
                    let state = jlrs_gc_safe_enter(ptls);
                    let guard = self.inner.upgrade(guard);
                    jlrs_gc_safe_leave(ptls, state);
                    guard
                }
            }
        }
    }

    #[inline]
    unsafe fn try_upgrade(
        &self,
        guard: Self::UpgradableGuard,
    ) -> Result<Self::ExclusiveGuard, Self::UpgradableGuard> {
        unsafe { self.inner.try_upgrade(guard) }
    }
}

unsafe impl<const R: bool> parking_lot::lock_api::RawRwLockUpgradeFair for RawGcSafeRwLock<R> {
    #[inline]
    unsafe fn unlock_upgradable_fair(&self, guard: Self::UpgradableGuard) {
        unsafe { self.inner.unlock_upgradable_fair(guard) }
    }

    #[inline]
    unsafe fn bump_upgradable(&self, guard: &mut Self::UpgradableGuard) {
        unsafe { self.inner.bump_upgradable(guard) }
    }
}

unsafe impl<const R: bool> parking_lot::lock_api::RawRwLockUpgradeDowngrade for RawGcSafeRwLock<R> {
    #[inline]
    unsafe fn downgrade_upgradable(&self, guard: Self::UpgradableGuard) -> Self::SharedGuard {
        unsafe { self.inner.downgrade_upgradable(guard) }
    }

    #[inline]
    unsafe fn downgrade_to_upgradable(&self, guard: Self::ExclusiveGuard) -> Self::UpgradableGuard {
        unsafe { self.inner.downgrade_to_upgradable(guard) }
    }
}

unsafe impl<const R: bool> parking_lot::lock_api::RawRwLockUpgradeTimed for RawGcSafeRwLock<R> {
    #[inline]
    fn try_lock_upgradable_until(&self, timeout: Instant) -> Option<Self::UpgradableGuard> {
        self.inner.try_lock_upgradable_until(timeout)
    }

    #[inline]
    fn try_lock_upgradable_for(&self, timeout: Duration) -> Option<Self::UpgradableGuard> {
        self.inner.try_lock_upgradable_for(timeout)
    }

    #[inline]
    unsafe fn try_upgrade_until(
        &self,
        guard: Self::UpgradableGuard,
        timeout: Instant,
    ) -> Result<Self::ExclusiveGuard, Self::UpgradableGuard> {
        unsafe { self.inner.try_upgrade_until(guard, timeout) }
    }

    #[inline]
    unsafe fn try_upgrade_for(
        &self,
        guard: Self::UpgradableGuard,
        timeout: Duration,
    ) -> Result<Self::ExclusiveGuard, Self::UpgradableGuard> {
        unsafe { self.inner.try_upgrade_for(guard, timeout) }
    }
}
