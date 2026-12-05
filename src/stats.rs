use core::sync::atomic::{AtomicU64, Ordering};

use crate::pad::Padded;

/// Cache-padded counters for the arena pipeline.
///
/// Counters are intentionally cheap (`Relaxed`) and only intended for
/// observability, never for synchronization.
#[derive(Debug, Default)]
pub struct Stats {
    /// Slots handed out by the allocator.
    pub allocated: Padded<AtomicU64>,
    /// Slots accepted by the freer.
    pub freed: Padded<AtomicU64>,
    /// Slots actually pushed back into the index ring.
    pub returned: Padded<AtomicU64>,
    /// Successful batch refills of the allocator's local cache.
    pub refills: Padded<AtomicU64>,
    /// Refills that found the ring empty.
    pub empty_refills: Padded<AtomicU64>,
    /// Indices moved out of the ring into the local cache.
    pub drained: Padded<AtomicU64>,
}

impl Stats {
    /// All counters start at zero.
    #[inline]
    pub const fn new() -> Self {
        Self {
            allocated: Padded::new(AtomicU64::new(0)),
            freed: Padded::new(AtomicU64::new(0)),
            returned: Padded::new(AtomicU64::new(0)),
            refills: Padded::new(AtomicU64::new(0)),
            empty_refills: Padded::new(AtomicU64::new(0)),
            drained: Padded::new(AtomicU64::new(0)),
        }
    }

    /// Take a relaxed snapshot of every counter.
    pub fn snapshot(&self) -> StatsSnapshot {
        StatsSnapshot {
            allocated: self.allocated.load(Ordering::Relaxed),
            freed: self.freed.load(Ordering::Relaxed),
            returned: self.returned.load(Ordering::Relaxed),
            refills: self.refills.load(Ordering::Relaxed),
            empty_refills: self.empty_refills.load(Ordering::Relaxed),
            drained: self.drained.load(Ordering::Relaxed),
        }
    }
}

/// Plain copy of [`Stats`] for printing and assertions.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct StatsSnapshot {
    /// See [`Stats::allocated`].
    pub allocated: u64,
    /// See [`Stats::freed`].
    pub freed: u64,
    /// See [`Stats::returned`].
    pub returned: u64,
    /// See [`Stats::refills`].
    pub refills: u64,
    /// See [`Stats::empty_refills`].
    pub empty_refills: u64,
    /// See [`Stats::drained`].
    pub drained: u64,
}
