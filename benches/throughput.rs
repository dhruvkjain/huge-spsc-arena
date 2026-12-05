use std::sync::Arc;

use criterion::measurement::WallTime;
use criterion::{
    BenchmarkGroup, Criterion, Throughput, black_box, criterion_group, criterion_main,
};
use huge_spsc_arena::{Arena, SlotId};

fn bench_batch<const N: usize>(group: &mut BenchmarkGroup<'_, WallTime>, name: &str) {
    group.throughput(Throughput::Elements(N as u64));
    group.bench_function(name, |b| {
        // A fresh arena per batch size: `Arena::split` is single-use.
        let arena = Arc::new(Arena::with_page_count(16).unwrap());
        let (mut allocator, mut freer) = arena.split();
        let mut ids = [SlotId::from_index(0); N];

        b.iter(|| {
            let n = allocator.alloc_batch(&mut ids);
            freer.free_batch(&ids[..n]);
            black_box(n);
        });
    });
}

fn throughput(c: &mut Criterion) {
    let mut group = c.benchmark_group("throughput");

    bench_batch::<1>(&mut group, "batch_1");
    bench_batch::<8>(&mut group, "batch_8");
    bench_batch::<32>(&mut group, "batch_32");
    bench_batch::<128>(&mut group, "batch_128");

    group.finish();
}

criterion_group!(benches, throughput);
criterion_main!(benches);
