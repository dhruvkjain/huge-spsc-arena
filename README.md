# huge-spsc-arena

A huge-page backed **slot arena** for a single-producer / single-consumer pipeline.

- **256 x 2 MiB pages** = 512 MiB, preallocated with `mmap`.
- **512 slots per page**, each slot is **4096 bytes** -> **131,072 slots**.
- The SPSC ring carries **`u32` slot indices**, not payloads. Payloads never move.
- The consumer keeps a **local LIFO cache** refilled by **batch-draining 32 indices**
  from the FIFO ring, so the hottest recently-freed slots are reused first.
- `head` / `tail` cursors are on separate **128-byte padded** cache lines.
- Linux first: `MAP_HUGETLB | MAP_HUGE_2MB`, with `MADV_HUGEPAGE` / `MADV_COLLAPSE`
  and an aligned anonymous fallback for Windows/macOS/CI.

> This is the buffer-pool pattern (io_uring / DPDK style): one thread allocates
> slots, the other returns them. A bounded SPSC ring is FIFO; the "LIFO hot stack"
> is the consumer-side cache, not the shared ring.

<br/>
<br/>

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

<br/>
<br/>

## Layout

Arena geometry (default 256 pages = 512 MiB):

```text
arena
+-- page 0   (2 MiB): slots 0 .. 511        (4 KiB per slot)
+-- page 1   (2 MiB): slots 512 .. 1023
+-- ...
+-- page 255 (2 MiB): slots 130560 .. 131071
```

Index flow between the two threads (payloads never move):

```text
   allocator thread (producer)                     freer thread (consumer)
       alloc() / alloc_batch(n)                    free() / free_batch(..)
             |                                               |
             v                                               v
   +--------------------+                          +--------------------+
   |  local LIFO cache  |                          |       Freer        |
   |     (32 slots)     |                          |  push freed index  |
   +--------------------+                          +--------------------+
             ^                                               |
             |  drain <= 32 indices                          | push index
             |                                               v
   +--------------------------------------------------------------------+
   |          IndexRing: bounded SPSC FIFO of u32 slot indices          |
   +--------------------------------------------------------------------+
             |
             |  SlotId -> Arena::slot() / slot_mut()
             v
   +--------------------------------------------------------------------+
   |      Arena region: 256 x 2 MiB pages, split into 4 KiB slots       |
   |        payload bytes live here; only indices cross threads         |
   +--------------------------------------------------------------------+
```

Crate and module map (one library crate):

```text
huge-spsc-arena
|-- lib.rs                   re-exports: Arena, Allocator, Freer, SlotId, ...
|-- arena/
|   |-- mod.rs               Arena: region + ring + stats + split guard
|   |-- allocator.rs         alloc / alloc_batch, local LIFO cache
|   `-- freer.rs             free / free_batch / flush, pushes indices
|-- ring/
|   |-- mod.rs
|   `-- vyukov.rs            bounded SPSC FIFO of u32 indices
|-- mem/
|   |-- mod.rs               Region, MappingKind, map() backend order
|   |-- hugepage_linux.rs    MAP_HUGETLB | MAP_HUGE_2MB
|   |-- thp_linux.rs         MADV_HUGEPAGE / MADV_COLLAPSE
|   |-- anonymous_fallback.rs  2 MiB-aligned fallback (all OSes)
|   `-- numa.rs              mbind / set_mempolicy (feature = "numa")
|-- layout.rs                page/slot constants, Slot, SlotId
|-- pad.rs                   cache-line padding
|-- pin.rs                   core-affinity helpers
|-- stats.rs                 counters + StatsSnapshot
`-- error.rs                 ArenaError / Result

benches/   churn, throughput, handoff_latency, instructions
examples/  basic, zero_alloc, numa_pipeline
deps:      libc, core_affinity
dev-deps:  criterion, hdrhistogram, dhat, gungraun (Linux)
```

### Crate used

| Crate | Role |
| --- | --- |
| `libc` | raw `mmap` / `madvise` / `mbind` / syscalls |
| `core_affinity` | cross-platform thread pinning |
| `criterion` | throughput and churn micro-benchmarks |
| `hdrhistogram` | tail latency percentiles |
| `dhat` | prove zero hot-path heap allocations |
| `gungraun` | deterministic instruction/cache profiling (replaces iai-callgrind) |

`cargo-flamegraph` and `hyperfine` are external tools, invoked by `scripts/perf.sh`.


<br/>
<br/>


## Features

| Feature | Effect |
| --- | --- |
| `thp-fallback` | Try `MADV_HUGEPAGE` / `MADV_COLLAPSE` before the anonymous fallback. |
| `numa` | `mbind` / `set_mempolicy` helpers and the NUMA example. |
| `checked` | Hook for per-slot generation checks (planned). |
| `dhat-heap` | Installs dhat's global allocator in the zero-allocation example. |

Environment overrides:

- `HUGE_SPSC_FORCE_ANON=1` skips huge pages and uses the aligned anonymous backend.

### Huge pages

```bash
# reserve 512 MiB of 2 MiB huge pages (root)
sudo ./scripts/hugepages.sh 256
cat /sys/kernel/mm/hugepages/hugepages-2048kB/nr_hugepages
```

If the pool is unavailable the arena falls back automatically. Whether WSL2
exposes `/sys/kernel/mm/hugepages` depends on the kernel build: if the path is
missing (common), use `--features thp-fallback`; if it exists, the explicit
`MAP_HUGETLB` path works there too (validated on WSL2 kernel 6.18).

### NUMA

First-touch placement is controlled by CPU pinning **and** the task's memory
policy. Besides `core_affinity`, bind with `numactl` or the `numa` feature:

```bash
./scripts/run_numa.sh 0 cargo run --release --features numa --example numa_pipeline
```

Do not use `MAP_POPULATE` for a NUMA-sensitive arena: it faults every page on
the calling thread's node. Touch from the target thread, or `mbind` + `MADV_POPULATE_WRITE`.


<br/>
<br/>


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

### Correctness checks

```bash
cargo test                      # arena invariants + cross-thread smoke test
cargo test --release
cargo +nightly miri test        # nightly; the anonymous backend only
./scripts/memcheck.sh           # miri + ASan/TSan (nightly)
```

### Results

**Browsable report site:** <https://dhruvkjain.github.io/huge-spsc-arena/>
deployed automatically from `benchmark-results/` by GitHub Pages.

The native Linux runs (explicit 2 MiB huge pages and transparent huge
pages), WSL2 (explicit 2 MiB huge pages) and Windows (aligned anonymous) runs,
including generated Criterion PDF/mean/median/slope plots, hyperfine timings,
flamegraphs and Callgrind profiles, are checked in under
[`benchmark-results/`](benchmark-results/README.md).

Open `benchmark-results/index.html` locally, or the live site above, for the
full report. The raw Criterion summaries live at
`benchmark-results/linux-hugepages/criterion/report/index.html`,
`benchmark-results/linux-thp/criterion/report/index.html`,
`benchmark-results/windows-anonymous/criterion/report/index.html` and
`benchmark-results/wsl2-hugepages/criterion/report/index.html`.


<br/>

---
<sub>Built with 💻 & ☕️ | © 2025 [Dhruv Jain](https://github.com/dhruvkjain)</sub>