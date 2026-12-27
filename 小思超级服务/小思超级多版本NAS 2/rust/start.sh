#!/bin/bash
# SPDX-License-Identifier: MIT
# Copyright (c) 2026 小思分布式人工智能平台
echo "Starting NAS Service..."
cd "$(dirname "$0")"
cargo run --release