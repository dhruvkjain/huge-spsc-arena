//! NUMA + pinning demo.
//!
//! Run on Linux with:
//!
//! ```bash
//! sudo ./scripts/hugepages.sh 256
//! cargo run --release --features numa --example numa_pipeline
//! ```
//!
//! In production, bind both the allocator and the freer thread before their
//! first touch of arena memory. The demo keeps everything on one node so it
//! stays easy to read.

#[cfg(all(target_os = "linux", feature = "numa"))]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    use std::sync::Arc;

    use huge_spsc_arena::Arena;
    use huge_spsc_arena::mem::numa;
    use huge_spsc_arena::pin::pin_to_core;

    let node = 0usize;
    numa::bind_current_thread(node)?;
    pin_to_core(node)?;

    let arena = Arc::new(Arena::with_page_count(1)?);
    let (mut allocator, mut freer) = arena.clone().split();

    for _ in 0..1024 {
        let id = allocator.alloc().expect("a free slot");
        // First touch: physical memory is placed according to the mempolicy
        // active on this thread.
        unsafe {
            arena.slot_bytes_mut(id)[0] = 1;
        }
        freer.free(id);
    }
    freer.flush();

    let (cpu, current_node) = numa::current_cpu_and_node()?;
    println!(
        "mapping={:?} slots={} cpu={cpu} node={current_node:?} stats={:?}",
        arena.mapping_kind(),
        arena.slot_count(),
        arena.stats().snapshot()
    );
    Ok(())
}

#[cfg(not(all(target_os = "linux", feature = "numa")))]
fn main() {
    eprintln!("run on Linux with `--features numa` to use this example");
}
