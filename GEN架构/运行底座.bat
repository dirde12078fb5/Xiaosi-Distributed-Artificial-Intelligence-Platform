REM SPDX-License-Identifier: MIT
REM Copyright (c) 2026 小思分布式人工智能平台
@echo off
chcp 65001 >nul
cd /d "%~dp0"
python -m gen_base.demo
if errorlevel 1 pause
