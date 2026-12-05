use std::collections::HashSet;
use std::sync::{Arc, mpsc};
use std::thread;
use std::time::{Duration, Instant};

use huge_spsc_arena::{Arena, SlotId};

#[test]
#[should_panic(expected = "split called more than once")]
fn split_is_single_use() {
    let arena = Arc::new(Arena::with_page_count(1).unwrap());
    let _pair = arena.clone().split();
    let _second = arena.split();
}

#[test]
fn allocates_every_slot_exactly_once() {
    let arena = Arc::new(Arena::with_page_count(1).unwrap());
    let (mut allocator, mut freer) = arena.clone().split();
    let total = arena.slot_count();

    let mut seen = HashSet::with_capacity(total);
    for _ in 0..total {
        let id = allocator.alloc().expect("slot");
        assert!(seen.insert(id), "duplicate slot id {id}");
    }
    assert!(allocator.alloc().is_none(), "arena over-allocated");

    let ids: Vec<_> = seen.into_iter().collect();
    freer.free_batch(&ids);

    let mut again = HashSet::with_capacity(total);
    for _ in 0..total {
        let id = allocator.alloc().expect("slot after free");
        assert!(again.insert(id), "duplicate slot id after recycle {id}");
    }
    assert_eq!(again.len(), total);
}

#[test]
fn local_cache_reuses_newest_first() {
    let arena = Arc::new(Arena::with_page_count(1).unwrap());
    let (mut allocator, mut freer) = arena.clone().split();
    let total = arena.slot_count();

    // Drain the ring and the allocator cache completely.
    let all: Vec<SlotId> = (0..total)
        .map(|_| allocator.alloc().expect("slot"))
        .collect();

    let (a, b, c) = (all[0], all[1], all[2]);
    freer.free(a);
    freer.free(b);
    freer.free(c);
    freer.flush();

    // The ring is FIFO, but the local cache pops LIFO.
    assert_eq!(allocator.alloc(), Some(c));
    assert_eq!(allocator.alloc(), Some(b));
    assert_eq!(allocator.alloc(), Some(a));
}

// Miri serializes threads and is far too slow for the 10-second wall-clock
// guard; the cross-thread path is covered by normal `cargo test`.
#[cfg_attr(miri, ignore)]
#[test]
fn cross_thread_roundtrip() {
    let arena = Arc::new(Arena::with_page_count(1).unwrap());
    let total = arena.slot_count();
    let (mut allocator, mut freer) = arena.clone().split();

    let ids: Vec<SlotId> = (0..total)
        .map(|_| allocator.alloc().expect("slot"))
        .collect();

    let (tx, rx) = mpsc::channel::<SlotId>();
    for id in ids {
        tx.send(id).unwrap();
    }
    drop(tx);

    let freer_thread = thread::spawn(move || {
        for id in rx {
            freer.free(id);
        }
        freer.flush();
    });

    let start = Instant::now();
    let mut got = 0;
    while got < total {
        if allocator.alloc().is_some() {
            got += 1;
        } else {
            std::hint::spin_loop();
            assert!(
                start.elapsed() < Duration::from_secs(10),
                "cross-thread roundtrip timed out after {got}/{total}"
            );
        }
    }

    freer_thread.join().unwrap();
    assert_eq!(got, total);
}
