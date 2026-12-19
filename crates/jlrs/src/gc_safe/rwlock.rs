//! A GC-safe `RwLock`.
//!
//! The API matches that of [`parking_lot::RwLock`].

use super::raw_rwlock::RawGcSafeRwLock;

/// A GC-safe fair `RwLock`. See [`parking_lot::RwLock`] for more information.
pub type GcSafeRwLock<T, const R: bool = false> =
    parking_lot::lock_api::RwLock<RawGcSafeRwLock<R>, T>;

/// Create a new GC-safe `RwLock`. See [`parking_lot::RwLock::new`] for more information.
pub const fn const_gc_safe_rwlock<T, const R: bool>(val: T) -> GcSafeRwLock<T, R> {
    GcSafeRwLock::new(val)
}

/// A GC-safe `RwLockReadGuard`. See [`parking_lot::RwLockReadGuard`] for more information.
pub type GcSafeRwLockReadGuard<'a, T, const R: bool = false> =
    parking_lot::lock_api::RwLockReadGuard<'a, RawGcSafeRwLock<R>, T>;

/// A GC-safe `RwLockWriteGuard`. See [`parking_lot::RwLockWriteGuard`] for more information.
pub type GcSafeRwLockWriteGuard<'a, T, const R: bool = false> =
    parking_lot::lock_api::RwLockWriteGuard<'a, RawGcSafeRwLock<R>, T>;

/// A GC-safe `MappedRwLockReadGuard`. See [`parking_lot::MappedRwLockReadGuard`] for more
/// information.
pub type MappedGcSafeRwLockReadGuard<'a, T, const R: bool = false> =
    parking_lot::lock_api::MappedRwLockReadGuard<'a, RawGcSafeRwLock<R>, T>;

/// A GC-safe `MappedRwLockWriteGuard`. See [`parking_lot::MappedRwLockWriteGuard`] for more
/// information.
pub type MappedGcSafeRwLockWriteGuard<'a, T, const R: bool = false> =
    parking_lot::lock_api::MappedRwLockWriteGuard<'a, RawGcSafeRwLock<R>, T>;

/// A GC-safe `RwLockUpgradableReadGuard`. See [`parking_lot::RwLockUpgradableReadGuard`] for more
/// information.
pub type GcSafeRwLockUpgradableReadGuard<'a, T, const R: bool = false> =
    parking_lot::lock_api::RwLockUpgradableReadGuard<'a, RawGcSafeRwLock<R>, T>;
