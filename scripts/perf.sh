#!/usr/bin/env bash
# End-to-end profiling: wall clock with hyperfine, then a flamegraph.
set -euo pipefail

cargo build --release --example basic

if command -v hyperfine >/dev/null 2>&1; then
  hyperfine --warmup 3 'target/release/examples/basic'
else
  echo "hyperfine not found: cargo install hyperfine" >&2
fi

if cargo flamegraph --help >/dev/null 2>&1; then
  cargo flamegraph --bench throughput
else
  echo "cargo-flamegraph not found: cargo install flamegraph" >&2
fi

# Deterministic instruction/cache counts (Linux + valgrind).
if [[ "$(uname -s)" == "Linux" ]]; then
  if command -v gungraun-runner >/dev/null 2>&1; then
    cargo bench --bench instructions
  else
    echo "gungraun-runner not found: cargo install gungraun-runner --locked" >&2
  fi
fi
