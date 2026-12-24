"""小思分布式人工智能网络模块 —— WiFi 扫描与联网工具。

功能概览：
    * 扫描附近无线网络，展示信号强度、网络类型与加密方式
    * 信号强弱以颜色标注（绿 / 黄 / 红）
    * 一键连接指定 WiFi（自动生成并清理系统配置文件）

支持中文 / 英文系统输出解析，界面支持中文 / English 实时切换；
扫描与连接均在后台线程执行，界面不卡顿。
"""

from __future__ import annotations

import ctypes
import os
import re
import subprocess
import sys
import tempfile
import threading
import tkinter as tk
from tkinter import messagebox, ttk
from xml.sax.saxutils import escape

from 小思界面公共 import THEME, I18n, enable_dpi_awareness, ui_call

APP_TITLE = "Xiao Si Distributed AI Network Module"
APP_SUBTITLE = "快速扫描并分析附近的无线网络信号"

FONT_UI = "Microsoft YaHei UI"

TRANSLATIONS: dict[str, dict[str, str]] = {
    "zh": {
        "app_title": "小思分布式人工智能网络模块",
        "app_subtitle": "快速扫描并分析附近的无线网络信号",
        "btn_scan": "开始扫描",
        "btn_scanning": "扫描中...",
        "label_password": "密码:",
        "btn_connect": "连接网络",
        "btn_connecting": "连接中...",
        "col_ssid": "网络名称 (SSID)",
        "col_signal": "信号强度",
        "col_type": "网络类型",
        "col_auth": "加密方式",
        "status_ready": "就绪",
        "status_scanning": "正在扫描附近的 WiFi 网络，请稍候...",
        "status_scan_done": "扫描完成，共发现 {count} 个网络",
        "status_scan_error": "扫描过程中发生错误",
        "status_unknown": "未知",
        "status_connecting": "正在连接到 {ssid}...",
        "status_connect_ok": "成功连接到 {ssid}",
        "status_connect_fail": "连接到 {ssid} 失败",
        "title_error": "错误",
        "title_warning": "警告",
        "title_success": "成功",
        "title_exit": "退出",
        "msg_select_network": "请先选择一个网络",
        "msg_enter_password": "请输入密码",
        "msg_scan_failed": "无法完成扫描: {error}",
        "msg_connect_failed": "无法连接到 {ssid}\n{error}",
        "msg_connected": "已成功连接到 {ssid}",
        "confirm_exit_msg": "确定要退出 {app} 吗？",
    },
    "en": {
        "app_title": "Xiao Si Distributed AI Network Module",
        "app_subtitle": "Quickly scan and analyze nearby wireless networks",
        "btn_scan": "Scan",
        "btn_scanning": "Scanning...",
        "label_password": "Password:",
        "btn_connect": "Connect",
        "btn_connecting": "Connecting...",
        "col_ssid": "Network (SSID)",
        "col_signal": "Signal",
        "col_type": "Type",
        "col_auth": "Authentication",
        "status_ready": "Ready",
        "status_scanning": "Scanning nearby WiFi networks, please wait...",
        "status_scan_done": "Scan complete, found {count} network(s)",
        "status_scan_error": "An error occurred while scanning",
        "status_unknown": "Unknown",
        "status_connecting": "Connecting to {ssid}...",
        "status_connect_ok": "Successfully connected to {ssid}",
        "status_connect_fail": "Failed to connect to {ssid}",
        "title_error": "Error",
        "title_warning": "Warning",
        "title_success": "Success",
        "title_exit": "Exit",
        "msg_select_network": "Please select a network first",
        "msg_enter_password": "Please enter the password",
        "msg_scan_failed": "Scan failed: {error}",
        "msg_connect_failed": "Could not connect to {ssid}\n{error}",
        "msg_connected": "Successfully connected to {ssid}",
        "confirm_exit_msg": "Exit {app}?",
    },
}


class WiFiScannerPro:
    def __init__(self, root: tk.Tk, i18n: I18n | None = None):
        enable_dpi_awareness()
        self.root = root
        self.i18n = i18n or I18n(TRANSLATIONS)
        self.root.title(self.tr("app_title"))
        self.root.geometry("800x800")
        self.root.minsize(720, 640)
        self.root.configure(bg=THEME["bg"])

        # 设置窗口图标（存在才加载）
        icon_path = os.path.join(os.path.dirname(os.path.abspath(__file__)), "xiaosi.ico")
        if os.path.exists(icon_path):
            try:
                self.root.iconbitmap(icon_path)
            except Exception:
                pass

        # 使用更现代的 clam 主题
        self.style = ttk.Style()
        self.style.theme_use("clam")
        self.style.configure(
            "Treeview", font=(FONT_UI, 10), rowheight=28,
            background=THEME["card"], fieldbackground=THEME["card"],
            foreground=THEME["text"],
        )
        self.style.configure(
            "Treeview.Heading", font=(FONT_UI, 10, "bold"),
            background="#39332e", foreground=THEME["text"],
        )
        self.style.map(
            "Treeview",
            background=[("selected", THEME["primary"])],
            foreground=[("selected", THEME["bg"])],
        )
        self.style.map(
            "Treeview.Heading",
            background=[("active", THEME["primary"])],
            foreground=[("active", THEME["bg"])],
        )

        # 状态栏文案：记录 key 与参数，便于切换语言时刷新
        self._status_key = "status_ready"
        self._status_params: dict[str, object] = {}
        self._scanning = False
        self._connecting = False
        self._closing = False

        self.create_widgets()
        self.i18n.on_change(self._on_lang_changed)
        self.root.protocol("WM_DELETE_WINDOW", self.on_closing)

    def tr(self, key: str, **params) -> str:
        return self.i18n.t(key, **params)

    def _set_status(self, key: str, **params) -> None:
        self._status_key = key
        self._status_params = params
        self.status_var.set(self.tr(key, **params))

    def _on_lang_changed(self) -> None:
        try:
            self.root.title(self.tr("app_title"))
            self._set_status(self._status_key, **self._status_params)
            if self._scanning:
                self.scan_button.config(text=self.tr("btn_scanning"))
            if self._connecting:
                self.connect_button.config(text=self.tr("btn_connecting"))
        except tk.TclError:
            pass

    def create_widgets(self):
        # --- 顶部标题栏 ---
        header_frame = tk.Frame(self.root, bg=THEME["bg"], pady=18)
        header_frame.pack(fill="x")

        self._title_label = tk.Label(
            header_frame, font=(FONT_UI, 22, "bold"),
            bg=THEME["bg"], fg=THEME["primary"],
        )
        self.i18n.bind(self._title_label, "app_title")
        self._title_label.pack()

        self._subtitle_label = tk.Label(
            header_frame, font=(FONT_UI, 10), bg=THEME["bg"], fg=THEME["muted"]
        )
        self.i18n.bind(self._subtitle_label, "app_subtitle")
        self._subtitle_label.pack(pady=4)

        self.i18n.make_switch_button(
            header_frame, bg=THEME["card"], fg=THEME["text"],
            activebackground="#514035", activeforeground="white",
            font=(FONT_UI, 9), padx=10, pady=3,
        ).place(relx=1.0, x=-16, y=16, anchor="ne")

        # --- 控制区域 ---
        control_frame = tk.Frame(self.root, bg=THEME["bg"], pady=10)
        control_frame.pack(fill="x", padx=20)

        self.scan_button = tk.Button(
            control_frame,
            font=(FONT_UI, 12, "bold"),
            bg=THEME["primary"],
            fg=THEME["bg"],
            activebackground=THEME["primary_dark"],
            activeforeground=THEME["bg"],
            relief="flat",
            cursor="hand2",
            command=self.start_scan_thread,
            padx=20,
            pady=10,
        )
        self.i18n.bind(self.scan_button, "btn_scan")
        self.scan_button.pack(side="left", padx=5)

        # --- 连接控制区域 ---
        connect_frame = tk.Frame(self.root, bg=THEME["bg"], pady=10)
        connect_frame.pack(fill="x", padx=20)

        self._pwd_label = tk.Label(connect_frame, font=(FONT_UI, 10),
                                   bg=THEME["bg"], fg=THEME["text"])
        self.i18n.bind(self._pwd_label, "label_password")
        self._pwd_label.pack(side="left", padx=5)

        self.password_entry = tk.Entry(
            connect_frame, font=(FONT_UI, 10), show="*", width=20,
            bg="#201d1b", fg=THEME["text"], insertbackground=THEME["text"],
            relief="flat",
        )
        self.password_entry.pack(side="left", padx=5)
        self.password_entry.bind("<Return>", lambda _event: self.start_connect_thread())

        self.connect_button = tk.Button(
            connect_frame,
            font=(FONT_UI, 12, "bold"),
            bg=THEME["success"],
            fg=THEME["bg"],
            activebackground=THEME["success_dark"],
            activeforeground=THEME["text"],
            relief="flat",
            cursor="hand2",
            command=self.start_connect_thread,
            padx=20,
            pady=10,
        )
        self.i18n.bind(self.connect_button, "btn_connect")
        self.connect_button.pack(side="left", padx=5)

        # --- 结果显示区域 ---
        result_frame = tk.Frame(self.root, bg=THEME["card"], padx=10, pady=10)
        result_frame.pack(fill="both", expand=True, padx=20, pady=10)

        columns = ("ssid", "signal", "type", "auth")
        self.tree = ttk.Treeview(result_frame, columns=columns, show="headings", height=15)
        for column, key in (("ssid", "col_ssid"), ("signal", "col_signal"),
                            ("type", "col_type"), ("auth", "col_auth")):
            self.i18n.bind_heading(self.tree, column, key)

        self.tree.column("ssid", width=300, anchor="w")
        self.tree.column("signal", width=100, anchor="center")
        self.tree.column("type", width=100, anchor="center")
        self.tree.column("auth", width=150, anchor="center")

        # 信号强弱颜色标注
        self.tree.tag_configure("strong", foreground=THEME["success"])
        self.tree.tag_configure("medium", foreground=THEME["warning"])
        self.tree.tag_configure("weak", foreground=THEME["danger"])

        scrollbar = ttk.Scrollbar(result_frame, orient="vertical", command=self.tree.yview)
        self.tree.configure(yscrollcommand=scrollbar.set)
        self.tree.pack(side="left", fill="both", expand=True)
        scrollbar.pack(side="right", fill="y")

        # --- 底部状态栏 ---
        self.status_var = tk.StringVar(value=self.tr("status_ready"))
        tk.Label(
            self.root,
            textvariable=self.status_var,
            bd=1,
            relief=tk.SUNKEN,
            anchor=tk.W,
            bg=THEME["bg"],
            fg=THEME["muted"],
            font=(FONT_UI, 9),
        ).pack(side=tk.BOTTOM, fill=tk.X)

    # ========== 扫描 ==========
    def start_scan_thread(self):
        if self._scanning or self._connecting:
            return
        self._scanning = True
        self.scan_button.config(state=tk.DISABLED, text=self.tr("btn_scanning"))
        self._set_status("status_scanning")
        threading.Thread(target=self.scan_networks, daemon=True).start()

    @staticmethod
    def decode_output(data: bytes) -> str:
        """按 UTF-8 / 系统 OEM 代码页依次解码命令输出，兼容中英文系统。"""
        if not data:
            return ""
        candidates = ["utf-8"]
        if sys.platform == "win32":
            try:
                oem = ctypes.windll.kernel32.GetOEMCP()
                candidates.append(f"cp{oem}")
            except Exception:
                pass
            candidates.extend(["mbcs", "gb18030"])
        for encoding in candidates:
            try:
                return data.decode(encoding)
            except (UnicodeDecodeError, LookupError):
                continue
        return data.decode("utf-8", errors="ignore")

    def scan_networks(self):
        try:
            result = subprocess.run(
                ["netsh", "wlan", "show", "networks", "mode=bssid"],
                capture_output=True,
                timeout=20,
            )
            networks = self.parse_networks(self.decode_output(result.stdout))
            ui_call(self.root, self.populate_networks, networks)
        except subprocess.TimeoutExpired:
            ui_call(self.root, self.scan_failed, "timeout (20s)")
        except Exception as exc:
            ui_call(self.root, self.scan_failed, str(exc))

    @staticmethod
    def parse_networks(output_text):
        """解析 netsh 输出，返回网络信息列表（纯数据处理，不操作界面）。"""
        networks = []
        current_network: dict[str, object] = {}

        for line in output_text.split("\n"):
            line = line.strip()
            if line.startswith("SSID"):
                if current_network:
                    networks.append(current_network)
                    current_network = {}
                match = re.search(r":\s*(.*)", line)
                if match:
                    current_network["ssid"] = match.group(1).strip()
            elif "信号" in line or "Signal" in line:
                match = re.search(r"[:\s]+(\d+)%", line)
                if match:
                    current_network["signal"] = int(match.group(1))
            elif "类型" in line or "Type" in line:
                match = re.search(r":\s*(.*)", line)
                if match:
                    current_network["type"] = match.group(1).strip()
            elif "身份验证" in line or "Authentication" in line:
                match = re.search(r":\s*(.*)", line)
                if match:
                    current_network["auth"] = match.group(1).strip()

        if current_network:
            networks.append(current_network)
        return networks

    def populate_networks(self, networks):
        """在主线程刷新扫描结果表格。"""
        if self._closing:
            return
        for item in self.tree.get_children():
            self.tree.delete(item)
        for network in networks:
            self.insert_network(network)
        self._scanning = False
        self._set_status("status_scan_done", count=len(networks))
        self.scan_button.config(state=tk.NORMAL, text=self.tr("btn_scan"))

    def scan_failed(self, error):
        """在主线程处理扫描失败。"""
        if self._closing:
            return
        self._scanning = False
        self._set_status("status_scan_error")
        messagebox.showerror(self.tr("title_error"), self.tr("msg_scan_failed", error=error))
        self.scan_button.config(state=tk.NORMAL, text=self.tr("btn_scan"))

    def insert_network(self, network):
        ssid = network.get("ssid") or self.tr("status_unknown")
        signal = int(network.get("signal", 0) or 0)
        net_type = network.get("type") or self.tr("status_unknown")
        auth = network.get("auth") or self.tr("status_unknown")

        if signal >= 70:
            tag = "strong"
        elif signal >= 40:
            tag = "medium"
        else:
            tag = "weak"

        self.tree.insert("", "end", values=(ssid, f"{signal}%", net_type, auth), tags=(tag,))

    # ========== 连接 ==========
    def start_connect_thread(self):
        if self._connecting:
            return
        selected_item = self.tree.selection()
        if not selected_item:
            messagebox.showwarning(self.tr("title_warning"), self.tr("msg_select_network"))
            return

        ssid = self.tree.item(selected_item[0], "values")[0]
        password = self.password_entry.get()
        if not password:
            messagebox.showwarning(self.tr("title_warning"), self.tr("msg_enter_password"))
            return

        self._connecting = True
        self.connect_button.config(state=tk.DISABLED, text=self.tr("btn_connecting"))
        self._set_status("status_connecting", ssid=ssid)
        threading.Thread(
            target=self.connect_network,
            args=(ssid, password),
            daemon=True,
        ).start()

    @staticmethod
    def build_profile(ssid, password):
        """生成 WiFi 连接配置文件内容（特殊字符自动转义）。"""
        safe_ssid = escape(ssid)
        safe_password = escape(password)
        return f"""<?xml version="1.0"?>
<WLANProfile xmlns="http://www.microsoft.com/networking/WLAN/profile/v1">
    <name>{safe_ssid}</name>
    <SSIDConfig>
        <SSID>
            <name>{safe_ssid}</name>
        </SSID>
    </SSIDConfig>
    <connectionType>ESS</connectionType>
    <connectionMode>auto</connectionMode>
    <MSM>
        <security>
            <authEncryption>
                <authentication>WPA2PSK</authentication>
                <encryption>AES</encryption>
                <useOneX>false</useOneX>
            </authEncryption>
            <sharedKey>
                <keyType>passPhrase</keyType>
                <protected>false</protected>
                <keyMaterial>{safe_password}</keyMaterial>
            </sharedKey>
        </security>
    </MSM>
</WLANProfile>"""

    @staticmethod
    def safe_file_name(ssid):
        """生成合法的临时文件名，避免 SSID 中的特殊字符破坏路径。"""
        name = re.sub(r'[\\/:*?"<>|\s]+', "_", ssid).strip("_")
        return name or "wifi"

    def connect_network(self, ssid, password):
        profile_path = os.path.join(
            tempfile.gettempdir(),
            f"xiaosi_wifi_{self.safe_file_name(ssid)}.xml",
        )
        try:
            with open(profile_path, "w", encoding="utf-8") as f:
                f.write(self.build_profile(ssid, password))

            subprocess.run(
                ["netsh", "wlan", "add", "profile", f"filename={profile_path}"],
                capture_output=True,
                timeout=20,
            )
            result = subprocess.run(
                ["netsh", "wlan", "connect", f"name={ssid}"],
                capture_output=True,
                timeout=20,
            )
            stdout = self.decode_output(result.stdout)
            stderr = self.decode_output(result.stderr)
            if result.returncode == 0 and ("成功" in stdout or "successfully" in stdout.lower()):
                ui_call(self.root, self.connect_done, ssid, None)
            else:
                detail = stderr.strip() or stdout.strip() or f"exit code {result.returncode}"
                ui_call(self.root, self.connect_done, ssid, detail)
        except Exception as exc:
            ui_call(self.root, self.connect_done, ssid, str(exc))
        finally:
            try:
                if os.path.exists(profile_path):
                    os.remove(profile_path)
            except OSError:
                pass

    def connect_done(self, ssid, error):
        """在主线程处理连接结果。"""
        if self._closing:
            return
        self._connecting = False
        self.connect_button.config(state=tk.NORMAL, text=self.tr("btn_connect"))
        self.password_entry.delete(0, tk.END)

        if error is None:
            self._set_status("status_connect_ok", ssid=ssid)
            messagebox.showinfo(self.tr("title_success"), self.tr("msg_connected", ssid=ssid))
        else:
            self._set_status("status_connect_fail", ssid=ssid)
            messagebox.showerror(
                self.tr("title_error"),
                self.tr("msg_connect_failed", ssid=ssid, error=error),
            )

    def on_closing(self):
        if messagebox.askokcancel(
            self.tr("title_exit"),
            self.tr("confirm_exit_msg", app=self.tr("app_title")),
        ):
            self._closing = True
            self.root.destroy()


if __name__ == "__main__":
    enable_dpi_awareness()
    root = tk.Tk()
    app = WiFiScannerPro(root)
    root.mainloop()
