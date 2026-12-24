"""外网通服 —— 公网网络服务套件（图形界面）。

功能概览：
    * 外网组网服务：监听 TCP 端口，探测客户端接入
    * HTTP 外网服务：一键发布静态站点
    * HTTPS 外网加密服务：基于 cert.pem / key.pem 的加密站点
    * FTP 外网文件服务：账号密码保护的文件共享

支持多网卡绑定、独立端口配置、服务状态指示与运行日志，
界面支持中文 / English 实时切换。核心实现与「内网通服」共用 通服公共.py。
"""

from __future__ import annotations

import argparse
import os

from 小思界面公共 import I18n, enable_dpi_awareness
from 通服公共 import (
    NetworkLayer,
    QuietHTTPHandler,
    ReusableTCPServer,
    VPNEngine,
    VPNGui,
    build_catalog,
)

APP_TITLE = "外网通服"
APP_SUBTITLE = "公网网络服务套件"


def build_i18n() -> I18n:
    return I18n(build_catalog("wan"))


def main(argv: list[str] | None = None) -> None:
    parser = argparse.ArgumentParser(description="外网通服 - 公网网络服务套件")
    parser.add_argument("--lang", choices=("zh", "en"), help="界面语言 / UI language")
    args = parser.parse_args(argv)
    if args.lang:
        os.environ["XIAOSI_LANG"] = args.lang

    enable_dpi_awareness()
    app = VPNGui(VPNEngine(), build_i18n())
    app.run()


if __name__ == "__main__":
    main()
