REM SPDX-License-Identifier: MIT
REM Copyright (c) 2026 小思分布式人工智能平台
@echo off
echo Starting NAS Service...
cd /d "%~dp0"
cargo run --release
pause