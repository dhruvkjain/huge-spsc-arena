# Benchmark results

Generated on 2026-12-05 from the current tree. Criterion 0.5 (plotters
backend), gungraun 0.20.1 + valgrind 3.18.1.

## Where the plots are

| Artifact | Path |
| --- | --- |
| WSL2 summary (all groups, violin plot) | [`wsl2-hugepages/criterion/report/index.html`](wsl2-hugepages/criterion/report/index.html) |
| WSL2 churn group (violin + lines) | [`wsl2-hugepages/criterion/churn/report/index.html`](wsl2-hugepages/criterion/churn/report/index.html) |
| WSL2 throughput group (violin + lines) | [`wsl2-hugepages/criterion/throughput/report/index.html`](wsl2-hugepages/criterion/throughput/report/index.html) |
| Windows summary | [`windows-anonymous/criterion/report/index.html`](windows-anonymous/criterion/report/index.html) |
| Per-case PDF / mean / median / slope / regression SVGs | `<group>/<case>/report/*.svg` |
| Raw criterion samples | `<group>/<case>/new/sample.json` |
| Gungraun Callgrind profiles | [`wsl2-hugepages/gungraun/`](wsl2-hugepages/gungraun/) |

`handoff_latency` is intentionally a plain hdrhistogram loop, so it emits text,
not Criterion plots. Numbers are below.

## Environment

- **WSL2**: Ubuntu, kernel `6.18.58.1-microsoft-standard-WSL2`, 12 logical CPUs,
  7.6 GiB RAM, rustc 1.91.1. Benchmarks pinned with `taskset -c 2`.
  Mapping: **explicit 2 MiB huge pages** (`vm.nr_hugepages=16`).
- **Windows**: same machine, MSVC rustc 1.91.1, mapping: **2 MiB-aligned
  anonymous fallback** (no huge pages). Not pinned.

Criterion settings: 3 s warm-up, 5 s measurement, 100 samples.

## Criterion results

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

WSL2 is roughly 13-20% faster per slot than the Windows anonymous mapping.
Batching pays off up to 32-128 slots: per-slot cost drops from ~18-29 ns to
~8-9 ns. All slots come from the thread-local LIFO cache; the ring itself is
only touched once per 32 (WSL cache size) or 128 (benchmark batch) slots.

### Tail latency (`handoff_latency`, batch 32)

| environment | p50 | p99 | p99.9 | max |
| --- | ---: | ---: | ---: | ---: |
| WSL2 huge pages | 236 ns | 307 ns | 417 ns | 106 us |
| Windows anonymous | 300 ns | 1100 ns | 1200 ns | 355 us |

The single 106 us / 355 us max is a scheduler preemption, not arena work.
Note this benchmark does `alloc_batch(32)` + `free_batch(32)` on one thread, so
it measures the local churn path, not a cross-core producer/consumer hand-off.

### Deterministic instruction counts (gungraun + Callgrind)

| benchmark | instructions | L1 hits | LL hits | RAM hits | total r+w | est. cycles |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `bench_alloc_free_one` | 1113 | 1541 | 3 | 42 | 1586 | 3026 |
| `bench_alloc_free_batch32` | 1921 | 2702 | 3 | 43 | 2748 | 4222 |

Each measured call starts from a fresh arena, so both include one 32-index
drain. The marginal cost of the other 31 freed indices is ~808 instructions
(~26 instructions per slot), and only 3 last-level accesses per call: the hot
path stays on the ring cell and the cached cursors, never touching payloads.

## Mapping backend sweep (WSL2)

| pool / flags | reported kind | result |
| --- | --- | --- |
| `nr_hugepages=16` | `HugePages` | explicit `MAP_HUGETLB` |
| `nr_hugepages=0`, `--features thp-fallback` | `Transparent` | `MADV_HUGEPAGE`/`MADV_COLLAPSE` |
| `nr_hugepages=0`, no feature | `Anonymous` | 2 MiB-aligned fallback |

## Reproduce

```bash
# WSL2
sudo ./scripts/hugepages.sh 16          # 32 MiB pool
export CARGO_TARGET_DIR=~/target-huge-spsc
taskset -c 2 cargo bench
python3 scripts/summarize_criterion.py ~/target-huge-spsc/criterion

# deterministic instruction counts (needs valgrind + gungraun-runner)
cargo bench --bench instructions

# Windows
cargo bench
```

Per-case plots are regenerated under `target/criterion/` and can be copied here
with the same layout. Gungraun writes Callgrind files; inspect them with
`callgrind_annotate <file>.out` or KCachegrind — gungraun's default Callgrind
tool does not emit graphs itself.
