//! Memory backends and NUMA helpers.
//!
//! Linux is the primary target: a `MAP_HUGETLB | MAP_HUGE_2MB` mapping, with
//! optional transparent-huge-page and aligned-anonymous fallbacks. The fallback
//! keeps the crate buildable and testable on Windows, macOS, and CI.

pub mod anonymous_fallback;
#[cfg(target_os = "linux")]
pub mod hugepage_linux;
#[cfg(target_os = "linux")]
pub mod thp_linux;

#[cfg(all(target_os = "linux", feature = "numa"))]
pub mod numa;

use core::ptr::NonNull;
use std::io;

/// Which backend produced a [`Region`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MappingKind {
    /// Explicit 2 MiB huge pages (`MAP_HUGETLB`).
    #[cfg(target_os = "linux")]
    HugePages,
    /// Transparent huge pages requested with `madvise`.
    #[cfg(target_os = "linux")]
    Transparent,
    /// Aligned anonymous allocation; no huge-page guarantee.
    Anonymous,
}

/// An owned virtual-memory region.
///
/// `Region` is `Send + Sync` because slot ownership is enforced at the arena
/// level, not by this type.
pub struct Region {
    ptr: NonNull<u8>,
    len: usize,
    kind: MappingKind,
}

impl Region {
    /// # Safety
    ///
    /// `ptr` must point to a valid mapping of `len` bytes produced by the
    /// backend identified by `kind`, and ownership must be transferred exactly
    /// once.
    pub(crate) unsafe fn from_raw(ptr: *mut u8, len: usize, kind: MappingKind) -> Self {
        Self {
            ptr: NonNull::new(ptr).expect("mapping pointer must be non-null"),
            len,
            kind,
        }
    }

    /// Base address of the region.
    #[inline]
    pub fn as_ptr(&self) -> *mut u8 {
        self.ptr.as_ptr()
    }

    /// Region length in bytes.
    #[inline]
    pub fn len(&self) -> usize {
        self.len
    }

    /// Whether the region is empty (always false for a valid mapping).
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Backend that produced this region.
    #[inline]
    pub fn kind(&self) -> MappingKind {
        self.kind
    }
}

impl Drop for Region {
    fn drop(&mut self) {
        // SAFETY: `from_raw` recorded the matching backend and length.
        unsafe {
            match self.kind {
                #[cfg(target_os = "linux")]
                MappingKind::HugePages => {
                    hugepage_linux::unmap(self.ptr.as_ptr(), self.len);
                }
                #[cfg(target_os = "linux")]
                MappingKind::Transparent => {
                    thp_linux::unmap(self.ptr.as_ptr(), self.len);
                }
                MappingKind::Anonymous => {
                    anonymous_fallback::unmap(self.ptr.as_ptr(), self.len);
                }
            }
        }
    }
}

// SAFETY: the region is a plain byte mapping. The arena's slot ownership rules,
// not the allocator, provide exclusivity for writes.
unsafe impl Send for Region {}
unsafe impl Sync for Region {}

/// Map `len` bytes using the best available backend.
///
/// Order on Linux: explicit huge pages, then (feature `thp-fallback`)
/// transparent huge pages, then the aligned anonymous fallback. Set
/// `HUGE_SPSC_FORCE_ANON=1` to skip the Linux-specific paths.
pub fn map(len: usize) -> io::Result<Region> {
    if std::env::var_os("HUGE_SPSC_FORCE_ANON").is_some() {
        return anonymous_fallback::map(len);
    }

    #[cfg(target_os = "linux")]
    {
        match hugepage_linux::try_map(len) {
            Ok(region) => return Ok(region),
            Err(err) => {
                // Huge pages are usually unavailable to unprivileged or
                // containerised processes. Fall through; `mapping_kind()`
                // tells the caller what actually happened.
                let _ = err;
            }
        }

        #[cfg(feature = "thp-fallback")]
        {
            if let Ok(region) = thp_linux::try_map(len) {
                return Ok(region);
            }
        }
    }

    anonymous_fallback::map(len)
}
