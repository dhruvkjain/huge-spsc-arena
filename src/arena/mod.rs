//! The arena and its paired endpoints.

mod allocator;
mod freer;

pub use allocator::Allocator;
pub use freer::Freer;

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use crate::error::{ArenaError, Result};
use crate::layout::{DEFAULT_PAGES, SLOT_SIZE, SLOTS_PER_PAGE, Slot, SlotId};
use crate::mem::{self, MappingKind, Region};
use crate::ring::IndexRing;
use crate::stats::Stats;

/// A fixed, huge-page-backed array of 4 KiB slots plus its free-list ring.
///
/// The arena itself is shared; all mutation goes through a split
/// [`Allocator`] / [`Freer`] pair.
pub struct Arena {
    region: Region,
    ring: IndexRing,
    slot_count: usize,
    stats: Stats,
    /// Guards the SPSC invariant: exactly one allocator/freer pair per arena.
    split: AtomicBool,
}

impl Arena {
    /// Create the default arena: 256 huge pages (512 MiB, 131,072 slots).
    pub fn new() -> Result<Self> {
        Self::with_page_count(DEFAULT_PAGES)
    }

    /// Create an arena backed by `pages` huge pages.
    ///
    /// The mapping length is `pages * 2 MiB` and the slot count is
    /// `pages * 512`. The free-list ring is sized to the next power of two at
    /// or above the slot count.
    pub fn with_page_count(pages: usize) -> Result<Self> {
        if pages == 0 {
            return Err(ArenaError::Invariant(
                "page count must be greater than zero",
            ));
        }

        let slots = pages
            .checked_mul(SLOTS_PER_PAGE)
            .ok_or(ArenaError::Invariant("slot count overflow"))?;
        if slots > u32::MAX as usize {
            return Err(ArenaError::Invariant("slot count exceeds u32 index space"));
        }

        let bytes = slots
            .checked_mul(SLOT_SIZE)
            .ok_or(ArenaError::Invariant("arena byte length overflow"))?;

        let region = mem::map(bytes)?;

        let capacity = slots
            .checked_next_power_of_two()
            .ok_or(ArenaError::Invariant("ring capacity overflow"))?;
        let ring = IndexRing::with_capacity(capacity);

        // Initially every slot is free. The ring uses its full capacity, so this
        // exactly fills it.
        for index in 0..slots {
            ring.push(index as u32)
                .map_err(|_| ArenaError::Invariant("initial free list does not fit in the ring"))?;
        }

        Ok(Self {
            region,
            ring,
            slot_count: slots,
            stats: Stats::new(),
            split: AtomicBool::new(false),
        })
    }

    /// Split the arena into its two single-threaded endpoints.
    ///
    /// `allocator` must be used by one thread and `freer` by exactly one other
    /// thread.
    ///
    /// # Panics
    ///
    /// Panics if called more than once. A second pair would create a second
    /// producer/consumer and violate the SPSC contract, which would be
    /// undefined behaviour inside the ring.
    pub fn split(self: Arc<Self>) -> (Allocator, Freer) {
        if self.split.swap(true, Ordering::AcqRel) {
            panic!("Arena::split called more than once; only one SPSC pair is allowed");
        }

        (Allocator::new(Arc::clone(&self)), Freer::new(self))
    }

    /// Number of 4 KiB slots in this arena.
    #[inline]
    pub fn slot_count(&self) -> usize {
        self.slot_count
    }

    /// Which backend actually backed the mapping.
    #[inline]
    pub fn mapping_kind(&self) -> MappingKind {
        self.region.kind()
    }

    /// Pipeline counters.
    #[inline]
    pub fn stats(&self) -> &Stats {
        &self.stats
    }

    /// Borrow a slot.
    ///
    /// # Safety
    ///
    /// The caller must own `id` (it came from [`Allocator::alloc`] and has not
    /// been returned yet), `id` must belong to this arena, and no `&mut` to the
    /// same slot may exist.
    #[inline]
    pub unsafe fn slot(&self, id: SlotId) -> &Slot {
        debug_assert!((id.index() as usize) < self.slot_count);
        let base = self.region.as_ptr().cast::<Slot>();
        // SAFETY: in-range, owned, exclusively borrowed by the caller.
        unsafe { &*base.add(id.index() as usize) }
    }

    /// Mutably borrow a slot.
    ///
    /// # Safety
    ///
    /// Same contract as [`Arena::slot`], plus exclusive access.
    ///
    /// Clippy warns about `&mut` from `&self`; here the safety contract, not the
    /// borrow checker, is what guarantees exclusivity. The arena is shared
    /// through `Arc`, so `&mut self` is not an option.
    #[allow(clippy::mut_from_ref)]
    #[inline]
    pub unsafe fn slot_mut(&self, id: SlotId) -> &mut Slot {
        debug_assert!((id.index() as usize) < self.slot_count);
        let base = self.region.as_ptr().cast::<Slot>();
        // SAFETY: in-range, owned, and exclusively borrowed by the caller.
        unsafe { &mut *base.add(id.index() as usize) }
    }

    /// Borrow a slot as bytes.
    ///
    /// # Safety
    ///
    /// Same contract as [`Arena::slot`].
    #[inline]
    pub unsafe fn slot_bytes(&self, id: SlotId) -> &[u8] {
        // SAFETY: delegated to `slot`.
        unsafe { &self.slot(id).0 }
    }

    /// Mutably borrow a slot as bytes.
    ///
    /// # Safety
    ///
    /// Same contract as [`Arena::slot_mut`].
    #[allow(clippy::mut_from_ref)]
    #[inline]
    pub unsafe fn slot_bytes_mut(&self, id: SlotId) -> &mut [u8] {
        // SAFETY: delegated to `slot_mut`.
        unsafe { &mut self.slot_mut(id).0 }
    }
}

impl core::fmt::Debug for Arena {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("Arena")
            .field("slot_count", &self.slot_count)
            .field("mapping_kind", &self.mapping_kind())
            .field("stats", &self.stats.snapshot())
            .finish()
    }
}
