// SPDX-License-Identifier: Apache-2.0
//! Raw calls for a page (work/CSK-006/API.md). The only `unsafe` code of this crate.
//!
//! A page copies the secret and the ciphertexts into buffers from [`ce_alloc`], calls
//! [`ce_open_payment`], reads the amount, and returns the buffers with [`ce_free`], which wipes
//! them.
#![allow(unsafe_code)]

use std::alloc::{alloc_zeroed, dealloc, Layout};

use sik_ce_crypto::types::TRANSFER_CT_LEN_WITH_AUDITOR;

use crate::open_payment;

/// The payment was opened and the amount written.
pub const OPENED: i32 = 0;
/// Wrong key, or a part of the amount is out of range (SPEC.md 14.6). Nothing was written.
pub const NOT_THIS_KEY: i32 = 1;
/// Null pointer, wrong length, malformed point or secret, or no auditor copy. Nothing written.
pub const BAD_INPUT: i32 = 2;

/// A zeroed buffer of `len` bytes, or null if `len` is 0 or memory ran out.
#[no_mangle]
pub extern "C" fn ce_alloc(len: usize) -> *mut u8 {
    match Layout::array::<u8>(len) {
        // SAFETY: the layout has a non-zero size.
        Ok(layout) if len > 0 => unsafe { alloc_zeroed(layout) },
        _ => core::ptr::null_mut(),
    }
}

/// Wipe and release a buffer. Null is ignored.
///
/// # Safety
/// `ptr` came from `ce_alloc(len)` with this same `len` and was not freed before.
#[no_mangle]
pub unsafe extern "C" fn ce_free(ptr: *mut u8, len: usize) {
    let Ok(layout) = Layout::array::<u8>(len) else {
        return;
    };
    if ptr.is_null() || len == 0 {
        return;
    }
    // SAFETY: by the contract above, `ptr` is a live allocation of exactly `len` bytes made with
    // this layout. The writes are volatile so that they are not dropped before the release.
    unsafe {
        for i in 0..len {
            ptr.add(i).write_volatile(0);
        }
        dealloc(ptr, layout);
    }
}

/// Open the payment of `ct_len` bytes at `ct_ptr` with the 32-byte secret at `secret_ptr`.
/// Returns [`OPENED`] and writes the amount as 8 little-endian bytes at `out_ptr`, or returns
/// [`NOT_THIS_KEY`] or [`BAD_INPUT`].
///
/// # Safety
/// Each pointer is null or points to a live buffer: 32 readable bytes at `secret_ptr`, `ct_len`
/// readable bytes at `ct_ptr`, 8 writable bytes at `out_ptr`.
#[no_mangle]
pub unsafe extern "C" fn ce_open_payment(
    secret_ptr: *const u8,
    ct_ptr: *const u8,
    ct_len: usize,
    out_ptr: *mut u8,
) -> i32 {
    if secret_ptr.is_null()
        || ct_ptr.is_null()
        || out_ptr.is_null()
        || ct_len > TRANSFER_CT_LEN_WITH_AUDITOR
    {
        return BAD_INPUT;
    }
    // SAFETY: not null, and readable for these lengths by the contract above; bytes have no
    // alignment. Both borrows end before anything is written to `out_ptr`.
    let opened = unsafe {
        open_payment(
            &*secret_ptr.cast::<[u8; 32]>(),
            core::slice::from_raw_parts(ct_ptr, ct_len),
        )
    };
    match opened {
        Ok(Some(amount)) => {
            // SAFETY: not null, and writable for 8 bytes by the contract above; an array of
            // bytes has no alignment.
            unsafe { out_ptr.cast::<[u8; 8]>().write(amount.to_le_bytes()) };
            OPENED
        }
        Ok(None) => NOT_THIS_KEY,
        Err(_) => BAD_INPUT,
    }
}
