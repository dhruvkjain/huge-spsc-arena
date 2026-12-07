# Benchmark results

**Live site:** <https://dhruvkjain.github.io/huge-spsc-arena/> — `index.html` is
the landing page and every Criterion report below is browsable from there. The
site is published from this directory by
[`.github/workflows/pages.yml`](../.github/workflows/pages.yml) on every push to
`main` that touches `benchmark-results/` (or manually via **Actions → Run
workflow**).

Generated on 2026-12-05 (WSL2/Windows), 2026-12-06 (native Linux THP) and
2026-12-07 (native Linux, explicit 2 MiB huge pages) from the current tree.
Criterion 0.5 (plotters backend), gungraun 0.20.1 + valgrind 3.18.1 (WSL2) /
3.25.1 (Linux), hyperfine 2.0.0, cargo-flamegraph 0.6.15 + perf 7.3.7 (Linux).

## Where the plots are

| Artifact | Path |
| --- | --- |
| Linux (2 MiB huge pages) summary | [`linux-hugepages/criterion/report/index.html`](linux-hugepages/criterion/report/index.html) |
| Linux (2 MiB huge pages) churn group | [`linux-hugepages/criterion/churn/report/index.html`](linux-hugepages/criterion/churn/report/index.html) |
| Linux (2 MiB huge pages) throughput group | [`linux-hugepages/criterion/throughput/report/index.html`](linux-hugepages/criterion/throughput/report/index.html) |
| Linux (2 MiB huge pages) text summary | [`linux-hugepages/summary.md`](linux-hugepages/summary.md) |
| Linux (THP) summary (all groups) | [`linux-thp/criterion/report/index.html`](linux-thp/criterion/report/index.html) |
| Linux (THP) churn group (lines) | [`linux-thp/criterion/churn/report/index.html`](linux-thp/criterion/churn/report/index.html) |
| Linux (THP) throughput group (lines) | [`linux-thp/criterion/throughput/report/index.html`](linux-thp/criterion/throughput/report/index.html) |
| WSL2 summary (all groups) | [`wsl2-hugepages/criterion/report/index.html`](wsl2-hugepages/criterion/report/index.html) |
| WSL2 churn group (lines) | [`wsl2-hugepages/criterion/churn/report/index.html`](wsl2-hugepages/criterion/churn/report/index.html) |
| WSL2 throughput group (lines) | [`wsl2-hugepages/criterion/throughput/report/index.html`](wsl2-hugepages/criterion/throughput/report/index.html) |
| Windows summary | [`windows-anonymous/criterion/report/index.html`](windows-anonymous/criterion/report/index.html) |
| Linux hyperfine (end-to-end wall clock) | [`linux-thp/hyperfine-basic.md`](linux-thp/hyperfine-basic.md) |
| Linux flamegraph (throughput bench) | [`linux-thp/flamegraph-throughput.svg`](linux-thp/flamegraph-throughput.svg) |
| Linux flamegraph (handoff_latency hot path) | [`linux-thp/flamegraph-handoff-latency.svg`](linux-thp/flamegraph-handoff-latency.svg) |
| Linux Gungraun Callgrind profiles | [`linux-thp/gungraun/`](linux-thp/gungraun/) |
| Per-case PDF / mean / median / slope / regression SVGs | `<group>/<case>/report/*.svg` |
| Gungraun Callgrind profiles (WSL2) | [`wsl2-hugepages/gungraun/`](wsl2-hugepages/gungraun/) |

`handoff_latency` is intentionally a plain hdrhistogram loop, so it emits text,
not Criterion plots. Numbers are below.

## Environment

- **Linux (native Arch, explicit huge pages)**: same box as below, rustc
  1.100.1. Benchmarks pinned with `taskset -c 2`. Mapping: **explicit 2 MiB
  huge pages** (`nr_hugepages=16`, `MAP_HUGETLB`), no feature flags.
- **Linux (native Arch, THP fallback)**: Arch Linux, kernel `7.0.3-arch1-2`,
  Intel Core i7-1255U (12 logical CPUs), 15 GiB RAM, rustc 1.100.1. Benchmarks
  pinned with `taskset -c 2`. Mapping: **Transparent Huge Pages**
  (`--features thp-fallback`, `MADV_HUGEPAGE` + `MADV_COLLAPSE`). Explicit huge
  pages were unavailable (`nr_hugepages=0` and no root at the time).
- **WSL2**: Ubuntu, kernel `6.18.58.1-microsoft-standard-WSL2`, 12 logical CPUs,
  7.6 GiB RAM, rustc 1.91.1. Benchmarks pinned with `taskset -c 2`.
  Mapping: **explicit 2 MiB huge pages** (`vm.nr_hugepages=16`).
- **Windows**: same machine, MSVC rustc 1.91.1, mapping: **2 MiB-aligned
  anonymous fallback** (no huge pages). Not pinned.

Criterion settings: 3 s warm-up, 5 s measurement, 100 samples.

## Criterion results

### Linux (native Arch) + explicit 2 MiB huge pages (`nr_hugepages=16`)

| benchmark | batch | median | mean (95% CI) | per element | throughput |
| --- | ---: | ---: | ---: | ---: | ---: |
| `churn/alloc_free_one` | 1 | 14.59 ns | 15.64 ns (14.77-17.03) | 14.59 ns | 68.5 Melem/s |
| `churn/alloc_free_batch32` | 32 | 221.08 ns | 259.25 ns (238.08-284.90) | 6.91 ns | 144.7 Melem/s |
| `throughput/batch_1` | 1 | 17.57 ns | 21.57 ns (19.33-24.83) | 17.57 ns | 56.9 Melem/s |
| `throughput/batch_8` | 8 | 64.45 ns | 73.86 ns (69.06-79.69) | 8.06 ns | 124.1 Melem/s |
| `throughput/batch_32` | 32 | 225.14 ns | 227.10 ns (226.29-228.02) | 7.04 ns | 142.1 Melem/s |
| `throughput/batch_128` | 128 | 862.81 ns | 868.99 ns (866.11-872.28) | 6.74 ns | 148.4 Melem/s |

### Linux (native Arch) + transparent huge pages (`thp-fallback`)

| benchmark | batch | median | mean (95% CI) | per element | throughput |
| --- | ---: | ---: | ---: | ---: | ---: |
| `churn/alloc_free_one` | 1 | 14.70 ns | 14.83 ns (14.75-14.95) | 14.70 ns | 68.0 Melem/s |
| `churn/alloc_free_batch32` | 32 | 237.03 ns | 238.68 ns (237.49-239.98) | 7.41 ns | 135.0 Melem/s |
| `throughput/batch_1` | 1 | 18.72 ns | 18.80 ns (18.75-18.86) | 18.72 ns | 53.4 Melem/s |
| `throughput/batch_8` | 8 | 67.71 ns | 67.75 ns (67.53-68.00) | 8.46 ns | 118.1 Melem/s |
| `throughput/batch_32` | 32 | 235.83 ns | 236.02 ns (234.92-237.58) | 7.37 ns | 135.7 Melem/s |
| `throughput/batch_128` | 128 | 908.48 ns | 919.25 ns (914.24-924.86) | 7.10 ns | 140.9 Melem/s |

### WSL2 + explicit 2 MiB huge pages

| benchmark | batch | median | mean (95% CI) | per element | throughput |
| --- | ---: | ---: | ---: | ---: | ---: |
| `churn/alloc_free_one` | 1 | 18.05 ns | 19.37 ns (18.78-20.04) | 18.05 ns | 55.4 Melem/s |
| `churn/alloc_free_batch32` | 32 | 281.42 ns | 319.40 ns (300.74-338.82) | 8.79 ns | 113.7 Melem/s |
| `throughput/batch_1` | 1 | 21.67 ns | 22.91 ns (22.33-23.62) | 21.67 ns | 46.1 Melem/s |
| `throughput/batch_8` | 8 | 74.15 ns | 80.90 ns (77.86-84.24) | 9.27 ns | 107.9 Melem/s |
| `throughput/batch_32` | 32 | 261.45 ns | 300.01 ns (284.26-316.64) | 8.17 ns | 122.4 Melem/s |
| `throughput/batch_128` | 128 | 1.01 us | 1.11 us (1.06-1.16) | 7.93 ns | 126.1 Melem/s |

### Windows + aligned anonymous fallback

| benchmark | batch | median | mean (95% CI) | per element | throughput |
| --- | ---: | ---: | ---: | ---: | ---: |
| `churn/alloc_free_one` | 1 | 22.56 ns | 22.69 ns (22.59-22.81) | 22.56 ns | 44.3 Melem/s |
| `churn/alloc_free_batch32` | 32 | 301.87 ns | 312.92 ns (306.12-321.81) | 9.43 ns | 106.0 Melem/s |
| `throughput/batch_1` | 1 | 28.67 ns | 30.90 ns (29.92-32.02) | 28.67 ns | 34.9 Melem/s |
| `throughput/batch_8` | 8 | 90.71 ns | 90.77 ns (90.72-90.82) | 11.34 ns | 88.2 Melem/s |
| `throughput/batch_32` | 32 | 302.27 ns | 310.41 ns (305.11-317.06) | 9.45 ns | 105.9 Melem/s |
| `throughput/batch_128` | 128 | 1.17 us | 1.18 us (1.18-1.19) | 9.17 ns | 109.0 Melem/s |

Native Linux explicit huge pages are slightly faster than the THP fallback on
the same box (`batch_128` 6.74 vs 7.10 ns/slot, `batch_32` 7.04 vs 7.37 ns) and
~15-25% faster per slot than WSL2 huge pages and ~20-35% faster than the
Windows anonymous mapping. Batching pays off up to 32-128 slots: per-slot cost
drops from ~15-29 ns to ~7-8 ns. All slots come from the thread-local LIFO
cache; the ring itself is only touched once per 32 (cache size) or 128
(benchmark batch) slots.

### Tail latency (`handoff_latency`, batch 32)

| environment | p50 | p99 | p99.9 | max |
| --- | ---: | ---: | ---: | ---: |
| Linux explicit huge pages | 231 ns | 278 ns | 340 ns | 120.8 us |
| Linux (native Arch) THP | 231 ns | 274 ns | 380 ns | 22.8 us |
| WSL2 huge pages | 236 ns | 307 ns | 417 ns | 106 us |
| Windows anonymous | 300 ns | 1100 ns | 1200 ns | 355 us |

The Linux `max` varies a lot between runs (22.8 us for THP, 120.8 us for huge
pages; up to 3 ms in an earlier run); the large maxima are scheduler
preemptions, not arena work. Note this benchmark does `alloc_batch(32)` +
`free_batch(32)` on one thread, so it measures the local churn path, not a
cross-core producer/consumer hand-off.

### End-to-end wall clock (`hyperfine`, native Linux)

`hyperfine --warmup 3` on `examples/basic` (1-page arena, one alloc/free,
process startup + `mmap` + teardown included):

| command | mean | σ | min | max | peak RSS |
| --- | ---: | ---: | ---: | ---: | ---: |
| `target/release/examples/basic` | 613.8 us | 192.0 us | 357.6 us | 2456.6 us | 4.2 MiB |

4381 runs. This is dominated by process startup and arena initialization, not
the per-slot hot path; use Criterion or `handoff_latency` for that.

### Flamegraphs (`cargo-flamegraph` + perf, native Linux)

Generated with `CARGO_PROFILE_BENCH_DEBUG=true cargo flamegraph` (perf 7.3.7,
`--call-graph dwarf`, `taskset -c 2`):

| profile | samples | path |
| --- | ---: | --- |
| `throughput` bench (all four batches) | 56,580 | [`linux-thp/flamegraph-throughput.svg`](linux-thp/flamegraph-throughput.svg) |
| `handoff_latency` (1M × batch-32 round trips) | 1,136 | [`linux-thp/flamegraph-handoff-latency.svg`](linux-thp/flamegraph-handoff-latency.svg) |

Both SVGs contain `huge_spsc_arena::{arena::allocator, arena::freer,
ring::vyukov}` frames; the sampled stacks are dominated by the batch loops in
the benchmark, with the ring and payload paths too thin to appear as hot
frames (consistent with the near-zero LL misses below).

### Deterministic instruction counts (gungraun + Callgrind)

Native Linux (valgrind 3.25.1):

| benchmark | instructions | L1 hits | LL hits | RAM hits | total r+w | est. cycles |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `bench_alloc_free_one` | 1134 | 1574 | 4 | 38 | 1616 | 2924 |
| `bench_alloc_free_batch32` | 1948 | 2741 | 4 | 39 | 2784 | 4126 |

WSL2 (valgrind 3.18.1):

| benchmark | instructions | L1 hits | LL hits | RAM hits | total r+w | est. cycles |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `bench_alloc_free_one` | 1113 | 1541 | 3 | 42 | 1586 | 3026 |
| `bench_alloc_free_batch32` | 1921 | 2702 | 3 | 43 | 2748 | 4222 |

Each measured call starts from a fresh arena, so both include one 32-index
drain. The marginal cost of the other 31 freed indices is ~814 instructions on
Linux (~26 instructions per slot), and only 4 last-level accesses per call: the
hot path stays on the ring cell and the cached cursors, never touching payloads.

## Mapping backend sweep

| pool / flags | reported kind | result |
| --- | --- | --- |
| `nr_hugepages=16` | `HugePages` | explicit `MAP_HUGETLB` (WSL2 and native Linux) |
| `nr_hugepages=0`, `--features thp-fallback` | `Transparent` | `MADV_HUGEPAGE`/`MADV_COLLAPSE` |
| `nr_hugepages=0`, no feature | `Anonymous` | 2 MiB-aligned fallback |

Both boxes were checked through all available paths: with a reserved pool the
arena reports `HugePages`; with the pool empty and `--features thp-fallback` it
reports `Transparent`; with the pool empty and no feature it reports
`Anonymous`. The huge-page pool is not persistent across reboots.

## Reproduce

```bash
# Native Linux, explicit 2 MiB huge pages (recommended)
sudo ./scripts/hugepages.sh 16          # 32 MiB pool
cat /sys/kernel/mm/hugepages/hugepages-2048kB/nr_hugepages
cargo run --release --example basic     # expect mapping=HugePages
taskset -c 2 cargo bench
python3 scripts/summarize_criterion.py target/criterion
sudo ./scripts/hugepages.sh 0          # release the pool when done

# Native Linux (no hugetlb pool): use THP
taskset -c 2 cargo bench --features thp-fallback
python3 scripts/summarize_criterion.py target/criterion

# tail latency (text output, no criterion)
taskset -c 2 cargo bench --features thp-fallback --bench handoff_latency

# deterministic instruction counts (needs valgrind + gungraun-runner)
taskset -c 2 cargo bench --features thp-fallback --bench instructions

# end-to-end wall clock + flamegraph (needs hyperfine, cargo-flamegraph, perf)
cargo build --release --features thp-fallback --example basic
taskset -c 2 hyperfine --warmup 3 'target/release/examples/basic'
CARGO_PROFILE_BENCH_DEBUG=true \
  taskset -c 2 cargo flamegraph --features thp-fallback --bench throughput

# WSL2
sudo ./scripts/hugepages.sh 16          # 32 MiB pool
export CARGO_TARGET_DIR=~/target-huge-spsc
taskset -c 2 cargo bench
python3 scripts/summarize_criterion.py ~/target-huge-spsc/criterion

# Windows
cargo bench
```

Per-case plots are regenerated under `target/criterion/` and can be copied here
with the same layout. Gungraun writes Callgrind files; inspect them with
`callgrind_annotate <file>.out` or KCachegrind — gungraun's default Callgrind
tool does not emit graphs itself.

## Publishing the site

The site is plain static HTML — no build step. [`index.html`](index.html) is the
landing page, `.nojekyll` disables Jekyll processing, and the workflow uploads
this whole directory:

```bash
# preview locally
python3 -m http.server 8000 --directory benchmark-results
# then open http://localhost:8000/
```

GitHub setup (one time): **Settings → Pages → Build and deployment → Source =
GitHub Actions**. After that, `.github/workflows/pages.yml` deploys on pushes
that change `benchmark-results/`, or run it manually from the Actions tab.

Benchmarks are deliberately **not** run on GitHub-hosted runners: shared vCPUs,
no control over the huge-page pool, and noisy neighbours make the numbers
meaningless. Run them locally, copy `target/criterion/` into the matching
environment folder, and push — the deployment takes care of the rest. For
automatic refresh, point the same workflow at a self-hosted runner on the
measurement machine.
