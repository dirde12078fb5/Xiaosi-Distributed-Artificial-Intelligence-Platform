REM SPDX-License-Identifier: MIT
REM Copyright (c) 2026 小思分布式人工智能平台
@echo off
echo ========================================
echo    Xiaosi Super NAS Server
echo ========================================
echo.
python nas_server.py
if errorlevel 1 (
    echo.
    echo Failed to start. Please make sure Python is installed.
    pause
)
