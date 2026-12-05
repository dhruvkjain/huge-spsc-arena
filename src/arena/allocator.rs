use std::sync::Arc;
use std::sync::atomic::Ordering;

use super::Arena;
use crate::layout::{BATCH_SIZE, SlotId};

/// The consumer side of the pipeline.
///
/// Keeps a small LIFO cache of free indices. When the cache is empty it drains
/// up to [`BATCH_SIZE`] indices from the shared ring, then reuses the most
/// recently freed index first.
pub struct Allocator {
    arena: Arc<Arena>,
    cache: [u32; BATCH_SIZE],
    len: usize,
}

impl Allocator {
    pub(crate) fn new(arena: Arc<Arena>) -> Self {
        Self {
            arena,
            cache: [0; BATCH_SIZE],
            len: 0,
        }
    }

    /// Allocate one slot, or `None` if every slot is currently in use.
    #[inline]
    pub fn alloc(&mut self) -> Option<SlotId> {
        if self.len == 0 {
            self.refill();
        }
        if self.len == 0 {
            return None;
        }

        self.len -= 1;
        let index = self.cache[self.len];
        self.arena.stats.allocated.fetch_add(1, Ordering::Relaxed);
        Some(SlotId::from_index(index))
    }

    /// Allocate up to `out.len()` slots; returns how many were written.
    pub fn alloc_batch(&mut self, out: &mut [SlotId]) -> usize {
        let mut n = 0;
        while n < out.len() {
            if self.len == 0 {
                self.refill();
                if self.len == 0 {
                    break;
                }
            }

            self.len -= 1;
            out[n] = SlotId::from_index(self.cache[self.len]);
            n += 1;
        }

        if n > 0 {
            self.arena
                .stats
                .allocated
                .fetch_add(n as u64, Ordering::Relaxed);
        }
        n
    }

    /// Number of indices currently held in the local cache.
    #[inline]
    pub fn cached(&self) -> usize {
        self.len
    }

    /// Return unallocated cached indices to the shared ring.
    ///
    /// This is a *producer* action. Only call it during teardown or in
    /// single-threaded tests, when no [`super::Freer`] is active.
    pub fn recycle_cache(&mut self) -> usize {
        if self.len == 0 {
            return 0;
        }

        let pushed = self.arena.ring.push_batch(&self.cache[..self.len]);
        if pushed < self.len {
            self.cache.copy_within(pushed..self.len, 0);
            self.len -= pushed;
        } else {
            self.len = 0;
        }

        self.arena
            .stats
            .returned
            .fetch_add(pushed as u64, Ordering::Relaxed);
        pushed
    }

    fn refill(&mut self) {
        let mut tmp = [0u32; BATCH_SIZE];
        let n = self.arena.ring.drain_batch(&mut tmp);

        if n == 0 {
            self.arena
                .stats
                .empty_refills
                .fetch_add(1, Ordering::Relaxed);
            return;
        }

        // The ring drains in FIFO order (oldest -> newest). Copying the batch in
        // order and popping from the end makes the newest freed index the first
        // one reused: the LIFO "hot stack" behaviour.
        self.cache[..n].copy_from_slice(&tmp[..n]);
        self.len = n;

        self.arena.stats.refills.fetch_add(1, Ordering::Relaxed);
        self.arena
            .stats
            .drained
            .fetch_add(n as u64, Ordering::Relaxed);
    }
}

impl core::fmt::Debug for Allocator {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("Allocator")
            .field("cached", &self.len)
            .finish()
    }
}
