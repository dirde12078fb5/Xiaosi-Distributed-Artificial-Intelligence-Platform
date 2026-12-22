"""外网通服 —— 公网网络服务套件（图形界面）。

功能概览：
    * 外网组网服务：监听 TCP 端口，探测客户端接入
    * HTTP 外网服务：一键发布静态站点
    * HTTPS 外网加密服务：基于 cert.pem / key.pem 的加密站点
    * FTP 外网文件服务：账号密码保护的文件共享

支持多网卡绑定、独立端口配置、服务状态指示与运行日志。
"""

import tkinter as tk
from tkinter import ttk, scrolledtext, filedialog, messagebox
import threading
import socket
import time
import os
import sys
import http.server
import socketserver
import ssl
from functools import partial

# ==============================
# 主题配色（统一现代扁平风格）
# ==============================
THEME = {
    "bg": "#f0f2f5",            # 页面背景灰
    "card": "#ffffff",          # 卡片白
    "primary": "#007bff",       # 主色调蓝
    "primary_dark": "#0056b3",  # 主色按下
    "text": "#333333",          # 正文黑
    "muted": "#666666",         # 次要灰
    "success": "#28a745",       # 成功绿
    "success_dark": "#1e7e34",
    "danger": "#dc3545",        # 危险红
    "danger_dark": "#a71d2a",
    "log_bg": "#1e1e1e",        # 日志终端背景
    "log_fg": "#d4d4d4",        # 日志正文
}

APP_TITLE = "外网通服"
APP_SUBTITLE = "公网网络服务套件"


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
            s.connect(("8.8.8.8", 80))
            ips.add(s.getsockname()[0])
            s.close()
        except Exception:
            pass
        return sorted(ips)


# ==============================
# E - Engine 引擎层
# ==============================
class VPNEngine:
    """服务引擎：保存服务句柄与运行日志。"""

    def __init__(self):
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
        t = time.strftime("%H:%M:%S")
        self.logs.append(f"[{t}] {msg}")
        if len(self.logs) > 200:
            self.logs.pop(0)


# ==============================
# 静音 HTTP 处理器
# ==============================
class QuietHTTPHandler(http.server.SimpleHTTPRequestHandler):
    """不打印访问日志、忽略 favicon 请求的静态文件处理器。"""

    def log_message(self, fmt, *args):
        pass

    def do_GET(self):
        try:
            if "favicon" in self.path:
                self.send_response(204)
                self.end_headers()
                return
            super().do_GET()
        except Exception:
            pass


class ReusableTCPServer(socketserver.TCPServer):
    """允许端口快速复用的 TCP 服务器，便于服务反复启停。"""

    allow_reuse_address = True


# ==============================
# G - GUI 界面层
# ==============================
class VPNGui:
    def __init__(self, engine):
        self.root = tk.Tk()
        self.engine = engine
        self.root.title(APP_TITLE)
        self.root.geometry("840x960")
        self.root.minsize(780, 860)
        self.root.configure(bg=THEME["bg"])

        icon_path = os.path.join(os.path.dirname(os.path.abspath(__file__)), "xiaosi.ico")
        if os.path.exists(icon_path):
            try:
                self.root.iconbitmap(icon_path)
            except Exception:
                pass

        # 退出确认绑定
        self.root.protocol("WM_DELETE_WINDOW", self.confirm_exit)

        self.var_target_ip = tk.StringVar()
        self.var_p2p_port = tk.StringVar(value="20250")
        self.var_web_port = tk.StringVar(value="8080")
        self.var_https_port = tk.StringVar(value="4433")
        self.var_ftp_port = tk.StringVar(value="2121")
        self.var_ftp_user = tk.StringVar(value="user")
        self.var_ftp_pwd = tk.StringVar(value="123456")
        self.selected_nic_ip = tk.StringVar()

        self._init_style()
        self.build_ui()

    # ========== 主题样式 ==========
    def _init_style(self):
        style = ttk.Style(self.root)
        style.theme_use("clam")

        style.configure("TFrame", background=THEME["bg"])
        style.configure("TLabel", background=THEME["card"], foreground=THEME["text"],
                        font=("微软雅黑", 10))
        style.configure("TLabelframe", background=THEME["card"], borderwidth=1, relief="solid")
        style.configure("TLabelframe.Label", background=THEME["card"], foreground=THEME["primary"],
                        font=("微软雅黑", 11, "bold"))

        style.configure("TButton", font=("微软雅黑", 10), padding=(12, 6))
        style.configure("Primary.TButton", background=THEME["primary"], foreground="white")
        style.map("Primary.TButton",
                  background=[("active", THEME["primary_dark"]), ("!disabled", THEME["primary"])],
                  foreground=[("!disabled", "white")])
        style.configure("Success.TButton", background=THEME["success"], foreground="white")
        style.map("Success.TButton",
                  background=[("active", THEME["success_dark"]), ("!disabled", THEME["success"])],
                  foreground=[("!disabled", "white")])
        style.configure("Danger.TButton", background=THEME["danger"], foreground="white")
        style.map("Danger.TButton",
                  background=[("active", THEME["danger_dark"]), ("!disabled", THEME["danger"])],
                  foreground=[("!disabled", "white")])

        style.configure("Running.TLabel", background=THEME["card"], foreground=THEME["success"],
                        font=("微软雅黑", 10, "bold"))
        style.configure("Stopped.TLabel", background=THEME["card"], foreground=THEME["muted"],
                        font=("微软雅黑", 10))

    def build_ui(self):
        # 顶部标题栏
        header = tk.Frame(self.root, bg=THEME["primary"], height=72)
        header.pack(fill="x")
        tk.Label(header, text=APP_TITLE, font=("微软雅黑", 20, "bold"),
                 bg=THEME["primary"], fg="white").pack(side="left", padx=24, pady=16)
        tk.Label(header, text=APP_SUBTITLE, font=("微软雅黑", 11),
                 bg=THEME["primary"], fg="#cce0ff").pack(side="left", pady=20)

        # 网卡选择
        frame_nic = ttk.LabelFrame(self.root, text=" 选择外网接口 ")
        frame_nic.pack(fill="x", padx=24, pady=6)
        ttk.Label(frame_nic, text="外网 IP：").grid(row=0, column=0, padx=8, pady=8, sticky="w")
        self.nic_combobox = ttk.Combobox(frame_nic, textvariable=self.selected_nic_ip,
                                         state="readonly", width=22)
        self.nic_combobox.grid(row=0, column=1, padx=8, pady=8)
        ttk.Button(frame_nic, text="刷新接口", command=self.refresh_nic).grid(row=0, column=2, padx=8, pady=8)

        # IP 列表
        frame_ip = ttk.LabelFrame(self.root, text=" 外网 IP 地址 ")
        frame_ip.pack(fill="x", padx=24, pady=6)
        self.ip_list = tk.Listbox(frame_ip, height=3, font=("Consolas", 10),
                                  bg=THEME["card"], fg=THEME["text"], relief="flat",
                                  highlightthickness=1, highlightbackground="#d0d7de",
                                  activestyle="none", selectbackground=THEME["primary"])
        self.ip_list.pack(fill="x", padx=8, pady=8)

        # 组网
        frame_p2p = ttk.LabelFrame(self.root, text=" 外网组网服务 ")
        frame_p2p.pack(fill="x", padx=24, pady=6)
        ttk.Label(frame_p2p, text="目标 IP：").grid(row=0, column=0, padx=8, pady=6, sticky="w")
        ttk.Entry(frame_p2p, textvariable=self.var_target_ip, width=18).grid(row=0, column=1, padx=4, pady=6)
        ttk.Label(frame_p2p, text="端口：").grid(row=0, column=2, padx=8, pady=6, sticky="w")
        ttk.Entry(frame_p2p, textvariable=self.var_p2p_port, width=8).grid(row=0, column=3, padx=4, pady=6)
        self.p2p_status = ttk.Label(frame_p2p, text="● 已停止", style="Stopped.TLabel")
        self.p2p_status.grid(row=0, column=4, padx=8, pady=6, sticky="e")
        frame_p2p.columnconfigure(4, weight=1)
        ttk.Button(frame_p2p, text="启动组网", style="Success.TButton",
                   command=self.start_p2p).grid(row=1, column=0, padx=8, pady=6)
        ttk.Button(frame_p2p, text="停止组网", style="Danger.TButton",
                   command=self.stop_p2p).grid(row=1, column=1, padx=8, pady=6)
        ttk.Button(frame_p2p, text="连接组网", style="Primary.TButton",
                   command=self.connect_p2p).grid(row=1, column=2, padx=8, pady=6)

        # HTTP
        frame_http = ttk.LabelFrame(self.root, text=" HTTP 外网服务 ")
        frame_http.pack(fill="x", padx=24, pady=6)
        ttk.Label(frame_http, text="端口：").grid(row=0, column=0, padx=8, pady=6, sticky="w")
        ttk.Entry(frame_http, textvariable=self.var_web_port, width=8).grid(row=0, column=1, padx=4, pady=6)
        self.http_status = ttk.Label(frame_http, text="● 已停止", style="Stopped.TLabel")
        self.http_status.grid(row=0, column=2, padx=8, pady=6, sticky="e")
        frame_http.columnconfigure(2, weight=1)
        self.lbl_http_dir = ttk.Label(frame_http, text=f"目录：{self.engine.web_dir}", wraplength=640)
        self.lbl_http_dir.grid(row=1, column=0, columnspan=3, sticky="w", padx=8, pady=3)
        ttk.Button(frame_http, text="选择网站文件夹", command=self.choose_http_dir).grid(row=2, column=0, padx=8, pady=6)
        ttk.Button(frame_http, text="启动 HTTP", style="Success.TButton",
                   command=self.start_http).grid(row=2, column=1, padx=8, pady=6)
        ttk.Button(frame_http, text="停止 HTTP", style="Danger.TButton",
                   command=self.stop_http).grid(row=2, column=2, padx=8, pady=6, sticky="w")

        # HTTPS
        frame_https = ttk.LabelFrame(self.root, text=" HTTPS 外网加密服务 ")
        frame_https.pack(fill="x", padx=24, pady=6)
        ttk.Label(frame_https, text="HTTPS 端口：").grid(row=0, column=0, padx=8, pady=6, sticky="w")
        ttk.Entry(frame_https, textvariable=self.var_https_port, width=8).grid(row=0, column=1, padx=4, pady=6)
        self.https_status = ttk.Label(frame_https, text="● 已停止", style="Stopped.TLabel")
        self.https_status.grid(row=0, column=2, padx=8, pady=6, sticky="e")
        frame_https.columnconfigure(2, weight=1)
        ttk.Label(frame_https, text="证书：站点目录下的 cert.pem / key.pem",
                  wraplength=640).grid(row=1, column=0, columnspan=3, sticky="w", padx=8, pady=3)
        ttk.Button(frame_https, text="启动 HTTPS", style="Success.TButton",
                   command=self.start_https).grid(row=2, column=0, padx=8, pady=6)
        ttk.Button(frame_https, text="停止 HTTPS", style="Danger.TButton",
                   command=self.stop_https).grid(row=2, column=1, padx=8, pady=6)

        # FTP
        frame_ftp = ttk.LabelFrame(self.root, text=" FTP 外网文件服务 ")
        frame_ftp.pack(fill="x", padx=24, pady=6)
        ttk.Label(frame_ftp, text="端口：").grid(row=0, column=0, padx=8, pady=4, sticky="w")
        ttk.Entry(frame_ftp, textvariable=self.var_ftp_port, width=8).grid(row=0, column=1, padx=4, pady=4)
        self.ftp_status = ttk.Label(frame_ftp, text="● 已停止", style="Stopped.TLabel")
        self.ftp_status.grid(row=0, column=2, padx=8, pady=4, sticky="e")
        frame_ftp.columnconfigure(2, weight=1)
        ttk.Label(frame_ftp, text="用户：").grid(row=1, column=0, padx=8, pady=4, sticky="w")
        ttk.Entry(frame_ftp, textvariable=self.var_ftp_user, width=12).grid(row=1, column=1, padx=4, pady=4)
        ttk.Label(frame_ftp, text="密码：").grid(row=2, column=0, padx=8, pady=4, sticky="w")
        ttk.Entry(frame_ftp, textvariable=self.var_ftp_pwd, width=12, show="*").grid(row=2, column=1, padx=4, pady=4)
        self.lbl_ftp_dir = ttk.Label(frame_ftp, text=f"FTP 目录：{self.engine.ftp_dir}", wraplength=640)
        self.lbl_ftp_dir.grid(row=3, column=0, columnspan=3, sticky="w", padx=8, pady=3)
        ttk.Button(frame_ftp, text="选择 FTP 文件夹", command=self.choose_ftp_dir).grid(row=4, column=0, padx=8, pady=6)
        ttk.Button(frame_ftp, text="启动 FTP", style="Success.TButton",
                   command=self.start_ftp).grid(row=4, column=1, padx=8, pady=6)
        ttk.Button(frame_ftp, text="停止 FTP", style="Danger.TButton",
                   command=self.stop_ftp).grid(row=4, column=2, padx=8, pady=6, sticky="w")

        # 日志（深色终端风格）
        frame_log = ttk.LabelFrame(self.root, text=" 外网服务日志 ")
        frame_log.pack(fill="both", expand=True, padx=24, pady=(6, 16))
        self.log_box = scrolledtext.ScrolledText(frame_log, state="disabled", height=14,
                                                 font=("Consolas", 10), bg=THEME["log_bg"],
                                                 fg=THEME["log_fg"], insertbackground=THEME["log_fg"],
                                                 relief="flat", highlightthickness=0)
        self.log_box.pack(fill="both", expand=True, padx=8, pady=8)
        self.log_box.tag_config("info", foreground=THEME["log_fg"])
        self.log_box.tag_config("success", foreground="#4ec9b0")
        self.log_box.tag_config("error", foreground="#f48771")
        self.log_box.tag_config("warn", foreground="#dcdcaa")
        self.log_box.tag_config("link", foreground="#569cd6")

        self.refresh_nic()

    # ========== 退出确认 ==========
    def confirm_exit(self):
        if messagebox.askokcancel("确认退出", f"确定要关闭{APP_TITLE}吗？\n所有服务将停止运行。"):
            self.stop_all_services()
            self.root.destroy()

    def stop_all_services(self):
        """退出前统一停止全部服务并释放端口。"""
        if self.engine.p2p_server:
            try:
                self.engine.p2p_server.close()
            except Exception:
                pass
            self.engine.p2p_server = None
        for attr in ("http_server", "https_server"):
            srv = getattr(self.engine, attr)
            if srv:
                try:
                    srv.shutdown()
                    srv.server_close()
                except Exception:
                    pass
                setattr(self.engine, attr, None)
        if self.engine.ftp_server:
            try:
                self.engine.ftp_server.close_all()
            except Exception:
                pass
            self.engine.ftp_server = None

    # ========== 工具方法 ==========
    def log(self, msg, level="info"):
        """线程安全地输出日志（后台线程自动切换到主线程刷新界面）。"""
        self.engine.log(msg)
        line = self.engine.logs[-1]

        def append():
            self.log_box.config(state="normal")
            self.log_box.insert("end", line + "\n", level)
            self.log_box.see("end")
            self.log_box.config(state="disabled")

        if threading.current_thread() is threading.main_thread():
            append()
        else:
            self.root.after(0, append)

    def _set_status(self, label, running):
        """线程安全地更新服务状态指示灯。"""
        def apply():
            if running:
                label.configure(text="● 运行中", style="Running.TLabel")
            else:
                label.configure(text="● 已停止", style="Stopped.TLabel")

        if threading.current_thread() is threading.main_thread():
            apply()
        else:
            self.root.after(0, apply)

    def _get_port(self, var, name):
        """校验端口输入，返回合法端口号或 None。"""
        try:
            port = int(var.get().strip())
        except ValueError:
            messagebox.showwarning("端口无效", f"请输入 {name} 的数字端口号")
            return None
        if not 1 <= port <= 65535:
            messagebox.showwarning("端口无效", f"{name} 端口需在 1-65535 之间")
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
            self.log(f"已加载外网接口: {len(ips)} 个")
        else:
            self.log("未检测到可用外网接口", "warn")

    def get_selected_ip(self):
        ip = self.selected_nic_ip.get().strip()
        return ip if ip else "0.0.0.0"

    # ========== 组网 ==========
    def start_p2p(self):
        if self.engine.p2p_server:
            messagebox.showinfo("提示", "组网服务已在运行")
            return
        ip = self.get_selected_ip()
        port = self._get_port(self.var_p2p_port, "组网")
        if port is None:
            return

        def run():
            try:
                s = socket.socket()
                s.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
                s.bind((ip, port))
                s.listen(5)
                self.engine.p2p_server = s
                self.log(f"外网组网服务已启动 {ip}:{port}", "success")
                self._set_status(self.p2p_status, True)
                while self.engine.p2p_server:
                    c, a = s.accept()
                    self.log(f"客户端接入 {a}")
                    c.close()
            except OSError:
                if self.engine.p2p_server:
                    self.log("外网组网服务意外中断", "error")
            except Exception as e:
                self.log(f"组网异常: {e}", "error")

        threading.Thread(target=run, daemon=True).start()

    def stop_p2p(self):
        if not self.engine.p2p_server:
            messagebox.showinfo("提示", "组网服务未在运行")
            return
        srv = self.engine.p2p_server
        self.engine.p2p_server = None
        try:
            srv.close()
        except Exception:
            pass
        self.log("外网组网服务已停止")
        self._set_status(self.p2p_status, False)

    def connect_p2p(self):
        ip = self.var_target_ip.get().strip()
        if not ip:
            messagebox.showwarning("目标缺失", "请填写要连接的目标 IP")
            return
        port = self._get_port(self.var_p2p_port, "组网")
        if port is None:
            return

        def run():
            try:
                s = socket.socket()
                s.settimeout(5)
                s.connect((ip, port))
                self.log(f"已连接 {ip}:{port}", "success")
                s.close()
            except Exception as e:
                self.log(f"连接失败: {e}", "error")

        threading.Thread(target=run, daemon=True).start()

    # ========== HTTP ==========
    def choose_http_dir(self):
        d = filedialog.askdirectory()
        if d:
            self.engine.web_dir = d
            self.lbl_http_dir.config(text=f"目录：{d}")
            self.log(f"HTTP 目录: {d}")

    def start_http(self):
        if self.engine.http_server:
            messagebox.showinfo("提示", "HTTP 服务已在运行")
            return
        ip = self.get_selected_ip()
        port = self._get_port(self.var_web_port, "HTTP")
        if port is None:
            return
        web_dir = self.engine.web_dir

        def run():
            try:
                handler = partial(QuietHTTPHandler, directory=web_dir)
                self.engine.http_server = ReusableTCPServer((ip, port), handler)
                self.log(f"HTTP 外网服务启动 {ip}:{port}", "success")
                self.log(f"→ http://{ip}:{port}", "link")
                self._set_status(self.http_status, True)
                self.engine.http_server.serve_forever()
            except Exception as e:
                self.log(f"HTTP 异常: {e}", "error")
                self._set_status(self.http_status, False)

        threading.Thread(target=run, daemon=True).start()

    def stop_http(self):
        if not self.engine.http_server:
            messagebox.showinfo("提示", "HTTP 服务未在运行")
            return
        srv = self.engine.http_server
        self.engine.http_server = None
        try:
            srv.shutdown()
            srv.server_close()
        except Exception:
            pass
        self.log("HTTP 外网服务已停止")
        self._set_status(self.http_status, False)

    # ========== HTTPS ==========
    def start_https(self):
        if self.engine.https_server:
            messagebox.showinfo("提示", "HTTPS 服务已在运行")
            return
        ip = self.get_selected_ip()
        port = self._get_port(self.var_https_port, "HTTPS")
        if port is None:
            return
        web_dir = self.engine.web_dir
        cert = os.path.join(web_dir, "cert.pem")
        key = os.path.join(web_dir, "key.pem")
        if not (os.path.exists(cert) and os.path.exists(key)):
            self.log("HTTPS 启动失败：缺少证书文件 cert.pem / key.pem", "error")
            self.log(f"请将证书放入站点目录：{web_dir}", "warn")
            return

        def run():
            try:
                handler = partial(QuietHTTPHandler, directory=web_dir)
                httpd = ReusableTCPServer((ip, port), handler)
                context = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
                context.load_cert_chain(certfile=cert, keyfile=key)
                httpd.socket = context.wrap_socket(httpd.socket, server_side=True)
                self.engine.https_server = httpd
                self.log(f"HTTPS 外网服务启动 {ip}:{port}", "success")
                self.log(f"→ https://{ip}:{port}", "link")
                self._set_status(self.https_status, True)
                httpd.serve_forever()
            except Exception as e:
                self.log(f"HTTPS 异常: {e}", "error")
                self._set_status(self.https_status, False)

        threading.Thread(target=run, daemon=True).start()

    def stop_https(self):
        if not self.engine.https_server:
            messagebox.showinfo("提示", "HTTPS 服务未在运行")
            return
        srv = self.engine.https_server
        self.engine.https_server = None
        try:
            srv.shutdown()
            srv.server_close()
        except Exception:
            pass
        self.log("HTTPS 外网服务已停止")
        self._set_status(self.https_status, False)

    # ========== FTP ==========
    def choose_ftp_dir(self):
        d = filedialog.askdirectory()
        if d:
            self.engine.ftp_dir = d
            self.lbl_ftp_dir.config(text=f"FTP 目录：{d}")
            self.log(f"FTP 目录: {d}")

    def start_ftp(self):
        if self.engine.ftp_server:
            messagebox.showinfo("提示", "FTP 服务已在运行")
            return
        ip = self.get_selected_ip()
        port = self._get_port(self.var_ftp_port, "FTP")
        if port is None:
            return
        user = self.var_ftp_user.get().strip()
        pwd = self.var_ftp_pwd.get().strip()
        if not user or not pwd:
            messagebox.showwarning("账号缺失", "请填写 FTP 用户名和密码")
            return
        path = self.engine.ftp_dir

        def run():
            try:
                try:
                    from pyftpdlib.authorizers import DummyAuthorizer
                    from pyftpdlib.handlers import FTPHandler
                    from pyftpdlib.servers import FTPServer
                except ImportError:
                    self.log("缺少 FTP 依赖，正在自动安装 pyftpdlib ...", "warn")
                    os.system(f'"{sys.executable}" -m pip install pyftpdlib '
                              f'-i https://pypi.tuna.tsinghua.edu.cn/simple')
                    from pyftpdlib.authorizers import DummyAuthorizer
                    from pyftpdlib.handlers import FTPHandler
                    from pyftpdlib.servers import FTPServer

                auth = DummyAuthorizer()
                auth.add_user(user, pwd, path, perm="elradfmw")
                handler = FTPHandler
                handler.authorizer = auth
                self.engine.ftp_server = FTPServer((ip, port), handler)
                self.log(f"FTP 外网服务启动 {ip}:{port}", "success")
                self.log(f"→ ftp://{user}:{pwd}@{ip}:{port}", "link")
                self._set_status(self.ftp_status, True)
                self.engine.ftp_server.serve_forever()
            except Exception as e:
                self.log(f"FTP 异常: {e}", "error")
                self._set_status(self.ftp_status, False)

        threading.Thread(target=run, daemon=True).start()

    def stop_ftp(self):
        if not self.engine.ftp_server:
            messagebox.showinfo("提示", "FTP 服务未在运行")
            return
        srv = self.engine.ftp_server
        self.engine.ftp_server = None
        try:
            srv.close_all()
        except Exception:
            pass
        self.log("FTP 外网服务已停止")
        self._set_status(self.ftp_status, False)

    def run(self):
        self.root.mainloop()


# ==============================
# 程序入口
# ==============================
if __name__ == "__main__":
    engine = VPNEngine()
    app = VPNGui(engine)
    app.run()
