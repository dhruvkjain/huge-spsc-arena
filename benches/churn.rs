use std::sync::Arc;

use criterion::{Criterion, Throughput, black_box, criterion_group, criterion_main};
use huge_spsc_arena::{Arena, SlotId};

fn churn(c: &mut Criterion) {
    let mut group = c.benchmark_group("churn");

    group.throughput(Throughput::Elements(1));
    group.bench_function("alloc_free_one", |b| {
        // 16 pages = 32 MiB = 8192 slots. Each benchmark gets its own arena
        // because `Arena::split` enforces a single SPSC pair.
        let arena = Arc::new(Arena::with_page_count(16).unwrap());
        let (mut allocator, mut freer) = arena.split();

        b.iter(|| {
            let id = allocator.alloc().expect("slot");
            freer.free(id);
            freer.flush();
            black_box(id);
        });
    });

    group.throughput(Throughput::Elements(32));
    group.bench_function("alloc_free_batch32", |b| {
        let arena = Arc::new(Arena::with_page_count(16).unwrap());
        let (mut allocator, mut freer) = arena.split();
        let mut ids = [SlotId::from_index(0); 32];

        b.iter(|| {
            let n = allocator.alloc_batch(&mut ids);
            freer.free_batch(&ids[..n]);
            black_box(n);
        });
    });

    group.finish();
}

criterion_group!(benches, churn);
criterion_main!(benches);
