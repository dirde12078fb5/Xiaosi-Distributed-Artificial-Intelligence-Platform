@echo off
chcp 65001 >nul
title 小思超级多版本NAS 3（第三代NAS） - Python版本
color 0A

echo ==========================================
echo   小思超级多版本NAS 3 启动脚本
echo   第三代NAS · NAS 3 · Python实现
echo ==========================================
echo.

REM 检查Python是否可用
python --version >nul 2>&1
if errorlevel 1 (
    echo [错误] 未检测到Python，请先安装Python 3.8+
    echo.
    pause
    exit /b 1
)

REM 显示Python版本
for /f "tokens=2" %%i in ('python --version 2^>^&1') do set PYTHON_VER=%%i
echo [信息] Python版本: %PYTHON_VER%
echo.

REM 切换到脚本所在目录
cd /d "%~dp0"

echo [信息] 启动 NAS 3 服务...
echo [信息] 默认访问地址: http://localhost:8080
echo [信息] 默认账号密码: admin / admin
echo.
echo ==========================================
echo   按 Ctrl+C 可停止服务
echo ==========================================
echo.

REM 启动服务器，多余参数原样传给 nas_server.py
python nas_server.py %*

pause
