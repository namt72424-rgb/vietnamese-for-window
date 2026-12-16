use core::ptr::write_volatile;
use core::sync::atomic::{compiler_fence, Ordering};

pub fn secure_zero_bytes(bytes: &mut [u8]) {
    for idx in 0..bytes.len() {
        // SAFETY: `idx < bytes.len()`, so `bytes.as_mut_ptr().add(idx)` points to a valid, aligned `u8` inside the slice.
        unsafe {
            write_volatile(bytes.as_mut_ptr().add(idx), 0);
        }
    }
    compiler_fence(Ordering::SeqCst);
}

pub fn secure_zero_string(text: &mut String) {
    // SAFETY: Writing ASCII `0x00` bytes across the entire backing buffer preserves valid UTF-8 (`\0` is valid 1-byte UTF-8) before `.clear()`.
    unsafe {
        secure_zero_bytes(text.as_bytes_mut());
    }
    text.clear();
}

pub fn secure_zero_vec<T: Copy>(items: &mut Vec<T>, zero: T) {
    for idx in 0..items.len() {
        // SAFETY: `idx < items.len()`, so `items.as_mut_ptr().add(idx)` points to a valid initialized `T` slot inside `items`.
        unsafe {
            write_volatile(items.as_mut_ptr().add(idx), zero);
        }
    }
    compiler_fence(Ordering::SeqCst);
    items.clear();
}
