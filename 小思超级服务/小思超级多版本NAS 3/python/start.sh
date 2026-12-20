#!/bin/bash

echo "=========================================="
echo "  小思超级多版本NAS 3 启动脚本"
echo "  第三代NAS · NAS 3 · Python实现"
echo "=========================================="
echo ""

# 检查Python是否可用
if ! command -v python3 &> /dev/null; then
    if ! command -v python &> /dev/null; then
        echo "[错误] 未检测到Python，请先安装Python 3.8+"
        exit 1
    fi
    PYTHON_CMD="python"
else
    PYTHON_CMD="python3"
fi

# 显示Python版本
PYTHON_VER=$($PYTHON_CMD --version 2>&1 | cut -d' ' -f2)
echo "[信息] Python版本: $PYTHON_VER"
echo ""

# 切换到脚本所在目录
cd "$(dirname "$0")"

echo "[信息] 启动 NAS 3 服务..."
echo "[信息] 默认访问地址: http://localhost:8080"
echo "[信息] 默认账号密码: admin / admin"
echo ""
echo "=========================================="
echo "  按 Ctrl+C 可停止服务"
echo "=========================================="
echo ""

# 启动服务器，多余参数原样传给 nas_server.py
$PYTHON_CMD nas_server.py "$@"
