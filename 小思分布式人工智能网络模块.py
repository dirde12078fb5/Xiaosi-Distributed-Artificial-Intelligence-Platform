"""小思分布式人工智能网络模块 —— WiFi 扫描与联网工具。

功能概览：
    * 扫描附近无线网络，展示信号强度、网络类型与加密方式
    * 信号强弱以颜色标注（绿 / 黄 / 红）
    * 一键连接指定 WiFi（自动生成并清理系统配置文件）

支持中文 / 英文系统输出解析，扫描与连接均在后台线程执行，界面不卡顿。
"""

import tkinter as tk
from tkinter import ttk, messagebox
import subprocess
import threading
import re
import os
import tempfile
from xml.sax.saxutils import escape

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
    "warning": "#e0a800",       # 警告黄
    "danger": "#dc3545",        # 危险红
    "danger_dark": "#a71d2a",
}

APP_TITLE = "Xiao Si Artificial Intelligence WiFi Scanner"
APP_SUBTITLE = "快速扫描并分析附近的无线网络信号"


class WiFiScannerPro:
    def __init__(self, root):
        self.root = root
        self.root.title(APP_TITLE)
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

        # 初始化UI组件
        self.create_widgets()

        # 绑定窗口关闭事件
        self.root.protocol("WM_DELETE_WINDOW", self.on_closing)

    def create_widgets(self):
        # --- 顶部标题栏 ---
        header_frame = tk.Frame(self.root, bg=THEME["primary"], pady=18)
        header_frame.pack(fill="x")

        title_label = tk.Label(
            header_frame,
            text=APP_TITLE,
            font=("Microsoft YaHei UI", 22, "bold"),
            bg=THEME["primary"],
            fg="white"
        )
        title_label.pack()

        subtitle_label = tk.Label(
            header_frame,
            text=APP_SUBTITLE,
            font=("Microsoft YaHei UI", 10),
            bg=THEME["primary"],
            fg="#cce0ff"
        )
        subtitle_label.pack(pady=4)

        # --- 控制区域 ---
        control_frame = tk.Frame(self.root, bg=THEME["bg"], pady=10)
        control_frame.pack(fill="x", padx=20)

        self.scan_button = tk.Button(
            control_frame,
            text="开始扫描",
            font=("Microsoft YaHei UI", 12, "bold"),
            bg=THEME["primary"],
            fg="white",
            activebackground=THEME["primary_dark"],
            activeforeground="white",
            relief="flat",
            cursor="hand2",
            command=self.start_scan_thread,
            padx=20,
            pady=10
        )
        self.scan_button.pack(side="left", padx=5)

        # --- 连接控制区域 ---
        connect_frame = tk.Frame(self.root, bg=THEME["bg"], pady=10)
        connect_frame.pack(fill="x", padx=20)

        tk.Label(
            connect_frame,
            text="密码:",
            font=("Microsoft YaHei UI", 10),
            bg=THEME["bg"],
            fg=THEME["text"]
        ).pack(side="left", padx=5)

        self.password_entry = tk.Entry(
            connect_frame,
            font=("Microsoft YaHei UI", 10),
            show="*",
            width=20
        )
        self.password_entry.pack(side="left", padx=5)

        self.connect_button = tk.Button(
            connect_frame,
            text="连接网络",
            font=("Microsoft YaHei UI", 12, "bold"),
            bg=THEME["success"],
            fg="white",
            activebackground=THEME["success_dark"],
            activeforeground="white",
            relief="flat",
            cursor="hand2",
            command=self.start_connect_thread,
            padx=20,
            pady=10
        )
        self.connect_button.pack(side="left", padx=5)

        # --- 结果显示区域 ---
        result_frame = tk.Frame(self.root, bg=THEME["card"], padx=10, pady=10)
        result_frame.pack(fill="both", expand=True, padx=20, pady=10)

        # 使用 Treeview 显示表格数据
        columns = ("ssid", "signal", "type", "auth")
        self.tree = ttk.Treeview(result_frame, columns=columns, show="headings", height=15)

        # 定义列标题
        self.tree.heading("ssid", text="网络名称 (SSID)")
        self.tree.heading("signal", text="信号强度")
        self.tree.heading("type", text="网络类型")
        self.tree.heading("auth", text="加密方式")

        # 设置列宽和对齐
        self.tree.column("ssid", width=300, anchor="w")
        self.tree.column("signal", width=100, anchor="center")
        self.tree.column("type", width=100, anchor="center")
        self.tree.column("auth", width=150, anchor="center")

        # 信号强弱颜色标注
        self.tree.tag_configure("strong", foreground=THEME["success"])
        self.tree.tag_configure("medium", foreground=THEME["warning"])
        self.tree.tag_configure("weak", foreground=THEME["danger"])

        # 添加滚动条
        scrollbar = ttk.Scrollbar(result_frame, orient="vertical", command=self.tree.yview)
        self.tree.configure(yscrollcommand=scrollbar.set)

        self.tree.pack(side="left", fill="both", expand=True)
        scrollbar.pack(side="right", fill="y")

        # --- 底部状态栏 ---
        self.status_var = tk.StringVar()
        self.status_var.set("就绪")
        status_bar = tk.Label(
            self.root,
            textvariable=self.status_var,
            bd=1,
            relief=tk.SUNKEN,
            anchor=tk.W,
            bg=THEME["bg"],
            fg=THEME["muted"],
            font=("Microsoft YaHei UI", 9)
        )
        status_bar.pack(side=tk.BOTTOM, fill=tk.X)

    # ========== 扫描 ==========
    def start_scan_thread(self):
        # 防止重复点击
        self.scan_button.config(state=tk.DISABLED, text="扫描中...")
        self.status_var.set("正在扫描附近的 WiFi 网络，请稍候...")

        # 使用线程避免界面卡顿
        threading.Thread(target=self.scan_networks, daemon=True).start()

    def scan_networks(self):
        try:
            # 执行系统命令，使用UTF-8编码并忽略错误
            result = subprocess.run(
                ['netsh', 'wlan', 'show', 'networks', 'mode=bssid'],
                capture_output=True,
                text=True,
                encoding='utf-8',
                errors='ignore'  # 忽略编码错误
            )

            networks = self.parse_networks(result.stdout)
            # 回到主线程刷新表格
            self.root.after(0, self.populate_networks, networks)

        except Exception as e:
            self.root.after(0, self.scan_failed, str(e))

    @staticmethod
    def parse_networks(output_text):
        """解析 netsh 输出，返回网络信息列表（纯数据处理，不操作界面）。"""
        networks = []
        current_network = {}

        for line in output_text.split('\n'):
            line = line.strip()
            if line.startswith("SSID"):
                # 如果之前有数据，先保存
                if current_network:
                    networks.append(current_network)
                    current_network = {}
                match = re.search(r':\s*(.*)', line)
                if match:
                    current_network['ssid'] = match.group(1).strip()
            elif "信号" in line or "Signal" in line:
                match = re.search(r'[:\s]+(\d+)%', line)
                if match:
                    current_network['signal'] = int(match.group(1))
            elif "类型" in line or "Type" in line:
                match = re.search(r':\s*(.*)', line)
                if match:
                    current_network['type'] = match.group(1).strip()
            elif "身份验证" in line or "Authentication" in line:
                match = re.search(r':\s*(.*)', line)
                if match:
                    current_network['auth'] = match.group(1).strip()

        # 保存最后一个网络
        if current_network:
            networks.append(current_network)
        return networks

    def populate_networks(self, networks):
        """在主线程刷新扫描结果表格。"""
        for item in self.tree.get_children():
            self.tree.delete(item)
        for network in networks:
            self.insert_network(network)
        self.status_var.set(f"扫描完成，共发现 {len(networks)} 个网络")
        self.scan_button.config(state=tk.NORMAL, text="开始扫描")

    def scan_failed(self, error):
        """在主线程处理扫描失败。"""
        self.status_var.set("扫描过程中发生错误")
        messagebox.showerror("错误", f"无法完成扫描: {error}")
        self.scan_button.config(state=tk.NORMAL, text="开始扫描")

    def insert_network(self, network):
        ssid = network.get('ssid', '未知')
        signal = network.get('signal', 0)
        net_type = network.get('type', '未知')
        auth = network.get('auth', '未知')

        # 根据信号强度选择颜色标签
        if signal >= 70:
            tag = "strong"
        elif signal >= 40:
            tag = "medium"
        else:
            tag = "weak"

        self.tree.insert("", "end", values=(ssid, f"{signal}%", net_type, auth), tags=(tag,))

    # ========== 连接 ==========
    def start_connect_thread(self):
        # 获取选中的网络
        selected_item = self.tree.selection()
        if not selected_item:
            messagebox.showwarning("警告", "请先选择一个网络")
            return

        # 获取网络SSID
        ssid = self.tree.item(selected_item[0], "values")[0]
        password = self.password_entry.get()

        if not password:
            messagebox.showwarning("警告", "请输入密码")
            return

        # 禁用按钮
        self.connect_button.config(state=tk.DISABLED, text="连接中...")
        self.status_var.set(f"正在连接到 {ssid}...")

        # 使用线程避免界面卡顿
        threading.Thread(
            target=self.connect_network,
            args=(ssid, password),
            daemon=True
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
        try:
            # 创建配置文件
            profile = self.build_profile(ssid, password)

            # 保存配置文件到临时目录
            profile_path = os.path.join(
                tempfile.gettempdir(),
                f"xiaosi_wifi_{self.safe_file_name(ssid)}.xml"
            )
            with open(profile_path, 'w', encoding='utf-8') as f:
                f.write(profile)

            # 添加配置文件
            subprocess.run(
                ['netsh', 'wlan', 'add', 'profile', f'filename={profile_path}'],
                capture_output=True,
                text=True,
                encoding='utf-8',
                errors='ignore'
            )

            # 连接网络
            result = subprocess.run(
                ['netsh', 'wlan', 'connect', f'name={ssid}'],
                capture_output=True,
                text=True,
                encoding='utf-8',
                errors='ignore'
            )

            # 删除临时配置文件
            if os.path.exists(profile_path):
                os.remove(profile_path)

            if "成功" in result.stdout or "successfully" in result.stdout.lower():
                self.root.after(0, self.connect_done, ssid, None)
            else:
                self.root.after(0, self.connect_done, ssid,
                                result.stderr or result.stdout or "未知错误")

        except Exception as e:
            self.root.after(0, self.connect_done, ssid, str(e))

    def connect_done(self, ssid, error):
        """在主线程处理连接结果。"""
        # 恢复按钮状态
        self.connect_button.config(state=tk.NORMAL, text="连接网络")
        self.password_entry.delete(0, tk.END)

        if error is None:
            self.status_var.set(f"成功连接到 {ssid}")
            messagebox.showinfo("成功", f"已成功连接到 {ssid}")
        else:
            self.status_var.set(f"连接到 {ssid} 失败")
            messagebox.showerror("错误", f"无法连接到 {ssid}\n{error}")

    def on_closing(self):
        if messagebox.askokcancel("退出", f"确定要退出 {APP_TITLE} 吗？"):
            self.root.destroy()


if __name__ == "__main__":
    root = tk.Tk()
    app = WiFiScannerPro(root)
    root.mainloop()
