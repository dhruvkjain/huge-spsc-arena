use std::sync::Arc;

use huge_spsc_arena::Arena;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 1 page = 2 MiB = 512 slots. Use Arena::new() for the full 512 MiB arena.
    let arena = Arc::new(Arena::with_page_count(1)?);
    println!(
        "mapping={:?} slots={}",
        arena.mapping_kind(),
        arena.slot_count()
    );

    let (mut allocator, mut freer) = arena.clone().split();

    let id = allocator.alloc().expect("a free slot");
    // SAFETY: `id` is exclusively ours until it is returned below.
    unsafe {
        arena.slot_bytes_mut(id)[..5].copy_from_slice(b"hello");
    }
    freer.free(id);
    freer.flush();

    println!("stats={:?}", arena.stats().snapshot());
    Ok(())
}
