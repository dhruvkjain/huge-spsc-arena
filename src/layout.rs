use core::mem::{align_of, size_of};

/// Size of one huge page.
pub const HUGE_PAGE_SIZE: usize = 2 * 1024 * 1024;
/// Size of one arena slot.
pub const SLOT_SIZE: usize = 4096;
/// Slots per huge page: 2 MiB / 4 KiB.
pub const SLOTS_PER_PAGE: usize = HUGE_PAGE_SIZE / SLOT_SIZE;
/// Default number of huge pages.
pub const DEFAULT_PAGES: usize = 256;
/// Default total slot count: 256 * 512.
pub const TOTAL_SLOTS: usize = DEFAULT_PAGES * SLOTS_PER_PAGE;
/// Number of indices moved per ring batch.
pub const BATCH_SIZE: usize = 32;

/// One 4 KiB arena slot.
///
/// The slot is aligned to its own size, so adjacent slots never share a cache
/// line. It is deliberately a plain byte array: the arena does not impose a
/// payload format, and free-list metadata lives in the index ring instead of
/// inside the payload.
#[repr(C, align(4096))]
pub struct Slot(pub [u8; SLOT_SIZE]);

const _: () = assert!(size_of::<Slot>() == SLOT_SIZE);
const _: () = assert!(align_of::<Slot>() == SLOT_SIZE);
const _: () = assert!(SLOTS_PER_PAGE == 512);
const _: () = assert!(TOTAL_SLOTS == 131_072);
const _: () = assert!(TOTAL_SLOTS <= u32::MAX as usize);

/// A dense, arena-wide slot index.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct SlotId(u32);

impl SlotId {
    /// Build an id from a dense slot index.
    #[inline]
    pub const fn from_index(index: u32) -> Self {
        Self(index)
    }

    /// Dense arena-wide index.
    #[inline]
    pub const fn index(self) -> u32 {
        self.0
    }

    /// Huge page containing this slot.
    #[inline]
    pub const fn page(self) -> usize {
        self.0 as usize / SLOTS_PER_PAGE
    }

    /// Byte offset of this slot inside its huge page.
    #[inline]
    pub const fn offset_in_page(self) -> usize {
        (self.0 as usize % SLOTS_PER_PAGE) * SLOT_SIZE
    }
}

impl core::fmt::Display for SlotId {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "slot#{}", self.0)
    }
}
