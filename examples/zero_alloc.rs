//! Zero-hot-path-allocation proof.
//!
//! Run with dhat installed as the global allocator:
//!
//! ```bash
//! cargo run --release --features dhat-heap --example zero_alloc
//! ```
//!
//! dhat reports the process-wide heap profile when the program exits. The
//! ring/cursors are allocated once at startup; steady-state alloc/free must not
//! allocate at all. On Linux the arena itself is `mmap`-backed and invisible to
//! dhat; on the aligned-anonymous fallback it appears as one large init-time
//! allocation, which is still fine — look at the block count during churn.

#[cfg(feature = "dhat-heap")]
#[global_allocator]
static ALLOC: dhat::Alloc = dhat::Alloc;

use std::sync::Arc;

use huge_spsc_arena::{Arena, SlotId};

fn main() {
    #[cfg(feature = "dhat-heap")]
    let _profiler = dhat::Profiler::new_heap();

    let arena = Arc::new(Arena::with_page_count(1).expect("arena"));
    let (mut allocator, mut freer) = arena.clone().split();

    let mut ids = [SlotId::from_index(0); 32];
    for _ in 0..100_000 {
        let n = allocator.alloc_batch(&mut ids);
        freer.free_batch(&ids[..n]);
    }

    println!("stats={:?}", arena.stats().snapshot());
}
