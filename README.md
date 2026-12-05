# huge-spsc-arena

A huge-page backed **slot arena** for a single-producer / single-consumer pipeline.

- **256 × 2 MiB pages** = 512 MiB, preallocated with `mmap`.
- **512 slots per page**, each slot is **4096 bytes** → **131,072 slots**.
- The SPSC ring carries **`u32` slot indices**, not payloads. Payloads never move.
- The consumer keeps a **local LIFO cache** refilled by **batch-draining 32 indices**
  from the FIFO ring, so the hottest recently-freed slots are reused first.
- `head` / `tail` cursors are on separate **128-byte padded** cache lines.
- Linux first: `MAP_HUGETLB | MAP_HUGE_2MB`, with `MADV_HUGEPAGE` / `MADV_COLLAPSE`
  and an aligned anonymous fallback for Windows/macOS/CI.

> This is the buffer-pool pattern (io_uring / DPDK style): one thread allocates
> slots, the other returns them. A bounded SPSC ring is FIFO; the "LIFO hot stack"
> is the consumer-side cache, not the shared ring.

## Layout

```
arena (512 MiB)
├── page 0 (2 MiB) ─ slot 0 .. slot 511   (4096 B each)
├── page 1 (2 MiB) ─ slot 512 .. 1023
└── ...
    page 255 ─ slot 130560 .. 131071

index ring (u32, 131072 entries, FIFO)
    freer  ──push freed indices──▶  [ ... ]  ──drain 32──▶  allocator
                                                             │
                                                    local LIFO cache (32)
```

## Quick start

```rust
use std::sync::Arc;
use huge_spsc_arena::Arena;

let arena = Arc::new(Arena::with_page_count(1).unwrap()); // 2 MiB, 512 slots
let (mut allocator, mut freer) = arena.clone().split();

let id = allocator.alloc().expect("a free slot");
unsafe {
    arena.slot_mut(id).0[..5].copy_from_slice(b"hello");
}
freer.free(id);
freer.flush();
```

`alloc()` returns a `SlotId`; the caller owns that slot until it is handed to the
`Freer`. Slot access is `unsafe` and requires exclusive ownership.

`Arena::split()` may be called **once per arena**. A second call would create a
second producer/consumer pair, so it panics instead of silently violating the
SPSC contract. Create a fresh arena per pipeline or per benchmark case.

## Features

| Feature | Effect |
| --- | --- |
| `thp-fallback` | Try `MADV_HUGEPAGE` / `MADV_COLLAPSE` before the anonymous fallback. |
| `numa` | `mbind` / `set_mempolicy` helpers and the NUMA example. |
| `checked` | Hook for per-slot generation checks (planned). |
| `dhat-heap` | Installs dhat's global allocator in the zero-allocation example. |

Environment overrides:

- `HUGE_SPSC_FORCE_ANON=1` skips huge pages and uses the aligned anonymous backend.

## Huge pages

```bash
# reserve 512 MiB of 2 MiB huge pages (root)
sudo ./scripts/hugepages.sh 256
cat /sys/kernel/mm/hugepages/hugepages-2048kB/nr_hugepages
```

If the pool is unavailable the arena falls back automatically. Whether WSL2
exposes `/sys/kernel/mm/hugepages` depends on the kernel build: if the path is
missing (common), use `--features thp-fallback`; if it exists, the explicit
`MAP_HUGETLB` path works there too (validated on WSL2 kernel 6.18).

## NUMA

First-touch placement is controlled by CPU pinning **and** the task's memory
policy. Besides `core_affinity`, bind with `numactl` or the `numa` feature:

```bash
./scripts/run_numa.sh 0 cargo run --release --features numa --example numa_pipeline
```

Do not use `MAP_POPULATE` for a NUMA-sensitive arena: it faults every page on
the calling thread's node. Touch from the target thread, or `mbind` + `MADV_POPULATE_WRITE`.

## Results

The latest WSL2 (explicit 2 MiB huge pages) and Windows (aligned anonymous)
runs, including generated Criterion violin/PDF/mean/median/slope plots and
Callgrind profiles, are checked in under [`benchmark-results/`](benchmark-results/README.md).
Open `benchmark-results/wsl2-hugepages/criterion/report/index.html` for the plot
summary.

## Benchmarks and profiling

```bash
# throughput / churn (criterion, wall clock)
cargo bench --bench churn
cargo bench --bench throughput

# tail latency p50 / p99 / p99.9 (hdrhistogram, no criterion overhead)
cargo bench --bench handoff_latency

# instruction / cache / branch counts (gungraun + valgrind, Linux only)
cargo install gungraun-runner --locked   # once
valgrind --version                       # required
cargo bench --bench instructions

# end-to-end wall clock and flamegraph
./scripts/perf.sh
```

`gungraun` replaces the now-unmaintained `iai-callgrind`. It also gives you
Callgrind, Cachegrind, DHAT, Memcheck, Helgrind, DRD, Linux `perf`, and
flamegraphs. It only runs on Linux and needs `gungraun-runner` on `PATH`.

## Correctness checks

```bash
cargo test                      # arena invariants + cross-thread smoke test
cargo test --release
cargo +nightly miri test        # nightly; the anonymous backend only
./scripts/memcheck.sh           # miri + ASan/TSan (nightly)
```

Keep in mind:

- `Arena::split` is single-use; it panics on a second call (two pairs would mean
  two producers and two consumers).
- `Allocator::recycle_cache` is for teardown/single-threaded use; do not call it
  while a `Freer` is active (it would create a second producer).
- Dropping an `Allocator` with a non-empty local cache discards those indices.
- `slot()` / `slot_mut()` are `unsafe`: no aliasing, and only while you own the id.

## Why these crates

| Crate | Role |
| --- | --- |
| `libc` | raw `mmap` / `madvise` / `mbind` / syscalls |
| `core_affinity` | cross-platform thread pinning |
| `criterion` | throughput and churn micro-benchmarks |
| `hdrhistogram` | tail latency percentiles |
| `dhat` | prove zero hot-path heap allocations |
| `gungraun` | deterministic instruction/cache profiling (replaces iai-callgrind) |

`cargo-flamegraph` and `hyperfine` are external tools, invoked by `scripts/perf.sh`.
