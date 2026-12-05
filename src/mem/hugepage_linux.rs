//! Linux explicit huge-page backend.
//!
//! Maps `len` bytes with `MAP_HUGETLB | MAP_HUGE_2MB`. The kernel draws from the
//! 2 MiB huge-page pool (`vm.nr_hugepages`); if the pool is exhausted `mmap`
//! fails and [`crate::mem::map`] falls back.

use std::io;
use std::ptr;

use super::{MappingKind, Region};

// MAP_HUGE_SHIFT and MAP_HUGE_2MB are stable Linux UAPI values but are not
// exposed by every libc version. 21 << 26 selects a 2 MiB huge page.
const MAP_HUGE_SHIFT: libc::c_int = 26;
const MAP_HUGE_2MB: libc::c_int = 21 << MAP_HUGE_SHIFT;

/// Try to map an explicit 2 MiB huge-page region.
pub fn try_map(len: usize) -> io::Result<Region> {
    let flags = libc::MAP_PRIVATE | libc::MAP_ANONYMOUS | libc::MAP_HUGETLB | MAP_HUGE_2MB;

    // SAFETY: anonymous private mapping with no file descriptor.
    let ptr = unsafe {
        libc::mmap(
            ptr::null_mut(),
            len,
            libc::PROT_READ | libc::PROT_WRITE,
            flags,
            -1,
            0,
        )
    };

    if ptr == libc::MAP_FAILED {
        return Err(io::Error::last_os_error());
    }

    // SAFETY: `ptr` is a valid mapping of `len` bytes owned by the returned
    // `Region`, which will unmap it on drop.
    Ok(unsafe { Region::from_raw(ptr.cast::<u8>(), len, MappingKind::HugePages) })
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
