#!/usr/bin/env bash
# Reserve (or release) 2 MiB huge pages for the arena.
#
#   sudo ./scripts/hugepages.sh 256   # reserve 512 MiB
#   sudo ./scripts/hugepages.sh 0     # release
set -euo pipefail

pages="${1:-256}"
path="/sys/kernel/mm/hugepages/hugepages-2048kB/nr_hugepages"

if [[ ! -e "$path" ]]; then
  echo "error: $path not found; this kernel does not expose the 2 MiB huge-page pool" >&2
  echo "hint: WSL2 often lacks hugetlb; try --features thp-fallback" >&2
  exit 1
fi

if [[ "$(id -u)" -ne 0 ]]; then
  echo "error: must run as root to change $path" >&2
  exit 1
fi

echo "$pages" > "$path"
echo "nr_hugepages=$(cat "$path")"
