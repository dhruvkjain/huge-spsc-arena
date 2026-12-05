//! Index rings.
//!
//! The arena's shared free list is a bounded SPSC FIFO of `u32` slot indices.
//! Payloads stay in the arena; only indices cross the thread boundary.

mod vyukov;

pub use vyukov::{Full, IndexRing};
