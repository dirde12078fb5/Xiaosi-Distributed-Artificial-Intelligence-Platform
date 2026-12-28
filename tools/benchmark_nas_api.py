# SPDX-License-Identifier: MIT
# Copyright (c) 2026 小思分布式人工智能平台
"""Measure sequential response latency for read-only NAS API endpoints."""

import argparse
import json
import math
import statistics
import sys
import time
from datetime import datetime, timezone
from pathlib import Path
from urllib.request import Request, urlopen


DEFAULT_PATHS = (
    "/api/storage/volumes",
    "/api/users",
    "/api/smb/shares",
)


def percentile(values, fraction):
    ordered = sorted(values)
    index = max(0, math.ceil(fraction * len(ordered)) - 1)
    return ordered[index]


def measure_endpoint(base_url, path, warmup, requests, timeout):
    latencies_ms = []
    response_sizes = []
    url = f"{base_url.rstrip('/')}/{path.lstrip('/')}"

    for iteration in range(warmup + requests):
        request = Request(url, headers={"Accept": "application/json"})
        started = time.perf_counter()
        with urlopen(request, timeout=timeout) as response:
            body = response.read()
            if response.status != 200:
                raise RuntimeError(f"{url} returned HTTP {response.status}")
        elapsed_ms = (time.perf_counter() - started) * 1000

        if iteration >= warmup:
            latencies_ms.append(elapsed_ms)
            response_sizes.append(len(body))

    return {
        "path": path,
        "requests": requests,
        "mean_ms": round(statistics.mean(latencies_ms), 3),
        "p50_ms": round(percentile(latencies_ms, 0.50), 3),
        "p95_ms": round(percentile(latencies_ms, 0.95), 3),
        "p99_ms": round(percentile(latencies_ms, 0.99), 3),
        "min_ms": round(min(latencies_ms), 3),
        "max_ms": round(max(latencies_ms), 3),
        "mean_response_bytes": round(statistics.mean(response_sizes), 1),
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--url", required=True, help="NAS service base URL, e.g. http://127.0.0.1:8080")
    parser.add_argument("--requests", type=int, default=100, help="measured requests per endpoint (default: 100)")
    parser.add_argument("--warmup", type=int, default=10, help="discarded warm-up requests per endpoint (default: 10)")
    parser.add_argument("--timeout", type=float, default=5.0, help="request timeout in seconds (default: 5)")
    parser.add_argument("--path", action="append", help="endpoint to measure; repeat to add endpoints")
    parser.add_argument("--output", type=Path, help="optional JSON report path")
    args = parser.parse_args()

    if args.requests < 1 or args.warmup < 0 or args.timeout <= 0:
        parser.error("--requests must be positive; --warmup must be non-negative; --timeout must be positive")

    paths = args.path or DEFAULT_PATHS
    report = {
        "created_at": datetime.now(timezone.utc).isoformat().replace("+00:00", "Z"),
        "base_url": args.url.rstrip("/"),
        "python": sys.version.split()[0],
        "warmup_per_endpoint": args.warmup,
        "results": [
            measure_endpoint(args.url, path, args.warmup, args.requests, args.timeout)
            for path in paths
        ],
    }
    rendered = json.dumps(report, ensure_ascii=False, indent=2)
    print(rendered)

    if args.output:
        args.output.parent.mkdir(parents=True, exist_ok=True)
        args.output.write_text(rendered + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
