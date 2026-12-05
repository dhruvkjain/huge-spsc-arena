use std::sync::Arc;

use huge_spsc_arena::Arena;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 1 page = 2 MiB = 512 slots, so the demo is cheap to run.
    let arena = Arc::new(Arena::with_page_count(1)?);
    println!(
        "mapping={:?} slots={}",
        arena.mapping_kind(),
        arena.slot_count()
    );

    let (mut allocator, mut freer) = arena.clone().split();

    let id = allocator.alloc().expect("a free slot");
    // SAFETY: we own `id` until `freer.free(id)` below.
    unsafe {
        arena.slot_bytes_mut(id)[..5].copy_from_slice(b"hello");
    }

    // SAFETY: still exclusively owned.
    let payload = unsafe { arena.slot_bytes(id)[..5].to_vec() };
    println!(
        "{id} (page {}, offset {}) contains {:?}",
        id.page(),
        id.offset_in_page(),
        String::from_utf8_lossy(&payload)
    );

    freer.free(id);
    freer.flush();

    println!("stats={:?}", arena.stats().snapshot());
    Ok(())
}
