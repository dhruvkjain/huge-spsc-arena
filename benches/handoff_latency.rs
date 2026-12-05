//! Tail-latency measurement with hdrhistogram.
//!
//! Deliberately not a criterion benchmark: criterion's sampling harness adds
//! its own variance. This records every local alloc/free batch round trip and
//! prints p50/p99/p99.9.
//!
//! Run with:
//!
//! ```bash
//! cargo bench --bench handoff_latency
//! ```

use std::sync::Arc;
use std::time::Instant;

use hdrhistogram::Histogram;
use huge_spsc_arena::{Arena, SlotId};

const ROUNDS: u64 = 1_000_000;
const BATCH: usize = 32;

fn main() {
    let arena = Arc::new(Arena::with_page_count(16).expect("arena"));
    let (mut allocator, mut freer) = arena.clone().split();

    let mut ids = [SlotId::from_index(0); BATCH];
    let mut histogram = Histogram::<u64>::new(3).expect("histogram");

    for _ in 0..ROUNDS {
        let start = Instant::now();
        let n = allocator.alloc_batch(&mut ids);
        freer.free_batch(&ids[..n]);
        let elapsed_ns = start.elapsed().as_nanos() as u64;
        histogram.record(elapsed_ns).expect("record");
    }

    println!(
        "rounds={ROUNDS} batch={BATCH} samples={} mapping={:?}",
        histogram.len(),
        arena.mapping_kind()
    );
    println!(
        "p50={}ns p99={}ns p99.9={}ns max={}ns",
        histogram.value_at_quantile(0.50),
        histogram.value_at_quantile(0.99),
        histogram.value_at_quantile(0.999),
        histogram.max(),
    );
    println!("stats={:?}", arena.stats().snapshot());
}
