use core::cell::{Cell, UnsafeCell};
use core::sync::atomic::{AtomicUsize, Ordering};

use crate::pad::Padded;

/// Returned when the ring has no space for a push.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Full;

/// Bounded SPSC FIFO of `u32` slot indices.
///
/// This is the Vyukov bounded queue with per-side cached cursors. The producer
/// owns `tail` and `cached_head`; the consumer owns `head` and `cached_tail`.
/// The ring is used at full capacity: with raw (unmasked) cursors, full is
/// `tail - head == capacity` and empty is `tail == head`, so no sentinel slot is
/// wasted.
///
/// # Contract
///
/// Exactly one thread may call [`IndexRing::push`] / [`IndexRing::push_batch`]
/// and exactly one *different* thread may call [`IndexRing::pop`] /
/// [`IndexRing::drain_batch`]. Roles never run concurrently, but a role may
/// migrate between threads when the hand-off is synchronized (for example,
/// initialization pushes on the constructing thread before the arena is sent to
/// the freer thread).
pub struct IndexRing {
    buf: Box<[UnsafeCell<u32>]>,
    mask: usize,
    /// Written by the consumer only.
    head: Padded<AtomicUsize>,
    /// Written by the producer only.
    tail: Padded<AtomicUsize>,
    /// Producer-private cache of the consumer cursor.
    cached_head: Padded<Cell<usize>>,
    /// Consumer-private cache of the producer cursor.
    cached_tail: Padded<Cell<usize>>,
}

// SAFETY: the SPSC contract above guarantees that no ring cell is accessed by
// both roles at the same time. Cross-thread visibility of cell writes is
// established by the Release/Acquire pair on `tail` and `head`.
unsafe impl Sync for IndexRing {}

impl IndexRing {
    /// Create a ring with `capacity` entries.
    ///
    /// # Panics
    ///
    /// Panics if `capacity` is zero or not a power of two.
    pub fn with_capacity(capacity: usize) -> Self {
        assert!(capacity > 0, "ring capacity must be non-zero");
        assert!(
            capacity.is_power_of_two(),
            "ring capacity must be a power of two"
        );

        let buf: Box<[UnsafeCell<u32>]> = (0..capacity).map(|_| UnsafeCell::new(0)).collect();

        Self {
            buf,
            mask: capacity - 1,
            head: Padded::new(AtomicUsize::new(0)),
            tail: Padded::new(AtomicUsize::new(0)),
            cached_head: Padded::new(Cell::new(0)),
            cached_tail: Padded::new(Cell::new(0)),
        }
    }

    /// Number of index cells.
    #[inline]
    pub fn capacity(&self) -> usize {
        self.buf.len()
    }

    /// Approximate number of queued indices.
    #[inline]
    pub fn len(&self) -> usize {
        let tail = self.tail.load(Ordering::Acquire);
        let head = self.head.load(Ordering::Relaxed);
        tail.wrapping_sub(head)
    }

    /// Whether the ring currently appears empty.
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.head.load(Ordering::Relaxed) == self.tail.load(Ordering::Acquire)
    }

    /// Whether the ring currently appears full.
    #[inline]
    pub fn is_full(&self) -> bool {
        let tail = self.tail.load(Ordering::Relaxed);
        let head = self.head.load(Ordering::Acquire);
        tail.wrapping_sub(head) >= self.capacity()
    }

    /// Push one index (producer side).
    #[inline]
    pub fn push(&self, value: u32) -> Result<(), Full> {
        let tail = self.tail.load(Ordering::Relaxed);
        let mut head = self.cached_head.get();

        if tail.wrapping_sub(head) >= self.capacity() {
            head = self.head.load(Ordering::Acquire);
            self.cached_head.set(head);
            if tail.wrapping_sub(head) >= self.capacity() {
                return Err(Full);
            }
        }

        // SAFETY: the producer exclusively owns `tail & mask` until it publishes
        // the new tail. The consumer cannot reach this cell because it is not
        // part of the occupied prefix.
        unsafe {
            *self.buf.get_unchecked(tail & self.mask).get() = value;
        }
        self.tail.store(tail.wrapping_add(1), Ordering::Release);
        Ok(())
    }

    /// Push up to `values.len()` indices (producer side).
    ///
    /// Returns how many were accepted. A short push means the ring is full.
    pub fn push_batch(&self, values: &[u32]) -> usize {
        let tail = self.tail.load(Ordering::Relaxed);
        let mut head = self.cached_head.get();

        if tail.wrapping_sub(head) >= self.capacity() {
            head = self.head.load(Ordering::Acquire);
            self.cached_head.set(head);
        }

        let mut free = self.capacity().saturating_sub(tail.wrapping_sub(head));

        // A cached head can only make us *under*-estimate free space. If the
        // whole batch does not fit, refresh once before giving up on the tail
        // of the batch.
        if free < values.len() {
            let latest = self.head.load(Ordering::Acquire);
            if latest.wrapping_sub(head) > 0 {
                head = latest;
                self.cached_head.set(head);
                free = self.capacity().saturating_sub(tail.wrapping_sub(head));
            }
        }

        let n = values.len().min(free);

        for (i, &value) in values[..n].iter().enumerate() {
            // SAFETY: see `push`; only the producer writes this prefix, and the
            // prefix was checked to have at least `n` free cells.
            unsafe {
                *self
                    .buf
                    .get_unchecked(tail.wrapping_add(i) & self.mask)
                    .get() = value;
            }
        }

        if n > 0 {
            self.tail.store(tail.wrapping_add(n), Ordering::Release);
        }
        n
    }

    /// Pop one index (consumer side).
    #[inline]
    pub fn pop(&self) -> Option<u32> {
        let head = self.head.load(Ordering::Relaxed);
        let mut tail = self.cached_tail.get();

        if head == tail {
            tail = self.tail.load(Ordering::Acquire);
            self.cached_tail.set(tail);
            if head == tail {
                return None;
            }
        }

        // SAFETY: `head != tail`, so this cell was published by the producer and
        // the consumer is the only reader. The subsequent Release store prevents
        // the producer from overwriting it until this read happens-before.
        let value = unsafe { *self.buf.get_unchecked(head & self.mask).get() };
        self.head.store(head.wrapping_add(1), Ordering::Release);
        Some(value)
    }

    /// Drain up to `out.len()` indices (consumer side).
    ///
    /// Returns how many were written to `out`.
    pub fn drain_batch(&self, out: &mut [u32]) -> usize {
        let head = self.head.load(Ordering::Relaxed);
        let mut tail = self.cached_tail.get();

        if head == tail {
            tail = self.tail.load(Ordering::Acquire);
            self.cached_tail.set(tail);
        }

        let mut avail = tail.wrapping_sub(head).min(out.len());

        // A cached tail can only make us *under*-estimate available items. If
        // the output is not full, refresh once so one drain can pick up items
        // published since the last refill.
        if avail < out.len() {
            let latest = self.tail.load(Ordering::Acquire);
            if latest.wrapping_sub(head) > tail.wrapping_sub(head) {
                tail = latest;
                self.cached_tail.set(tail);
                avail = tail.wrapping_sub(head).min(out.len());
            }
        }
        for (i, slot) in out.iter_mut().take(avail).enumerate() {
            // SAFETY: the `[head, head + avail)` range was published and this is
            // the only reader.
            *slot = unsafe {
                *self
                    .buf
                    .get_unchecked(head.wrapping_add(i) & self.mask)
                    .get()
            };
        }

        if avail > 0 {
            self.head.store(head.wrapping_add(avail), Ordering::Release);
        }
        avail
    }
}

impl core::fmt::Debug for IndexRing {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("IndexRing")
            .field("capacity", &self.capacity())
            .field("len", &self.len())
            .finish()
    }
}
