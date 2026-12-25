"""内网通服 / 外网通服 公共实现。

两个工具界面与逻辑完全同构，仅文案（网卡 / 外网接口、服务名称等）不同。
这里集中维护主题、服务引擎、HTTP / HTTPS / FTP / 组网逻辑与中英文界面，
各入口脚本只负责选择文案变体并启动窗口。
"""

from __future__ import annotations

import http.server
import os
import socket
import socketserver
import ssl
import subprocess
import sys
import threading
import time
import tkinter as tk
from functools import partial
from tkinter import filedialog, messagebox, scrolledtext, ttk

from 小思界面公共 import (
    THEME, I18n, configure_ttk_style, enable_dpi_awareness, ui_call,
)

FONT_UI = "Microsoft YaHei UI"
FONT_MONO = "Consolas"
FESTIVE_HEADER = "#eaf3fb"
FESTIVE_HEADER_DARK = "#dcecf9"
FESTIVE_GOLD = THEME["primary"]


# ==============================
# 文案：按变体生成中英文词条
# ==============================
def build_catalog(variant: str = "lan") -> dict[str, dict[str, str]]:
    """生成 lan（内网通服）/ wan（外网通服）的中英文文案表。"""
    is_wan = variant == "wan"
    zh: dict[str, str] = {
        "app_title": "外网通服" if is_wan else "内网通服",
        "app_subtitle": (
            "小思分布式人工智能平台 · 公网服务" if is_wan
            else "小思分布式人工智能平台 · 局域网服务"
        ),
        "holiday_greeting": "节日快乐",
        "section_nic": " 选择外网接口 " if is_wan else " 选择网卡 ",
        "label_local_ip": "外网 IP：" if is_wan else "本机 IP：",
        "btn_refresh": "刷新接口" if is_wan else "刷新网卡",
        "section_ip_list": " 外网 IP 地址 " if is_wan else " 本机 IP 地址 ",
        "section_p2p": " 外网组网服务 " if is_wan else " 异地组网服务 ",
        "p2p_name": "外网组网" if is_wan else "组网",
        "label_target_ip": "目标 IP：",
        "label_port": "端口：",
        "status_running": "● 运行中",
        "status_stopped": "● 已停止",
        "btn_start_p2p": "启动组网",
        "btn_stop_p2p": "停止组网",
        "btn_connect_p2p": "连接组网",
        "section_http": " HTTP 外网服务 " if is_wan else " HTTP 网站服务 ",
        "label_http_port": "端口：",
        "label_dir": "目录：{dir}",
        "btn_choose_http_dir": "选择网站文件夹",
        "btn_start_http": "启动 HTTP",
        "btn_stop_http": "停止 HTTP",
        "section_https": " HTTPS 外网加密服务 " if is_wan else " HTTPS 加密服务 ",
        "label_https_port": "HTTPS 端口：",
        "label_https_cert": "证书：站点目录下的 cert.pem / key.pem",
        "btn_start_https": "启动 HTTPS",
        "btn_stop_https": "停止 HTTPS",
        "section_ftp": " FTP 外网文件服务 " if is_wan else " FTP 文件服务 ",
        "name_http": "HTTP",
        "name_https": "HTTPS",
        "name_ftp": "FTP",
        "label_ftp_user": "用户：",
        "label_ftp_pwd": "密码：",
        "label_ftp_dir": "FTP 目录：{dir}",
        "btn_choose_ftp_dir": "选择 FTP 文件夹",
        "btn_start_ftp": "启动 FTP",
        "btn_stop_ftp": "停止 FTP",
        "section_log": " 外网服务日志 " if is_wan else " 运行日志 ",
        "confirm_exit_title": "确认退出",
        "confirm_exit_msg": "确定要关闭{app}吗？\n所有服务将停止运行。",
        "msg_info_title": "提示",
        "msg_already_running": "{name}服务已在运行",
        "msg_not_running": "{name}服务未在运行",
        "port_invalid_title": "端口无效",
        "port_invalid_number": "请输入 {name} 的数字端口号",
        "port_invalid_range": "{name} 端口需在 1-65535 之间",
        "target_missing_title": "目标缺失",
        "target_missing_msg": "请填写要连接的目标 IP",
        "credential_missing_title": "账号缺失",
        "credential_missing_msg": "请填写 FTP 用户名和密码",
        "log_nic_loaded": ("已加载外网接口: {count} 个" if is_wan else "已加载网卡: {count} 个"),
        "log_nic_none": "未检测到可用外网接口" if is_wan else "未检测到可用网卡",
        "log_p2p_started": ("外网组网服务已启动 {ip}:{port}" if is_wan else "组网服务已启动 {ip}:{port}"),
        "log_client_connected": "客户端接入 {addr}",
        "log_p2p_interrupted": "外网组网服务意外中断" if is_wan else "组网服务意外中断",
        "log_p2p_error": "组网异常: {err}",
        "log_p2p_stopped": "外网组网服务已停止" if is_wan else "组网服务已停止",
        "log_connected": "已连接 {ip}:{port}",
        "log_connect_failed": "连接失败: {err}",
        "log_http_dir": "HTTP 目录: {dir}",
        "log_http_started": ("HTTP 外网服务启动 {ip}:{port}" if is_wan else "HTTP 服务启动 {ip}:{port}"),
        "log_http_error": "HTTP 异常: {err}",
        "log_http_stopped": "HTTP 外网服务已停止" if is_wan else "HTTP 服务已停止",
        "log_https_missing_cert": "HTTPS 启动失败：缺少证书文件 cert.pem / key.pem",
        "log_https_cert_hint": "请将证书放入站点目录：{dir}",
        "log_https_started": ("HTTPS 外网服务启动 {ip}:{port}" if is_wan else "HTTPS 服务启动 {ip}:{port}"),
        "log_https_error": "HTTPS 异常: {err}",
        "log_https_stopped": "HTTPS 外网服务已停止" if is_wan else "HTTPS 服务已停止",
        "log_ftp_dir": "FTP 目录: {dir}",
        "log_ftp_installing": "缺少 FTP 依赖，正在自动安装 pyftpdlib ...",
        "log_ftp_install_failed": "FTP 依赖安装失败: {err}",
        "log_ftp_started": ("FTP 外网服务启动 {ip}:{port}" if is_wan else "FTP 服务启动 {ip}:{port}"),
        "log_ftp_error": "FTP 异常: {err}",
        "log_ftp_stopped": "FTP 外网服务已停止" if is_wan else "FTP 服务已停止",
    }
    en: dict[str, str] = {
        "app_title": "WAN Service Suite" if is_wan else "LAN Service Suite",
        "app_subtitle": (
            "Xiao Si Distributed AI Platform · Public services" if is_wan
            else "Xiao Si Distributed AI Platform · LAN services"
        ),
        "holiday_greeting": "Season's Greetings",
        "section_nic": " Select external interface " if is_wan else " Select NIC ",
        "label_local_ip": "External IP:" if is_wan else "Local IP:",
        "btn_refresh": "Refresh interfaces" if is_wan else "Refresh NIC",
        "section_ip_list": " External IP addresses " if is_wan else " Local IP addresses ",
        "section_p2p": " External mesh service " if is_wan else " Mesh networking service ",
        "p2p_name": "External mesh" if is_wan else "Mesh",
        "label_target_ip": "Target IP:",
        "label_port": "Port:",
        "status_running": "● Running",
        "status_stopped": "● Stopped",
        "btn_start_p2p": "Start mesh",
        "btn_stop_p2p": "Stop mesh",
        "btn_connect_p2p": "Connect",
        "section_http": " HTTP external service " if is_wan else " HTTP web service ",
        "label_http_port": "Port:",
        "label_dir": "Directory: {dir}",
        "btn_choose_http_dir": "Choose web folder",
        "btn_start_http": "Start HTTP",
        "btn_stop_http": "Stop HTTP",
        "section_https": (" HTTPS external encrypted service " if is_wan else " HTTPS encrypted service "),
        "label_https_port": "HTTPS port:",
        "label_https_cert": "Certificate: cert.pem / key.pem in the site directory",
        "btn_start_https": "Start HTTPS",
        "btn_stop_https": "Stop HTTPS",
        "section_ftp": " FTP external file service " if is_wan else " FTP file service ",
        "name_http": "HTTP",
        "name_https": "HTTPS",
        "name_ftp": "FTP",
        "label_ftp_user": "User:",
        "label_ftp_pwd": "Password:",
        "label_ftp_dir": "FTP directory: {dir}",
        "btn_choose_ftp_dir": "Choose FTP folder",
        "btn_start_ftp": "Start FTP",
        "btn_stop_ftp": "Stop FTP",
        "section_log": " External service log " if is_wan else " Runtime log ",
        "confirm_exit_title": "Confirm exit",
        "confirm_exit_msg": "Close {app}?\nAll services will be stopped.",
        "msg_info_title": "Info",
        "msg_already_running": "{name} service is already running",
        "msg_not_running": "{name} service is not running",
        "port_invalid_title": "Invalid port",
        "port_invalid_number": "Please enter a numeric port for {name}",
        "port_invalid_range": "The {name} port must be between 1 and 65535",
        "target_missing_title": "Missing target",
        "target_missing_msg": "Please enter the target IP to connect",
        "credential_missing_title": "Missing credentials",
        "credential_missing_msg": "Please enter the FTP username and password",
        "log_nic_loaded": ("Loaded {count} external interface(s)" if is_wan else "Loaded {count} NIC(s)"),
        "log_nic_none": "No available external interface detected" if is_wan else "No available NIC detected",
        "log_p2p_started": (
            "External mesh service started on {ip}:{port}" if is_wan
            else "Mesh service started on {ip}:{port}"
        ),
        "log_client_connected": "Client connected: {addr}",
        "log_p2p_interrupted": (
            "External mesh service interrupted unexpectedly" if is_wan
            else "Mesh service interrupted unexpectedly"
        ),
        "log_p2p_error": "Mesh error: {err}",
        "log_p2p_stopped": "External mesh service stopped" if is_wan else "Mesh service stopped",
        "log_connected": "Connected to {ip}:{port}",
        "log_connect_failed": "Connection failed: {err}",
        "log_http_dir": "HTTP directory: {dir}",
        "log_http_started": (
            "HTTP external service started at {ip}:{port}" if is_wan
            else "HTTP service started at {ip}:{port}"
        ),
        "log_http_error": "HTTP error: {err}",
        "log_http_stopped": "HTTP external service stopped" if is_wan else "HTTP service stopped",
        "log_https_missing_cert": "HTTPS failed to start: missing cert.pem / key.pem",
        "log_https_cert_hint": "Put the certificate files in the site directory: {dir}",
        "log_https_started": (
            "HTTPS external service started at {ip}:{port}" if is_wan
            else "HTTPS service started at {ip}:{port}"
        ),
        "log_https_error": "HTTPS error: {err}",
        "log_https_stopped": "HTTPS external service stopped" if is_wan else "HTTPS service stopped",
        "log_ftp_dir": "FTP directory: {dir}",
        "log_ftp_installing": "Missing FTP dependency, installing pyftpdlib ...",
        "log_ftp_install_failed": "Failed to install FTP dependency: {err}",
        "log_ftp_started": (
            "FTP external service started at {ip}:{port}" if is_wan
            else "FTP service started at {ip}:{port}"
        ),
        "log_ftp_error": "FTP error: {err}",
        "log_ftp_stopped": "FTP external service stopped" if is_wan else "FTP service stopped",
    }
    return {"zh": zh, "en": en}


# ==============================
# N - Network 网络层
# ==============================
class NetworkLayer:
    """网络层：探测本机可用的 IPv4 地址。"""

    @staticmethod
    def get_local_ips():
        """获取本机所有可用 IPv4 地址（排除回环地址）。"""
        ips = set()
        try:
            hostname = socket.gethostname()
            for ip in socket.gethostbyname_ex(hostname)[2]:
                if not ip.startswith("127."):
                    ips.add(ip)
        except Exception:
            pass
        try:
            s = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
            try:
                s.connect(("8.8.8.8", 80))
                ips.add(s.getsockname()[0])
            finally:
                s.close()
        except Exception:
            pass
        return sorted(ips)


# ==============================
# E - Engine 引擎层
# ==============================
class VPNEngine:
    """服务引擎：保存服务句柄与运行日志。"""

    MAX_LOGS = 200

    def __init__(self):
        self._log_lock = threading.Lock()
        self.local_ips = NetworkLayer.get_local_ips()
        self.logs = []
        self.p2p_server = None
        self.web_dir = os.getcwd()
        self.http_server = None
        self.https_server = None
        self.ftp_dir = os.getcwd()
        self.ftp_server = None

    def refresh_ips(self):
        self.local_ips = NetworkLayer.get_local_ips()

    def log(self, msg):
        """写入日志并返回带时间戳的完整行，多线程调用安全。"""
        line = f"[{time.strftime('%H:%M:%S')}] {msg}"
        with self._log_lock:
            self.logs.append(line)
            if len(self.logs) > self.MAX_LOGS:
                del self.logs[: len(self.logs) - self.MAX_LOGS]
        return line


# ==============================
# 静音 HTTP 处理器
# ==============================
class QuietHTTPHandler(http.server.SimpleHTTPRequestHandler):
    """不打印访问日志、忽略 favicon 请求的静态文件处理器。"""

    def log_message(self, fmt, *args):
        pass

    def do_GET(self):
        if "favicon" in self.path:
            self.send_response(204)
            self.end_headers()
            return
        super().do_GET()


class ReusableTCPServer(socketserver.ThreadingMixIn, socketserver.TCPServer):
    """支持并发请求且允许端口快速复用，便于服务反复启停。"""

    allow_reuse_address = True
    daemon_threads = True

    def __init__(self, *args, **kwargs):
        self._serve_ready = threading.Event()
        super().__init__(*args, **kwargs)

    def service_actions(self):
        self._serve_ready.set()


# ==============================
# G - GUI 界面层
# ==============================
class VPNGui:
    def __init__(self, engine: VPNEngine, i18n: I18n):
        enable_dpi_awareness()
        self.i18n = i18n
        self.engine = engine
        self.root = tk.Tk()
        self.root.title(self.tr("app_title"))
        self.root.geometry("840x960")
        self.root.minsize(780, 860)
        self.root.configure(bg=THEME["bg"])

        icon_path = os.path.join(os.path.dirname(os.path.abspath(__file__)), "xiaosi.ico")
        if os.path.exists(icon_path):
            try:
                self.root.iconbitmap(icon_path)
            except Exception:
                pass

        self.root.protocol("WM_DELETE_WINDOW", self.confirm_exit)

        self.var_target_ip = tk.StringVar()
        self.var_p2p_port = tk.StringVar(value="20250")
        self.var_web_port = tk.StringVar(value="8080")
        self.var_https_port = tk.StringVar(value="4433")
        self.var_ftp_port = tk.StringVar(value="2121")
        self.var_ftp_user = tk.StringVar(value="user")
        self.var_ftp_pwd = tk.StringVar()
        self.selected_nic_ip = tk.StringVar()

        self._p2p_stop_event: threading.Event | None = None

        self._init_style()
        self.build_ui()
        self.i18n.on_change(self._on_lang_changed)

    # ---------- 翻译快捷方法 ----------
    def tr(self, key: str, **params) -> str:
        return self.i18n.t(key, **params)

    # ========== 主题样式 ==========
    def _init_style(self):
        style = configure_ttk_style(self.root)

        style.configure(
            "TButton", font=(FONT_UI, 10), padding=(12, 6),
            background=THEME["card"], foreground=THEME["text"],
        )
        style.map(
            "TButton",
            background=[("active", THEME["surface_alt"]), ("!disabled", THEME["card"])],
            foreground=[("!disabled", THEME["text"])],
        )
        style.configure("TEntry", fieldbackground=THEME["input"], foreground=THEME["text"])
        style.configure(
            "TCombobox", fieldbackground=THEME["input"], background=THEME["card"],
            foreground=THEME["text"], arrowcolor=THEME["text"],
        )
        style.map(
            "TCombobox",
            fieldbackground=[("readonly", THEME["input"])],
            selectbackground=[("readonly", THEME["input"])],
            selectforeground=[("readonly", THEME["text"])],
        )
        style.configure("Primary.TButton", background=THEME["primary"], foreground="#ffffff")
        style.map("Primary.TButton",
                  background=[("active", THEME["primary_dark"]), ("!disabled", THEME["primary"])],
                  foreground=[("!disabled", "#ffffff")])
        style.configure("Success.TButton", background=THEME["success"], foreground="#ffffff")
        style.map("Success.TButton",
                  background=[("active", THEME["success_dark"]), ("!disabled", THEME["success"])],
                  foreground=[("!disabled", "#ffffff")])
        style.configure("Danger.TButton", background=THEME["danger"], foreground="#ffffff")
        style.map("Danger.TButton",
                  background=[("active", THEME["danger_dark"]), ("!disabled", THEME["danger"])],
                  foreground=[("!disabled", "#ffffff")])

        style.configure("Running.TLabel", background=THEME["card"], foreground=THEME["success"],
                        font=(FONT_UI, 10, "bold"))
        style.configure("Stopped.TLabel", background=THEME["card"], foreground=THEME["muted"],
                        font=(FONT_UI, 10))

    def _label(self, parent, key, **kwargs):
        return self.i18n.bind(tk.Label(parent, **kwargs), key)

    def _ttk_label(self, parent, key, **kwargs):
        return self.i18n.bind(ttk.Label(parent, **kwargs), key)

    def _button(self, parent, key, **kwargs):
        return self.i18n.bind(ttk.Button(parent, **kwargs), key)

    def _labelframe(self, parent, key):
        frame = ttk.LabelFrame(parent)
        self.i18n.bind(frame, key)
        return frame

    def _create_status(self, parent, column):
        label = ttk.Label(parent, text=self.tr("status_stopped"), style="Stopped.TLabel")
        label._is_running = False  # type: ignore[attr-defined]
        label.grid(row=0, column=column, padx=8, pady=6, sticky="e")
        parent.columnconfigure(column, weight=1)
        return label

    def build_ui(self):
        # Windows 11 Fluent 风格标题区
        header = tk.Frame(self.root, bg=FESTIVE_HEADER, height=84)
        header.pack(fill="x")
        header.pack_propagate(False)

        self.holiday_canvas = tk.Canvas(
            header, height=14, bg=FESTIVE_HEADER, highlightthickness=0,
        )
        self.holiday_canvas.pack(side="top", fill="x")
        self.holiday_canvas.bind("<Configure>", self._draw_holiday_lights)

        self._label(header, "app_title", font=(FONT_UI, 20, "bold"),
                    bg=FESTIVE_HEADER, fg=THEME["text"]).pack(side="left", padx=24, pady=14)
        self._label(header, "app_subtitle", font=(FONT_UI, 11),
                    bg=FESTIVE_HEADER, fg=THEME["muted"]).pack(side="left", pady=18)

        self._label(
            header, "holiday_greeting", font=(FONT_UI, 10, "bold"),
            bg=THEME["primary"], fg=THEME["bg"], padx=12, pady=4,
        ).pack(side="right", padx=(0, 10), pady=14)

        lang_btn = self.i18n.make_switch_button(
            header, bg=FESTIVE_HEADER_DARK, fg=THEME["text"],
            activebackground=THEME["card"], activeforeground=THEME["text"],
            font=(FONT_UI, 10), padx=12, pady=4,
        )
        lang_btn.pack(side="right", padx=(8, 20), pady=14)
        tk.Frame(header, bg=FESTIVE_GOLD, height=2).pack(side="bottom", fill="x")

        # 网卡选择
        frame_nic = self._labelframe(self.root, "section_nic")
        frame_nic.pack(fill="x", padx=24, pady=6)
        self._ttk_label(frame_nic, "label_local_ip").grid(row=0, column=0, padx=8, pady=8, sticky="w")
        self.nic_combobox = ttk.Combobox(frame_nic, textvariable=self.selected_nic_ip,
                                         state="readonly", width=22)
        self.nic_combobox.grid(row=0, column=1, padx=8, pady=8)
        self._button(frame_nic, "btn_refresh", command=self.refresh_nic).grid(
            row=0, column=2, padx=8, pady=8)

        # IP 列表
        frame_ip = self._labelframe(self.root, "section_ip_list")
        frame_ip.pack(fill="x", padx=24, pady=6)
        self.ip_list = tk.Listbox(frame_ip, height=3, font=(FONT_MONO, 10),
                                  bg=THEME["card"], fg=THEME["text"], relief="flat",
                                  highlightthickness=1, highlightbackground=THEME["border"],
                                  activestyle="none", selectbackground=THEME["primary"],
                                  selectforeground=THEME["bg"])
        self.ip_list.pack(fill="x", padx=8, pady=8)

        # 组网
        frame_p2p = self._labelframe(self.root, "section_p2p")
        frame_p2p.pack(fill="x", padx=24, pady=6)
        self._ttk_label(frame_p2p, "label_target_ip").grid(row=0, column=0, padx=8, pady=6, sticky="w")
        ttk.Entry(frame_p2p, textvariable=self.var_target_ip, width=18).grid(
            row=0, column=1, padx=4, pady=6)
        self._ttk_label(frame_p2p, "label_port").grid(row=0, column=2, padx=8, pady=6, sticky="w")
        ttk.Entry(frame_p2p, textvariable=self.var_p2p_port, width=8).grid(
            row=0, column=3, padx=4, pady=6)
        self.p2p_status = self._create_status(frame_p2p, 4)
        self._button(frame_p2p, "btn_start_p2p", style="Success.TButton",
                     command=self.start_p2p).grid(row=1, column=0, padx=8, pady=6)
        self._button(frame_p2p, "btn_stop_p2p", style="Danger.TButton",
                     command=self.stop_p2p).grid(row=1, column=1, padx=8, pady=6)
        self._button(frame_p2p, "btn_connect_p2p", style="Primary.TButton",
                     command=self.connect_p2p).grid(row=1, column=2, padx=8, pady=6)

        # HTTP
        frame_http = self._labelframe(self.root, "section_http")
        frame_http.pack(fill="x", padx=24, pady=6)
        self._ttk_label(frame_http, "label_http_port").grid(row=0, column=0, padx=8, pady=6, sticky="w")
        ttk.Entry(frame_http, textvariable=self.var_web_port, width=8).grid(
            row=0, column=1, padx=4, pady=6)
        self.http_status = self._create_status(frame_http, 2)
        self.lbl_http_dir = ttk.Label(frame_http, text=self.tr("label_dir", dir=self.engine.web_dir),
                                      wraplength=640)
        self.lbl_http_dir.grid(row=1, column=0, columnspan=3, sticky="w", padx=8, pady=3)
        self._button(frame_http, "btn_choose_http_dir", command=self.choose_http_dir).grid(
            row=2, column=0, padx=8, pady=6)
        self._button(frame_http, "btn_start_http", style="Success.TButton",
                     command=self.start_http).grid(row=2, column=1, padx=8, pady=6)
        self._button(frame_http, "btn_stop_http", style="Danger.TButton",
                     command=self.stop_http).grid(row=2, column=2, padx=8, pady=6, sticky="w")

        # HTTPS
        frame_https = self._labelframe(self.root, "section_https")
        frame_https.pack(fill="x", padx=24, pady=6)
        self._ttk_label(frame_https, "label_https_port").grid(row=0, column=0, padx=8, pady=6, sticky="w")
        ttk.Entry(frame_https, textvariable=self.var_https_port, width=8).grid(
            row=0, column=1, padx=4, pady=6)
        self.https_status = self._create_status(frame_https, 2)
        self._ttk_label(frame_https, "label_https_cert", wraplength=640).grid(
            row=1, column=0, columnspan=3, sticky="w", padx=8, pady=3)
        self._button(frame_https, "btn_start_https", style="Success.TButton",
                     command=self.start_https).grid(row=2, column=0, padx=8, pady=6)
        self._button(frame_https, "btn_stop_https", style="Danger.TButton",
                     command=self.stop_https).grid(row=2, column=1, padx=8, pady=6)

        # FTP
        frame_ftp = self._labelframe(self.root, "section_ftp")
        frame_ftp.pack(fill="x", padx=24, pady=6)
        self._ttk_label(frame_ftp, "label_port").grid(row=0, column=0, padx=8, pady=4, sticky="w")
        ttk.Entry(frame_ftp, textvariable=self.var_ftp_port, width=8).grid(
            row=0, column=1, padx=4, pady=4)
        self.ftp_status = self._create_status(frame_ftp, 2)
        self._ttk_label(frame_ftp, "label_ftp_user").grid(row=1, column=0, padx=8, pady=4, sticky="w")
        ttk.Entry(frame_ftp, textvariable=self.var_ftp_user, width=12).grid(
            row=1, column=1, padx=4, pady=4)
        self._ttk_label(frame_ftp, "label_ftp_pwd").grid(row=2, column=0, padx=8, pady=4, sticky="w")
        ttk.Entry(frame_ftp, textvariable=self.var_ftp_pwd, width=12, show="*").grid(
            row=2, column=1, padx=4, pady=4)
        self.lbl_ftp_dir = ttk.Label(frame_ftp, text=self.tr("label_ftp_dir", dir=self.engine.ftp_dir),
                                     wraplength=640)
        self.lbl_ftp_dir.grid(row=3, column=0, columnspan=3, sticky="w", padx=8, pady=3)
        self._button(frame_ftp, "btn_choose_ftp_dir", command=self.choose_ftp_dir).grid(
            row=4, column=0, padx=8, pady=6)
        self._button(frame_ftp, "btn_start_ftp", style="Success.TButton",
                     command=self.start_ftp).grid(row=4, column=1, padx=8, pady=6)
        self._button(frame_ftp, "btn_stop_ftp", style="Danger.TButton",
                     command=self.stop_ftp).grid(row=4, column=2, padx=8, pady=6, sticky="w")

        # 日志（深色终端风格）
        frame_log = self._labelframe(self.root, "section_log")
        frame_log.pack(fill="both", expand=True, padx=24, pady=(6, 16))
        self.log_box = scrolledtext.ScrolledText(frame_log, state="disabled", height=14,
                                                 font=(FONT_MONO, 10), bg=THEME["log_bg"],
                                                 fg=THEME["log_fg"], insertbackground=THEME["log_fg"],
                                                 relief="flat", highlightthickness=0)
        self.log_box.pack(fill="both", expand=True, padx=8, pady=8)
        self.log_box.tag_config("info", foreground=THEME["log_fg"])
        self.log_box.tag_config("success", foreground="#4ec9b0")
        self.log_box.tag_config("error", foreground="#f48771")
        self.log_box.tag_config("warn", foreground="#dcdcaa")
        self.log_box.tag_config("link", foreground="#569cd6")

        self.refresh_nic()

    def _draw_holiday_lights(self, event):
        """在标题栏绘制轻量灯串装饰，随窗口宽度自适应。"""
        canvas = event.widget
        width = event.width
        if width < 80:
            return

        count = max(6, width // 88)
        points = []
        bulbs = []
        for index in range(count + 1):
            x = index * width / count
            y = 3 if index % 2 == 0 else 9
            points.extend((x, y))
            if index not in (0, count):
                bulbs.append((x, y))

        canvas.delete("all")
        canvas.create_line(*points, fill=FESTIVE_GOLD, width=1.2, smooth=True)
        colors = ("#ffd16b", "#e97961", "#ff963f", "#eee0c8")
        for index, (x, y) in enumerate(bulbs):
            canvas.create_line(x, y - 2, x, y, fill=FESTIVE_GOLD, width=1)
            canvas.create_oval(
                x - 3, y, x + 3, y + 5,
                fill=colors[index % len(colors)], outline="",
            )

    # ========== 语言切换 ==========
    def _on_lang_changed(self):
        try:
            self.root.title(self.tr("app_title"))
            self.lbl_http_dir.config(text=self.tr("label_dir", dir=self.engine.web_dir))
            self.lbl_ftp_dir.config(text=self.tr("label_ftp_dir", dir=self.engine.ftp_dir))
            for label in (self.p2p_status, self.http_status, self.https_status, self.ftp_status):
                running = bool(getattr(label, "_is_running", False))
                label.configure(text=self.tr("status_running" if running else "status_stopped"))
        except tk.TclError:
            pass

    # ========== 退出确认 ==========
    def confirm_exit(self):
        if messagebox.askokcancel(
            self.tr("confirm_exit_title"),
            self.tr("confirm_exit_msg", app=self.tr("app_title")),
        ):
            self.stop_all_services()
            self.root.destroy()

    def stop_all_services(self):
        """退出前统一停止全部服务并释放端口。"""
        if self._p2p_stop_event is not None:
            self._p2p_stop_event.set()
            self._p2p_stop_event = None
        if self.engine.p2p_server:
            try:
                self.engine.p2p_server.close()
            except Exception:
                pass
            self.engine.p2p_server = None
        for attr in ("http_server", "https_server"):
            srv = getattr(self.engine, attr)
            if srv:
                self._shutdown_tcp_server(srv)
                setattr(self.engine, attr, None)
        if self.engine.ftp_server:
            try:
                self.engine.ftp_server.close_all()
            except Exception:
                pass
            self.engine.ftp_server = None

    @staticmethod
    def _shutdown_tcp_server(server):
        """等待服务循环就绪后再 shutdown，避免刚启动时永久等待。"""
        try:
            ready = getattr(server, "_serve_ready", None)
            if ready is not None and ready.wait(timeout=1.0):
                server.shutdown()
        except Exception:
            pass
        try:
            server.server_close()
        except Exception:
            pass

    # ========== 工具方法 ==========
    def log(self, msg, level="info"):
        """线程安全地输出日志（后台线程自动切换到主线程刷新界面）。"""
        line = self.engine.log(msg)

        def append():
            try:
                self.log_box.config(state="normal")
                self.log_box.insert("end", line + "\n", level)
                self.log_box.see("end")
                self.log_box.config(state="disabled")
            except tk.TclError:
                pass

        ui_call(self.root, append)

    def _set_status(self, label, running):
        """线程安全地更新服务状态指示灯。"""
        def apply():
            try:
                label._is_running = bool(running)  # type: ignore[attr-defined]
                label.configure(
                    text=self.tr("status_running" if running else "status_stopped"),
                    style="Running.TLabel" if running else "Stopped.TLabel",
                )
            except tk.TclError:
                pass

        ui_call(self.root, apply)

    def _get_port(self, var, name):
        """校验端口输入，返回合法端口号或 None。"""
        try:
            port = int(var.get().strip())
        except ValueError:
            messagebox.showwarning(
                self.tr("port_invalid_title"),
                self.tr("port_invalid_number", name=name),
            )
            return None
        if not 1 <= port <= 65535:
            messagebox.showwarning(
                self.tr("port_invalid_title"),
                self.tr("port_invalid_range", name=name),
            )
            return None
        return port

    def refresh_nic(self):
        self.engine.refresh_ips()
        ips = self.engine.local_ips
        self.nic_combobox["values"] = ips
        self.ip_list.delete(0, tk.END)
        for ip in ips:
            self.ip_list.insert(tk.END, ip)
        if ips:
            self.selected_nic_ip.set(ips[0])
            self.log(self.tr("log_nic_loaded", count=len(ips)))
        else:
            self.log(self.tr("log_nic_none"), "warn")

    def get_selected_ip(self):
        ip = self.selected_nic_ip.get().strip()
        return ip if ip else "0.0.0.0"

    # ========== 组网 ==========
    def start_p2p(self):
        if self.engine.p2p_server:
            messagebox.showinfo(
                self.tr("msg_info_title"),
                self.tr("msg_already_running", name=self.tr("p2p_name")),
            )
            return
        ip = self.get_selected_ip()
        port = self._get_port(self.var_p2p_port, self.tr("p2p_name"))
        if port is None:
            return

        stop_event = threading.Event()
        self._p2p_stop_event = stop_event

        def run():
            s = socket.socket()
            s.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
            s.settimeout(0.5)
            try:
                s.bind((ip, port))
                s.listen(5)
            except OSError as exc:
                self.log(self.tr("log_p2p_error", err=exc), "error")
                try:
                    s.close()
                except Exception:
                    pass
                return

            self.engine.p2p_server = s
            self.log(self.tr("log_p2p_started", ip=ip, port=port), "success")
            self._set_status(self.p2p_status, True)
            interrupted = False
            while not stop_event.is_set() and self.engine.p2p_server is s:
                try:
                    conn, addr = s.accept()
                except socket.timeout:
                    continue
                except OSError:
                    interrupted = not stop_event.is_set()
                    break
                self.log(self.tr("log_client_connected", addr=addr))
                try:
                    conn.close()
                except Exception:
                    pass
            try:
                s.close()
            except Exception:
                pass
            if interrupted and self.engine.p2p_server is s:
                self.log(self.tr("log_p2p_interrupted"), "error")
                self.engine.p2p_server = None
            self._set_status(self.p2p_status, False)

        threading.Thread(target=run, daemon=True).start()

    def stop_p2p(self):
        srv = self.engine.p2p_server
        if not srv:
            messagebox.showinfo(
                self.tr("msg_info_title"),
                self.tr("msg_not_running", name=self.tr("p2p_name")),
            )
            return
        if self._p2p_stop_event is not None:
            self._p2p_stop_event.set()
            self._p2p_stop_event = None
        self.engine.p2p_server = None
        try:
            srv.close()
        except Exception:
            pass
        self.log(self.tr("log_p2p_stopped"))
        self._set_status(self.p2p_status, False)

    def connect_p2p(self):
        ip = self.var_target_ip.get().strip()
        if not ip:
            messagebox.showwarning(
                self.tr("target_missing_title"), self.tr("target_missing_msg"))
            return
        port = self._get_port(self.var_p2p_port, self.tr("p2p_name"))
        if port is None:
            return

        def run():
            try:
                s = socket.socket()
                s.settimeout(5)
                try:
                    s.connect((ip, port))
                finally:
                    s.close()
                self.log(self.tr("log_connected", ip=ip, port=port), "success")
            except Exception as exc:
                self.log(self.tr("log_connect_failed", err=exc), "error")

        threading.Thread(target=run, daemon=True).start()

    # ========== HTTP ==========
    def choose_http_dir(self):
        d = filedialog.askdirectory()
        if d:
            self.engine.web_dir = d
            self.lbl_http_dir.config(text=self.tr("label_dir", dir=d))
            self.log(self.tr("log_http_dir", dir=d))

    def start_http(self):
        if self.engine.http_server:
            messagebox.showinfo(
                self.tr("msg_info_title"),
                self.tr("msg_already_running", name=self.tr("name_http")),
            )
            return
        ip = self.get_selected_ip()
        port = self._get_port(self.var_web_port, self.tr("name_http"))
        if port is None:
            return
        web_dir = self.engine.web_dir

        def run():
            server = None
            try:
                handler = partial(QuietHTTPHandler, directory=web_dir)
                server = ReusableTCPServer((ip, port), handler)
                self.engine.http_server = server
                self.log(self.tr("log_http_started", ip=ip, port=port), "success")
                self.log(f"→ http://{ip}:{port}", "link")
                self._set_status(self.http_status, True)
                server.serve_forever()
            except Exception as exc:
                self.log(self.tr("log_http_error", err=exc), "error")
                self._set_status(self.http_status, False)
            finally:
                if server is not None:
                    try:
                        server.server_close()
                    except Exception:
                        pass
                    if self.engine.http_server is server:
                        self.engine.http_server = None

        threading.Thread(target=run, daemon=True).start()

    def stop_http(self):
        srv = self.engine.http_server
        if not srv:
            messagebox.showinfo(
                self.tr("msg_info_title"),
                self.tr("msg_not_running", name=self.tr("name_http")),
            )
            return
        self.engine.http_server = None
        self._shutdown_tcp_server(srv)
        self.log(self.tr("log_http_stopped"))
        self._set_status(self.http_status, False)

    # ========== HTTPS ==========
    def start_https(self):
        if self.engine.https_server:
            messagebox.showinfo(
                self.tr("msg_info_title"),
                self.tr("msg_already_running", name=self.tr("name_https")),
            )
            return
        ip = self.get_selected_ip()
        port = self._get_port(self.var_https_port, self.tr("name_https"))
        if port is None:
            return
        web_dir = self.engine.web_dir
        cert = os.path.join(web_dir, "cert.pem")
        key = os.path.join(web_dir, "key.pem")
        if not (os.path.exists(cert) and os.path.exists(key)):
            self.log(self.tr("log_https_missing_cert"), "error")
            self.log(self.tr("log_https_cert_hint", dir=web_dir), "warn")
            return

        def run():
            httpd = None
            try:
                handler = partial(QuietHTTPHandler, directory=web_dir)
                httpd = ReusableTCPServer((ip, port), handler)
                context = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
                context.load_cert_chain(certfile=cert, keyfile=key)
                httpd.socket = context.wrap_socket(httpd.socket, server_side=True)
                self.engine.https_server = httpd
                self.log(self.tr("log_https_started", ip=ip, port=port), "success")
                self.log(f"→ https://{ip}:{port}", "link")
                self._set_status(self.https_status, True)
                httpd.serve_forever()
            except Exception as exc:
                self.log(self.tr("log_https_error", err=exc), "error")
                self._set_status(self.https_status, False)
            finally:
                if httpd is not None:
                    try:
                        httpd.server_close()
                    except Exception:
                        pass
                    if self.engine.https_server is httpd:
                        self.engine.https_server = None

        threading.Thread(target=run, daemon=True).start()

    def stop_https(self):
        srv = self.engine.https_server
        if not srv:
            messagebox.showinfo(
                self.tr("msg_info_title"),
                self.tr("msg_not_running", name=self.tr("name_https")),
            )
            return
        self.engine.https_server = None
        self._shutdown_tcp_server(srv)
        self.log(self.tr("log_https_stopped"))
        self._set_status(self.https_status, False)

    # ========== FTP ==========
    def choose_ftp_dir(self):
        d = filedialog.askdirectory()
        if d:
            self.engine.ftp_dir = d
            self.lbl_ftp_dir.config(text=self.tr("label_ftp_dir", dir=d))
            self.log(self.tr("log_ftp_dir", dir=d))

    def start_ftp(self):
        if self.engine.ftp_server:
            messagebox.showinfo(
                self.tr("msg_info_title"),
                self.tr("msg_already_running", name=self.tr("name_ftp")),
            )
            return
        ip = self.get_selected_ip()
        port = self._get_port(self.var_ftp_port, self.tr("name_ftp"))
        if port is None:
            return
        user = self.var_ftp_user.get().strip()
        pwd = self.var_ftp_pwd.get().strip()
        if not user or not pwd:
            messagebox.showwarning(
                self.tr("credential_missing_title"),
                self.tr("credential_missing_msg"),
            )
            return
        path = self.engine.ftp_dir

        def run():
            try:
                try:
                    from pyftpdlib.authorizers import DummyAuthorizer
                    from pyftpdlib.handlers import FTPHandler
                    from pyftpdlib.servers import FTPServer
                except ImportError:
                    self.log(self.tr("log_ftp_installing"), "warn")
                    proc = subprocess.run(
                        [sys.executable, "-m", "pip", "install", "pyftpdlib",
                         "-i", "https://pypi.tuna.tsinghua.edu.cn/simple"],
                        capture_output=True, text=True, timeout=300,
                    )
                    if proc.returncode != 0:
                        detail = (proc.stderr or proc.stdout or "").strip()
                        self.log(self.tr("log_ftp_install_failed", err=detail), "error")
                        return
                    from pyftpdlib.authorizers import DummyAuthorizer
                    from pyftpdlib.handlers import FTPHandler
                    from pyftpdlib.servers import FTPServer

                auth = DummyAuthorizer()
                auth.add_user(user, pwd, path, perm="elradfmw")
                handler = FTPHandler
                handler.authorizer = auth
                server = FTPServer((ip, port), handler)
                self.engine.ftp_server = server
                self.log(self.tr("log_ftp_started", ip=ip, port=port), "success")
                self.log(f"→ ftp://{ip}:{port} ({user})", "link")
                self._set_status(self.ftp_status, True)
                server.serve_forever()
            except Exception as exc:
                self.log(self.tr("log_ftp_error", err=exc), "error")
                self._set_status(self.ftp_status, False)

        threading.Thread(target=run, daemon=True).start()

    def stop_ftp(self):
        srv = self.engine.ftp_server
        if not srv:
            messagebox.showinfo(
                self.tr("msg_info_title"),
                self.tr("msg_not_running", name=self.tr("name_ftp")),
            )
            return
        self.engine.ftp_server = None
        try:
            srv.close_all()
        except Exception:
            pass
        self.log(self.tr("log_ftp_stopped"))
        self._set_status(self.ftp_status, False)

    def run(self):
        self.root.mainloop()
