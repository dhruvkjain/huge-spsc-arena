//! Aligned anonymous fallback backend.
//!
//! This is used on Windows/macOS, when huge pages are unavailable, or when
//! `HUGE_SPSC_FORCE_ANON=1` is set. It requests 2 MiB alignment so the arena's
//! slot geometry and cache-line behaviour stay identical, but it makes no
//! huge-page guarantee.

use std::alloc::{Layout, alloc_zeroed, dealloc};
use std::io;

use super::{MappingKind, Region};
use crate::layout::HUGE_PAGE_SIZE;

fn layout(len: usize) -> io::Result<Layout> {
    Layout::from_size_align(len, HUGE_PAGE_SIZE)
        .map_err(|err| io::Error::new(io::ErrorKind::InvalidInput, err))
}

/// Allocate a zero-filled, 2 MiB-aligned region.
pub fn map(len: usize) -> io::Result<Region> {
    if len == 0 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "cannot map an empty region",
        ));
    }

    let layout = layout(len)?;
    // SAFETY: `layout` has a non-zero size.
    let ptr = unsafe { alloc_zeroed(layout) };
    if ptr.is_null() {
        return Err(io::Error::new(
            io::ErrorKind::OutOfMemory,
            "2 MiB-aligned allocation failed",
        ));
    }

    // SAFETY: `ptr` and `len` describe the allocation created above.
    Ok(unsafe { Region::from_raw(ptr, len, MappingKind::Anonymous) })
}

/// # Safety
///
/// `ptr` must have been returned by [`map`] for the same length.
pub unsafe fn unmap(ptr: *mut u8, len: usize) {
    let layout = layout(len).expect("layout recorded at map time must stay valid");
    // SAFETY: guaranteed by the caller and by the matching `map` call.
    unsafe { dealloc(ptr, layout) };
}
