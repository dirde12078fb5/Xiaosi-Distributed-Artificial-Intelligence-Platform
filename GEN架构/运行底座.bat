@echo off
chcp 65001 >nul
cd /d "%~dp0"
python -m gen_base.demo
if errorlevel 1 pause
