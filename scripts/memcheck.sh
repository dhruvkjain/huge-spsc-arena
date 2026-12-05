#!/usr/bin/env bash
# Memory-safety checks.
#
# Miri cannot execute mmap/syscalls, so force the aligned anonymous backend and
# keep the surface to the ring + arena invariant tests.
set -euo pipefail

export HUGE_SPSC_FORCE_ANON=1

cargo +nightly miri test --test ring --test arena_invariants

# AddressSanitizer is also useful; it needs nightly and a rebuild:
#   RUSTFLAGS="-Zsanitizer=address" \
#     cargo +nightly test -Zbuild-std --target x86_64-unknown-linux-gnu \
#     --test ring --test arena_invariants
#
# ThreadSanitizer (Linux, nightly):
#   RUSTFLAGS="-Zsanitizer=thread" \
#     cargo +nightly test -Zbuild-std --target x86_64-unknown-linux-gnu \
#     --test arena_invariants
