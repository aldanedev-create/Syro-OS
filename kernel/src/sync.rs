//! Minimal single-CPU global cell (kernel runs with interrupts disabled).
#![allow(dead_code)]

use core::cell::UnsafeCell;

pub struct Global<T>(UnsafeCell<T>);

unsafe impl<T> Sync for Global<T> {}

impl<T> Global<T> {
    pub const fn new(v: T) -> Self {
        Self(UnsafeCell::new(v))
    }
    pub fn ptr(&self) -> *mut T {
        self.0.get()
    }
    pub unsafe fn r(&self) -> &T {
        unsafe { &*self.0.get() }
    }
    pub unsafe fn m(&self) -> &mut T {
        unsafe { &mut *self.0.get() }
    }
}

/// Read/write a global without creating references across yield points.
pub unsafe fn gptr<T>(g: &Global<T>) -> *mut T {
    g.ptr()
}
