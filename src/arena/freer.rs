use std::sync::Arc;
use std::sync::atomic::Ordering;

use super::Arena;
use crate::layout::{BATCH_SIZE, SlotId};

/// The producer side of the pipeline.
///
/// Frees are coalesced into batches of up to [`BATCH_SIZE`] and pushed into the
/// shared index ring with a single Release store.
pub struct Freer {
    arena: Arc<Arena>,
    pending: [u32; BATCH_SIZE],
    len: usize,
}

impl Freer {
    pub(crate) fn new(arena: Arc<Arena>) -> Self {
        Self {
            arena,
            pending: [0; BATCH_SIZE],
            len: 0,
        }
    }

    /// Return a slot to the arena.
    ///
    /// Automatically flushes when the pending batch fills. Call [`Freer::flush`]
    /// to make a partial batch visible immediately.
    pub fn free(&mut self, id: SlotId) {
        if self.len == BATCH_SIZE {
            self.flush();
            assert!(
                self.len < BATCH_SIZE,
                "free list full: slot ownership invariant violated"
            );
        }

        self.pending[self.len] = id.index();
        self.len += 1;
        self.arena.stats.freed.fetch_add(1, Ordering::Relaxed);

        if self.len == BATCH_SIZE {
            self.flush();
        }
    }

    /// Return several slots and flush immediately.
    pub fn free_batch(&mut self, ids: &[SlotId]) {
        for id in ids {
            self.free(*id);
        }
        self.flush();
    }

    /// Push the pending batch into the shared ring.
    ///
    /// Returns how many indices were accepted. A short flush retains the
    /// remainder for the next call.
    pub fn flush(&mut self) -> usize {
        if self.len == 0 {
            return 0;
        }

        let pushed = self.arena.ring.push_batch(&self.pending[..self.len]);
        if pushed < self.len {
            self.pending.copy_within(pushed..self.len, 0);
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

    /// Number of frees waiting for the next flush.
    #[inline]
    pub fn pending(&self) -> usize {
        self.len
    }
}

impl Drop for Freer {
    fn drop(&mut self) {
        self.flush();
    }
}

impl core::fmt::Debug for Freer {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("Freer").field("pending", &self.len).finish()
    }
}
