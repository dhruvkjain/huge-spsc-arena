#!/usr/bin/env bash
# Run a command under a NUMA memory policy.
#
#   ./scripts/run_numa.sh 0 cargo run --release --features numa --example numa_pipeline
set -euo pipefail

node="${1:-0}"
shift || true

if ! command -v numactl >/dev/null 2>&1; then
  echo "error: numactl not found (install numactl / libnuma-tools)" >&2
  exit 1
fi

exec numactl --membind="$node" --cpunodebind="$node" "$@"
