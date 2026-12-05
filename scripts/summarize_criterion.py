#!/usr/bin/env python3
"""Summarize a Criterion 0.5 output directory as a Markdown table.

Usage:
    python3 scripts/summarize_criterion.py [target/criterion]
"""

from __future__ import annotations

import json
import os
import sys


def load(path: str) -> dict:
    with open(path, encoding="utf-8") as fh:
        return json.load(fh)


def fmt_ns(value: float) -> str:
    if value < 1:
        return f"{value:.3f} ns"
    if value < 1000:
        return f"{value:.2f} ns"
    return f"{value / 1000:.2f} us"


def main() -> int:
    root = sys.argv[1] if len(sys.argv) > 1 else os.path.join("target", "criterion")
    rows = []

    for dirpath, _dirnames, filenames in os.walk(root):
        # Criterion stores the latest run under `new/` and copies it to
        # `base/` afterwards; only summarize `new/`.
        if os.path.basename(dirpath) != "new":
            continue
        if "estimates.json" not in filenames or "benchmark.json" not in filenames:
            continue
        estimates = load(os.path.join(dirpath, "estimates.json"))
        bench = load(os.path.join(dirpath, "benchmark.json"))

        median = estimates["median"]["point_estimate"]
        mean = estimates["mean"]["point_estimate"]
        ci = estimates["mean"]["confidence_interval"]
        throughput = bench.get("throughput") or {}
        batch = int(throughput.get("Elements", 1) or 1)
        per_elem = median / batch
        m_elem_s = batch * 1e9 / median if median else 0.0

        rows.append((bench["group_id"], bench["function_id"], batch, median, mean, ci, per_elem, m_elem_s))

    if not rows:
        print(f"no Criterion results under {root!r}", file=sys.stderr)
        return 1

    rows.sort()
    print(f"Criterion results from `{root}`\n")
    print("| benchmark | batch | median | mean (95% CI) | per element | throughput |")
    print("| --- | ---: | ---: | ---: | ---: | ---: |")
    for group, func, batch, median, mean, ci, per_elem, m_elem_s in rows:
        print(
            f"| `{group}/{func}` | {batch} | {fmt_ns(median)} | "
            f"{fmt_ns(mean)} ({fmt_ns(ci['lower_bound'])}-{fmt_ns(ci['upper_bound'])}) | "
            f"{fmt_ns(per_elem)} | {m_elem_s:.1f} Melem/s |"
        )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
