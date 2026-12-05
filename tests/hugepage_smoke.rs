//! Smoke test for the mapping backend.
//!
//! The arena always falls back to an aligned anonymous mapping, so this test
//! passes on Windows/macOS/CI too. On a Linux host with a huge-page pool it
//! exercises the real `MAP_HUGETLB` path.

use std::sync::Arc;

use huge_spsc_arena::{Arena, MappingKind};

#[test]
fn maps_and_round_trips_a_slot() {
    let arena = Arc::new(Arena::with_page_count(1).unwrap());
    assert_eq!(arena.slot_count(), 512);

    let (mut allocator, mut freer) = arena.clone().split();
    let id = allocator.alloc().expect("slot");

    // SAFETY: exclusive ownership between alloc and free.
    unsafe {
        let bytes = arena.slot_bytes_mut(id);
        bytes[0] = 0xAB;
        bytes[4095] = 0xCD;
        assert_eq!(arena.slot_bytes(id)[0], 0xAB);
        assert_eq!(arena.slot_bytes(id)[4095], 0xCD);
    }

    freer.free(id);
    freer.flush();

    match arena.mapping_kind() {
        #[cfg(target_os = "linux")]
        MappingKind::HugePages => eprintln!("using explicit 2 MiB huge pages"),
        #[cfg(target_os = "linux")]
        MappingKind::Transparent => eprintln!("using transparent huge pages"),
        MappingKind::Anonymous => eprintln!("using the aligned anonymous fallback"),
    }
}
