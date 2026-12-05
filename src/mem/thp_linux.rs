//! Linux transparent-huge-page fallback.
//!
//! This does not reserve a pool: it asks the kernel to back the anonymous
//! mapping with 2 MiB pages (`MADV_HUGEPAGE`) and, on Linux >= 6.1, eagerly
//! collapses it (`MADV_COLLAPSE`). Both `madvise` calls are best effort.

use std::io;
use std::ptr;

use super::{MappingKind, Region};

// Linux 6.1+, not always exposed by libc.
const MADV_COLLAPSE: libc::c_int = 25;

/// Map an anonymous region and request transparent huge pages.
pub fn try_map(len: usize) -> io::Result<Region> {
    // SAFETY: anonymous private mapping with no file descriptor.
    let ptr = unsafe {
        libc::mmap(
            ptr::null_mut(),
            len,
            libc::PROT_READ | libc::PROT_WRITE,
            libc::MAP_PRIVATE | libc::MAP_ANONYMOUS,
            -1,
            0,
        )
    };

    if ptr == libc::MAP_FAILED {
        return Err(io::Error::last_os_error());
    }

    // SAFETY: `ptr` is a valid mapping of `len` bytes. Advice failures are
    // non-fatal: the mapping is still usable with regular pages.
    unsafe {
        libc::madvise(ptr, len, libc::MADV_HUGEPAGE);
        libc::madvise(ptr, len, MADV_COLLAPSE);
    }

    // SAFETY: ownership of the mapping moves into the returned `Region`.
    Ok(unsafe { Region::from_raw(ptr.cast::<u8>(), len, MappingKind::Transparent) })
}

/// # Safety
///
/// `ptr` must be a mapping returned by [`try_map`] with the same `len`.
pub unsafe fn unmap(ptr: *mut u8, len: usize) {
    // SAFETY: guaranteed by the caller.
    unsafe {
        libc::munmap(ptr.cast(), len);
    }
}
