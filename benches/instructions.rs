//! Deterministic instruction/cache benchmark with gungraun.
//!
//! gungraun replaces the unmaintained iai-callgrind. It is Linux-only and needs
//! both `valgrind` and the `gungraun-runner` binary:
//!
//! ```bash
//! cargo install gungraun-runner --locked
//! cargo bench --bench instructions
//! ```
//!
//! On non-Linux targets this bench compiles to a no-op so `cargo check
//! --all-targets` keeps working on Windows/macOS.

#![allow(unused_imports)]

#[cfg(target_os = "linux")]
use std::hint::black_box;
#[cfg(target_os = "linux")]
use std::sync::Arc;

#[cfg(target_os = "linux")]
use gungraun::prelude::*;

#[cfg(target_os = "linux")]
use huge_spsc_arena::{Arena, SlotId};

/// Setup runs outside the measured region.
#[cfg(target_os = "linux")]
fn make_arena() -> Arc<Arena> {
    Arc::new(Arena::with_page_count(1).expect("arena"))
}

#[cfg(target_os = "linux")]
#[library_benchmark]
#[bench::run(setup = make_arena)]
fn bench_alloc_free_one(arena: Arc<Arena>) {
    let (mut allocator, mut freer) = arena.split();

    let id = black_box(allocator.alloc().expect("slot"));
    freer.free(id);
    freer.flush();

    // No Freer is active any more, so returning the leftover cache is safe.
    allocator.recycle_cache();
}

#[cfg(target_os = "linux")]
#[library_benchmark]
#[bench::run(setup = make_arena)]
fn bench_alloc_free_batch32(arena: Arc<Arena>) {
    let (mut allocator, mut freer) = arena.split();

    let mut ids = [SlotId::from_index(0); 32];
    let n = black_box(allocator.alloc_batch(&mut ids));
    freer.free_batch(&ids[..n]);

    allocator.recycle_cache();
}

#[cfg(target_os = "linux")]
library_benchmark_group!(
    name = arena_group,
    benchmarks = [bench_alloc_free_one, bench_alloc_free_batch32]
);

#[cfg(target_os = "linux")]
main!(library_benchmark_groups = arena_group);

#[cfg(not(target_os = "linux"))]
fn main() {
    eprintln!("gungraun benchmarks are Linux-only; install valgrind and gungraun-runner");
}
