//! A tiny spin lock for the rare global paths (abandoned segments, spare segments, large-block cache, heap
//! pool, orphan heap). It never allocates, so it is safe inside the allocator.

use core::cell::UnsafeCell;
use core::ops::{Deref, DerefMut};
use core::sync::atomic::{AtomicBool, Ordering};

pub struct SpinLock<T> {
    locked: AtomicBool,
    value: UnsafeCell<T>,
}

// SAFETY: the lock serializes every access to `value`; the values kept here are raw pointers to memory that
// the allocator itself manages and that any thread may touch while holding the lock.
unsafe impl<T> Sync for SpinLock<T> {}

impl<T> SpinLock<T> {
    pub const fn new(value: T) -> Self {
        SpinLock { locked: AtomicBool::new(false), value: UnsafeCell::new(value) }
    }

    pub fn lock(&self) -> Guard<'_, T> {
        let mut spins = 0u32;
        loop {
            if !self.locked.load(Ordering::Relaxed)
                && self.locked.compare_exchange_weak(false, true, Ordering::Acquire, Ordering::Relaxed).is_ok()
            {
                return Guard { lock: self };
            }
            spins += 1;
            if spins < 64 {
                core::hint::spin_loop();
            } else {
                // sched_yield: no allocation.
                std::thread::yield_now();
            }
        }
    }

    /// Takes the lock with no guard (fork handlers).
    ///
    /// # Safety
    /// The caller releases it with [`SpinLock::force_unlock`] and touches no value through it meanwhile.
    pub unsafe fn force_lock(&self) {
        core::mem::forget(self.lock());
    }

    /// # Safety
    /// The lock was taken by [`SpinLock::force_lock`] (in this process image).
    pub unsafe fn force_unlock(&self) {
        debug_assert!(self.locked.load(Ordering::Relaxed));
        self.locked.store(false, Ordering::Release);
    }

    pub fn try_lock(&self) -> Option<Guard<'_, T>> {
        if self.locked.compare_exchange(false, true, Ordering::Acquire, Ordering::Relaxed).is_ok() {
            Some(Guard { lock: self })
        } else {
            None
        }
    }

    /// The value's address, for statics whose contents are reached by raw pointer under the lock.
    pub const fn as_ptr(&self) -> *mut T {
        self.value.get()
    }
}

pub struct Guard<'a, T> {
    lock: &'a SpinLock<T>,
}

impl<T> Deref for Guard<'_, T> {
    type Target = T;
    fn deref(&self) -> &T {
        debug_assert!(self.lock.locked.load(Ordering::Relaxed));
        // SAFETY: the guard holds the lock, so no other thread accesses the value.
        unsafe { &*self.lock.value.get() }
    }
}

impl<T> DerefMut for Guard<'_, T> {
    fn deref_mut(&mut self) -> &mut T {
        debug_assert!(self.lock.locked.load(Ordering::Relaxed));
        // SAFETY: as above, and `&mut self` makes this the only reference through the guard.
        unsafe { &mut *self.lock.value.get() }
    }
}

impl<T> Drop for Guard<'_, T> {
    fn drop(&mut self) {
        self.lock.locked.store(false, Ordering::Release);
    }
}
