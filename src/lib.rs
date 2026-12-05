//! Huge-page backed single-producer / single-consumer slot arena.
//!
//! The arena owns a fixed region of 2 MiB pages split into 4 KiB slots. A
//! bounded SPSC ring carries **slot indices** (never payloads). The allocator
//! keeps a small local LIFO cache refilled by batch-draining the ring, which
//! gives the "hot stack" reuse pattern while keeping the shared ring a simple,
//! provably correct FIFO.
//!
//! # Example
//!
//! ```
//! use std::sync::Arc;
//! use huge_spsc_arena::Arena;
//!
//! let arena = Arc::new(Arena::with_page_count(1).unwrap());
//! let (mut allocator, mut freer) = arena.clone().split();
//!
//! let id = allocator.alloc().expect("a free slot");
//! unsafe {
//!     arena.slot_mut(id).0[..5].copy_from_slice(b"hello");
//! }
//! freer.free(id);
//! freer.flush();
//! ```
//!
//! # Safety model
//!
//! `alloc()` transfers exclusive ownership of a slot to the caller. The slot may
//! be accessed through [`Arena::slot`] / [`Arena::slot_mut`] only while that
//! ownership is held. It must be returned exactly once through the paired
//! [`Freer`]. Violating this is undefined behaviour in the same way as aliasing
//! a `&mut`.
//!
//! # Thread roles
//!
//! Exactly one thread may call [`Allocator`] methods and exactly one (different)
//! thread may call [`Freer`] methods. Both sides must come from the same
//! [`Arena`] and stay alive for the duration of the pipeline.

#![deny(unsafe_op_in_unsafe_fn)]
#![warn(rust_2018_idioms)]

pub mod arena;
pub mod error;
pub mod layout;
pub mod mem;
pub mod pad;
pub mod pin;
pub mod ring;
pub mod stats;

pub use arena::{Allocator, Arena, Freer};
pub use error::{ArenaError, Result};
pub use layout::{
    BATCH_SIZE, DEFAULT_PAGES, HUGE_PAGE_SIZE, SLOT_SIZE, SLOTS_PER_PAGE, Slot, SlotId, TOTAL_SLOTS,
};
pub use mem::MappingKind;
pub use ring::IndexRing;
pub use stats::StatsSnapshot;
