//! WebAssembly exports: the C API of `ricemath-spectral-est-capi` plus two memory functions.
//! The JavaScript module in `wasm/js/` builds the request structs in this memory.
//! There is no wasm-bindgen. Each export is a plain named wasm function.
use core::ptr;
extern crate alloc;
use alloc::alloc::{Layout, alloc_zeroed, dealloc};

pub use ricemath_spectral_est_capi::*;

/// Alignment of every block. It covers `f64` and pointers.
const ALIGN: usize = 8;

/// Gives a zeroed block of `bytes` bytes, or null when `bytes` is zero or memory is full.
#[unsafe(no_mangle)]
pub extern "C" fn rm_wasm_alloc(bytes: usize) -> *mut u8 {
    let Ok(layout) = Layout::from_size_align(bytes, ALIGN) else {
        return ptr::null_mut();
    };
    if bytes == 0 {
        return ptr::null_mut();
    }
    // SAFETY: the layout has a nonzero size.
    unsafe { alloc_zeroed(layout) }
}

/// Gives back a block from `rm_wasm_alloc`. The size must be the size of the allocation.
///
/// # Safety
/// `block` is null or comes from `rm_wasm_alloc(bytes)` and is not freed yet.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_wasm_free(block: *mut u8, bytes: usize) {
    let Ok(layout) = Layout::from_size_align(bytes, ALIGN) else {
        return;
    };
    if block.is_null() || bytes == 0 {
        return;
    }
    // SAFETY: the caller contract says the block has this layout.
    unsafe { dealloc(block, layout) }
}
