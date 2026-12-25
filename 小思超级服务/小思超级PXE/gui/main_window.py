#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
小思超级PXE GUI主窗口 - 美化版
包含网卡选择功能和现代化界面设计，支持中文 / English 实时切换。
"""

import argparse
import ctypes
import json
import logging
import os
import queue
import sys
import threading
import tkinter as tk
from pathlib import Path
from tkinter import messagebox, scrolledtext, ttk

from pxe import BootManager
from pxe_server import SuperPXE
from utils import check_admin_privileges, get_local_ip, get_network_interfaces

try:
    from .i18n import I18n
except ImportError:  # 作为脚本直接运行时
    from i18n import I18n

BASE_DIR = Path(__file__).resolve().parent.parent
CONFIG_PATH = BASE_DIR / "config.json"
EXAMPLE_CONFIG_PATH = BASE_DIR / "config.example.json"


def _enable_dpi_awareness():
    if not sys.platform.startswith("win"):
        return
    try:
        try:
            ctypes.windll.shcore.SetProcessDpiAwareness(1)
        except Exception:
            ctypes.windll.user32.SetProcessDPIAware()
    except Exception:
        pass


class ModernGUI:
    """现代化GUI设计"""
    COLORS = {
        'primary': '#0067C0',
        'primary_dark': '#005A9E',
        'success': '#107C10',
        'warning': '#9D5D00',
        'danger': '#C42B1C',
        'dark': '#1B1B1B',
        'light': '#F3F3F3',
        'white': '#FFFFFF',
        'gray': '#5D5D5D',
        'bg_color': '#F3F3F3',
        'card_color': '#FFFFFF',
        'border': '#E5E5E5',
    }

    FONTS = {
        'title': ('Microsoft YaHei UI', 20, 'bold'),
        'heading': ('Microsoft YaHei UI', 14, 'bold'),
        'body': ('Microsoft YaHei UI', 10),
        'small': ('Microsoft YaHei UI', 9),
    }


class TextHandler(logging.Handler):
    """线程安全的日志处理器：后台线程写队列，主线程定时刷新界面。"""

    def __init__(self, text_widget, root):
        super().__init__()
        self.text_widget = text_widget
        self._root = root
        self._queue = queue.Queue()
        self._closed = False
        self._schedule()

    def emit(self, record):
        try:
            self._queue.put(self.format(record))
        except Exception:
            self.handleError(record)

    def _schedule(self):
        if self._closed:
            return
        try:
            self._root.after(100, self._drain)
        except tk.TclError:
            self._closed = True

    def _drain(self):
        if self._closed:
            return
        lines = []
        try:
            while True:
                lines.append(self._queue.get_nowait())
        except queue.Empty:
            pass
        if lines:
            try:
                self.text_widget.config(state=tk.NORMAL)
                self.text_widget.insert(tk.END, "\n".join(lines) + "\n")
                self.text_widget.see(tk.END)
                self.text_widget.config(state=tk.DISABLED)
            except tk.TclError:
                self._closed = True
                return
        self._schedule()

    def close(self):
        self._closed = True
        super().close()


class MainWindow:
    def __init__(self, root, i18n=None):
        _enable_dpi_awareness()
        self.root = root
        self.i18n = i18n or I18n()
        self.root.title(self.tr("app_title"))
        self.root.geometry("1100x750")
        self.root.minsize(1000, 700)

        self.pxe = None
        self.pxe_thread = None
        self.running = False
        self._closing = False
        self._server_stop_event = threading.Event()
        self.boot_manager = BootManager()
        self._local_ip = get_local_ip()
        self._server_status_key = "status_not_running"
        self._last_service_config = {}
        self._last_service_running = False
        self._log_handler = None

        self._setup_style()
        self._setup_ui()
        self._setup_logging()
        self._load_config()
        self._refresh_interfaces()
        self.i18n.on_change(self._on_lang_changed)
        self.root.protocol("WM_DELETE_WINDOW", self._on_close)

    # ---------- 翻译辅助 ----------
    def tr(self, key, **params):
        return self.i18n.t(key, **params)

    def _t(self, widget, key, option="text", **params):
        return self.i18n.bind(widget, key, option=option, **params)

    def _on_lang_changed(self):
        try:
            self.root.title(self.tr("app_title"))
            self.ip_label.config(text=self.tr("server_ip", ip=self._local_ip))
            self.lang_button.config(text=self.tr("lang_switch"))
            self._apply_server_status()
            self._update_service_labels(self._last_service_config, self._last_service_running)
        except tk.TclError:
            pass

    def _apply_server_status(self):
        color = (ModernGUI.COLORS['success'] if self._server_status_key == "status_running"
                 else ModernGUI.COLORS['gray'])
        try:
            self.status_label.config(text=self.tr(self._server_status_key), fg=color)
        except tk.TclError:
            pass

    def _set_server_status(self, key):
        self._server_status_key = key
        self._apply_server_status()

    def _setup_style(self):
        """设置 Windows 11 Fluent 控件、颜色和圆润间距。"""
        style = ttk.Style(self.root)
        preferred = 'vista' if sys.platform.startswith('win') else 'clam'
        if preferred in style.theme_names():
            style.theme_use(preferred)
        elif 'clam' in style.theme_names():
            style.theme_use('clam')

        style.configure('TFrame', background=ModernGUI.COLORS['card_color'])
        style.configure('TLabel', background=ModernGUI.COLORS['card_color'],
                        foreground=ModernGUI.COLORS['dark'])
        style.configure('TButton', font=ModernGUI.FONTS['body'], padding=(12, 7),
                        foreground=ModernGUI.COLORS['dark'],
                        background=ModernGUI.COLORS['card_color'])
        style.map('TButton', background=[('pressed', '#E5E5E5'),
                                         ('active', '#F5F5F5')])

        style.configure('Title.TLabel',
                        font=ModernGUI.FONTS['title'],
                        foreground=ModernGUI.COLORS['dark'])

        style.configure('Heading.TLabel',
                        font=ModernGUI.FONTS['heading'],
                        foreground=ModernGUI.COLORS['dark'])

        style.configure('Card.TFrame', background=ModernGUI.COLORS['card_color'])

        style.configure('Success.TButton',
                        font=ModernGUI.FONTS['body'],
                        foreground=ModernGUI.COLORS['white'],
                        background=ModernGUI.COLORS['success'], padding=(14, 8))
        style.map('Success.TButton', background=[('pressed', '#0B6A0B'),
                                                 ('active', '#168A16')])

        style.configure('Danger.TButton',
                        font=ModernGUI.FONTS['body'],
                        foreground=ModernGUI.COLORS['white'],
                        background=ModernGUI.COLORS['danger'], padding=(14, 8))
        style.map('Danger.TButton', background=[('pressed', '#A42618'),
                                                ('active', '#D23A2A')])

        style.configure('Info.TButton',
                        font=ModernGUI.FONTS['body'],
                        foreground=ModernGUI.COLORS['white'],
                        background=ModernGUI.COLORS['primary'], padding=(14, 8))
        style.map('Info.TButton', background=[('pressed', ModernGUI.COLORS['primary_dark']),
                                              ('active', '#0874CF')])
        style.configure('Secondary.TButton', font=ModernGUI.FONTS['body'],
                        foreground=ModernGUI.COLORS['dark'],
                        background=ModernGUI.COLORS['light'], padding=(14, 8))
        style.configure('Language.TButton', font=ModernGUI.FONTS['small'],
                        foreground=ModernGUI.COLORS['primary'],
                        background=ModernGUI.COLORS['white'], padding=(10, 5))
        style.configure('Treeview', background=ModernGUI.COLORS['white'],
                        fieldbackground=ModernGUI.COLORS['white'],
                        foreground=ModernGUI.COLORS['dark'], rowheight=30)
        style.configure('Treeview.Heading', background=ModernGUI.COLORS['light'],
                        foreground=ModernGUI.COLORS['dark'])
        style.map('Treeview', background=[('selected', ModernGUI.COLORS['primary'])],
                  foreground=[('selected', ModernGUI.COLORS['white'])])

    def _setup_ui(self):
        """设置UI"""
        self.root.configure(bg=ModernGUI.COLORS['bg_color'])

        main_frame = tk.Frame(self.root, bg=ModernGUI.COLORS['bg_color'])
        main_frame.pack(fill=tk.BOTH, expand=True, padx=20, pady=20)

        self._create_header(main_frame)
        self._create_control_panel(main_frame)
        self._create_notebook(main_frame)
        self._create_log_panel(main_frame)

    def _create_header(self, parent):
        """创建头部"""
        header_frame = tk.Frame(parent, bg=ModernGUI.COLORS['bg_color'], height=84)
        header_frame.pack(fill=tk.X, pady=(0, 15))

        title_label = tk.Label(
            header_frame,
            font=ModernGUI.FONTS['title'],
            fg=ModernGUI.COLORS['dark'],
            bg=ModernGUI.COLORS['bg_color'],
            pady=15
        )
        self._t(title_label, "app_title")
        title_label.pack()

        self.ip_label = tk.Label(
            header_frame,
            text=self.tr("server_ip", ip=self._local_ip),
            font=ModernGUI.FONTS['body'],
            fg=ModernGUI.COLORS['gray'],
            bg=ModernGUI.COLORS['bg_color']
        )
        self.ip_label.pack(pady=(0, 10))

        self.lang_button = ttk.Button(
            header_frame,
            text=self.tr("lang_switch"),
            command=self.i18n.toggle,
            style='Language.TButton',
        )
        self.lang_button.place(relx=1.0, x=-15, y=15, anchor='ne')

    def _create_control_panel(self, parent):
        """创建控制面板"""
        control_frame = tk.Frame(
            parent, bg=ModernGUI.COLORS['card_color'], relief=tk.FLAT,
            highlightthickness=1, highlightbackground=ModernGUI.COLORS['border'],
        )
        control_frame.pack(fill=tk.X, pady=(0, 15))

        inner_frame = tk.Frame(control_frame, bg=ModernGUI.COLORS['card_color'], padx=15, pady=15)
        inner_frame.pack(fill=tk.X)

        self._t(tk.Label(inner_frame, font=ModernGUI.FONTS['heading'],
                         bg=ModernGUI.COLORS['card_color'],
                         fg=ModernGUI.COLORS['dark']), "section_control").grid(
            row=0, column=0, columnspan=3, sticky=tk.W, pady=(0, 10))

        self.start_button = ttk.Button(
            inner_frame,
            command=self._start_server,
            style='Success.TButton',
        )
        self._t(self.start_button, "btn_start")
        self.start_button.grid(row=1, column=0, padx=(0, 10), sticky=tk.W)

        self.stop_button = ttk.Button(
            inner_frame,
            command=self._stop_server,
            style='Danger.TButton',
            state=tk.DISABLED,
        )
        self._t(self.stop_button, "btn_stop")
        self.stop_button.grid(row=1, column=1, padx=(0, 10), sticky=tk.W)

        self.status_label = tk.Label(
            inner_frame,
            text=self.tr("status_not_running"),
            font=ModernGUI.FONTS['body'],
            bg=ModernGUI.COLORS['card_color'],
            fg=ModernGUI.COLORS['gray']
        )
        self.status_label.grid(row=1, column=2, sticky=tk.W)

    def _create_notebook(self, parent):
        """创建标签页"""
        notebook_frame = tk.Frame(
            parent, bg=ModernGUI.COLORS['card_color'], relief=tk.FLAT,
            highlightthickness=1, highlightbackground=ModernGUI.COLORS['border'],
        )
        notebook_frame.pack(fill=tk.BOTH, expand=True, pady=(0, 15))

        self.notebook = ttk.Notebook(notebook_frame)
        self.notebook.pack(fill=tk.BOTH, expand=True, padx=10, pady=10)

        self._create_network_tab()
        self._create_server_tab()
        self._create_boot_tab()
        self._create_about_tab()

    def _create_network_tab(self):
        """创建网络配置标签页"""
        network_frame = ttk.Frame(self.notebook, padding=15)
        self.notebook.add(network_frame, text="")
        self.i18n.bind_tab(self.notebook, network_frame, "tab_network")

        self._t(ttk.Label(network_frame, font=ModernGUI.FONTS['heading']),
                "label_select_nic").grid(row=0, column=0, columnspan=2, sticky=tk.W, pady=(0, 10))

        self._t(ttk.Label(network_frame, font=ModernGUI.FONTS['body']), "label_nic").grid(
            row=1, column=0, sticky=tk.W, pady=5)

        self.interface_var = tk.StringVar()
        self.interface_combo = ttk.Combobox(
            network_frame,
            textvariable=self.interface_var,
            state='readonly',
            width=50
        )
        self.interface_combo.grid(row=1, column=1, sticky=(tk.W, tk.E), pady=5, padx=(10, 0))

        self._t(ttk.Button(network_frame, command=self._refresh_interfaces,
                           style='Info.TButton'),
                "btn_refresh_nics").grid(row=2, column=0, columnspan=2, sticky=tk.W, pady=(5, 20))

        separator = ttk.Separator(network_frame, orient='horizontal')
        separator.grid(row=3, column=0, columnspan=2, sticky=(tk.W, tk.E), pady=(0, 15))

        self._t(ttk.Label(network_frame, font=ModernGUI.FONTS['heading']), "section_dhcp").grid(
            row=4, column=0, columnspan=2, sticky=tk.W, pady=(0, 10))

        self.dhcp_enabled = tk.BooleanVar(value=True)
        self._t(ttk.Checkbutton(network_frame, variable=self.dhcp_enabled), "chk_dhcp").grid(
            row=5, column=0, columnspan=2, sticky=tk.W, pady=2)

        self._t(ttk.Label(network_frame, font=ModernGUI.FONTS['body']), "label_server_ip").grid(
            row=6, column=0, sticky=tk.W, pady=5)
        self.server_ip_entry = ttk.Entry(network_frame, width=40)
        self.server_ip_entry.grid(row=6, column=1, sticky=(tk.W, tk.E), pady=5, padx=(10, 0))

        self._t(ttk.Label(network_frame, font=ModernGUI.FONTS['body']), "label_dhcp_start").grid(
            row=7, column=0, sticky=tk.W, pady=5)
        self.dhcp_start_ip = ttk.Entry(network_frame, width=40)
        self.dhcp_start_ip.grid(row=7, column=1, sticky=(tk.W, tk.E), pady=5, padx=(10, 0))

        self._t(ttk.Label(network_frame, font=ModernGUI.FONTS['body']), "label_dhcp_end").grid(
            row=8, column=0, sticky=tk.W, pady=5)
        self.dhcp_end_ip = ttk.Entry(network_frame, width=40)
        self.dhcp_end_ip.grid(row=8, column=1, sticky=(tk.W, tk.E), pady=5, padx=(10, 0))

        self._t(ttk.Label(network_frame, font=ModernGUI.FONTS['body']), "label_subnet").grid(
            row=9, column=0, sticky=tk.W, pady=5)
        self.subnet_mask = ttk.Entry(network_frame, width=40)
        self.subnet_mask.grid(row=9, column=1, sticky=(tk.W, tk.E), pady=5, padx=(10, 0))

        self._t(ttk.Label(network_frame, font=ModernGUI.FONTS['body']), "label_gateway").grid(
            row=10, column=0, sticky=tk.W, pady=5)
        self.gateway_entry = ttk.Entry(network_frame, width=40)
        self.gateway_entry.grid(row=10, column=1, sticky=(tk.W, tk.E), pady=5, padx=(10, 0))

        separator2 = ttk.Separator(network_frame, orient='horizontal')
        separator2.grid(row=11, column=0, columnspan=2, sticky=(tk.W, tk.E), pady=15)

        self._t(ttk.Label(network_frame, font=ModernGUI.FONTS['heading']),
                "section_tftp_http").grid(row=12, column=0, columnspan=2, sticky=tk.W, pady=(0, 10))

        self.tftp_enabled = tk.BooleanVar(value=True)
        self._t(ttk.Checkbutton(network_frame, variable=self.tftp_enabled), "chk_tftp").grid(
            row=13, column=0, sticky=tk.W, pady=2)

        self.http_enabled = tk.BooleanVar(value=True)
        self._t(ttk.Checkbutton(network_frame, variable=self.http_enabled), "chk_http").grid(
            row=13, column=1, sticky=tk.W, pady=2)

        self._t(ttk.Label(network_frame, font=ModernGUI.FONTS['body']), "label_http_port").grid(
            row=14, column=0, sticky=tk.W, pady=5)
        self.http_port = ttk.Entry(network_frame, width=40)
        self.http_port.grid(row=14, column=1, sticky=(tk.W, tk.E), pady=5, padx=(10, 0))

        button_frame = tk.Frame(network_frame, bg=ModernGUI.COLORS['bg_color'])
        button_frame.grid(row=15, column=0, columnspan=2, sticky=tk.E, pady=(20, 0))

        self._t(ttk.Button(
            button_frame,
            command=lambda: self._save_config(notify=True),
            style='Info.TButton',
        ), "btn_save_config").pack(side=tk.LEFT, padx=(0, 10))

        self._t(ttk.Button(
            button_frame,
            command=self._load_config,
            style='Secondary.TButton',
        ), "btn_reload_config").pack(side=tk.LEFT)

        network_frame.columnconfigure(1, weight=1)

    def _create_server_tab(self):
        """创建服务器状态标签页"""
        server_frame = ttk.Frame(self.notebook, padding=15)
        self.notebook.add(server_frame, text="")
        self.i18n.bind_tab(self.notebook, server_frame, "tab_server")

        self._t(ttk.Label(server_frame, font=ModernGUI.FONTS['heading']),
                "section_service_status").grid(row=0, column=0, columnspan=2, sticky=tk.W, pady=(0, 15))

        services = [
            ("svc_dhcp", "dhcp"),
            ("svc_tftp", "tftp"),
            ("svc_http", "http"),
        ]

        self.service_labels = {}
        self.service_indicators = {}

        for i, (name_key, key) in enumerate(services):
            row = i + 1
            indicator = tk.Label(
                server_frame,
                text="⚪",
                font=('Arial', 16),
                bg=ModernGUI.COLORS['bg_color']
            )
            indicator.grid(row=row, column=0, sticky=tk.W, padx=(0, 10), pady=5)
            self.service_indicators[key] = indicator

            self._t(ttk.Label(server_frame, font=ModernGUI.FONTS['body']), name_key).grid(
                row=row, column=1, sticky=tk.W, pady=5)

            status_label = tk.Label(
                server_frame,
                text=self.tr("status_disabled"),
                font=ModernGUI.FONTS['body'],
                fg=ModernGUI.COLORS['gray']
            )
            status_label.grid(row=row, column=2, sticky=tk.W, padx=(20, 0), pady=5)
            self.service_labels[key] = status_label

        separator = ttk.Separator(server_frame, orient='horizontal')
        separator.grid(row=4, column=0, columnspan=3, sticky=(tk.W, tk.E), pady=20)

        self._t(ttk.Label(server_frame, font=ModernGUI.FONTS['heading']), "section_stats").grid(
            row=5, column=0, columnspan=3, sticky=tk.W, pady=(0, 10))

        self._t(tk.Label(
            server_frame,
            font=ModernGUI.FONTS['body'],
            justify=tk.LEFT
        ), "stats_text").grid(row=6, column=0, columnspan=3, sticky=tk.W)

    def _create_boot_tab(self):
        """创建启动菜单标签页"""
        boot_frame = ttk.Frame(self.notebook, padding=15)
        self.notebook.add(boot_frame, text="")
        self.i18n.bind_tab(self.notebook, boot_frame, "tab_boot")

        self._t(ttk.Label(boot_frame, font=ModernGUI.FONTS['heading']),
                "section_boot_menu").grid(row=0, column=0, columnspan=3, sticky=tk.W, pady=(0, 10))

        self._t(ttk.Label(boot_frame, font=ModernGUI.FONTS['body']), "label_current_menu").grid(
            row=1, column=0, sticky=tk.W, pady=5)

        self.menu_var = tk.StringVar()
        self.menu_combo = ttk.Combobox(boot_frame, textvariable=self.menu_var, state='readonly', width=30)
        self.menu_combo.grid(row=1, column=1, sticky=(tk.W, tk.E), pady=5, padx=(10, 5))
        self.menu_combo.bind('<<ComboboxSelected>>', self._on_menu_changed)

        self._t(ttk.Button(
            boot_frame,
            command=self._refresh_menus,
            style='Secondary.TButton',
        ), "btn_refresh").grid(row=1, column=2, sticky=tk.W, pady=5)

        self._t(ttk.Label(boot_frame, font=ModernGUI.FONTS['body']), "label_boot_list").grid(
            row=2, column=0, columnspan=3, sticky=tk.W, pady=(10, 5))

        list_frame = tk.Frame(
            boot_frame, bg=ModernGUI.COLORS['white'], relief=tk.FLAT,
            highlightthickness=1, highlightbackground=ModernGUI.COLORS['border'],
        )
        list_frame.grid(row=3, column=0, columnspan=3, sticky=(tk.W, tk.E, tk.N, tk.S), pady=5)

        columns = ("name", "type")
        self.boot_tree = ttk.Treeview(list_frame, columns=columns, show="headings", height=8)
        self.i18n.bind_heading(self.boot_tree, "name", "col_name")
        self.i18n.bind_heading(self.boot_tree, "type", "col_type")
        self.boot_tree.column("name", width=350)
        self.boot_tree.column("type", width=150)
        self.boot_tree.pack(side=tk.LEFT, fill=tk.BOTH, expand=True)

        scrollbar = ttk.Scrollbar(list_frame, orient=tk.VERTICAL, command=self.boot_tree.yview)
        scrollbar.pack(side=tk.RIGHT, fill=tk.Y)
        self.boot_tree.configure(yscrollcommand=scrollbar.set)

        button_frame = tk.Frame(boot_frame, bg=ModernGUI.COLORS['bg_color'])
        button_frame.grid(row=4, column=0, columnspan=3, sticky=tk.E, pady=(10, 0))

        self._t(ttk.Button(
            button_frame,
            command=self._add_boot_entry,
            style='Success.TButton',
        ), "btn_add_boot").pack(side=tk.LEFT, padx=(0, 10))

        self._t(ttk.Button(
            button_frame,
            command=self._remove_boot_entry,
            style='Danger.TButton',
        ), "btn_remove_boot").pack(side=tk.LEFT)

        boot_frame.columnconfigure(1, weight=1)
        boot_frame.rowconfigure(3, weight=1)

    def _create_about_tab(self):
        """创建关于标签页"""
        about_frame = ttk.Frame(self.notebook, padding=20)
        self.notebook.add(about_frame, text="")
        self.i18n.bind_tab(self.notebook, about_frame, "tab_about")

        about_label = ttk.Label(about_frame, font=ModernGUI.FONTS['body'], justify=tk.LEFT)
        self._t(about_label, "about_text")
        about_label.pack(anchor=tk.W)

    def _create_log_panel(self, parent):
        """创建日志面板"""
        log_frame = tk.Frame(
            parent, bg=ModernGUI.COLORS['card_color'], relief=tk.FLAT,
            highlightthickness=1, highlightbackground=ModernGUI.COLORS['border'],
        )
        log_frame.pack(fill=tk.X, pady=(0, 0))

        self._t(tk.Label(
            log_frame,
            font=ModernGUI.FONTS['heading'],
            bg=ModernGUI.COLORS['card_color'],
            fg=ModernGUI.COLORS['dark'],
            anchor=tk.W
        ), "section_log").pack(fill=tk.X, padx=15, pady=(10, 5))

        self.log_text = scrolledtext.ScrolledText(
            log_frame,
            state=tk.DISABLED,
            height=8,
            font=('Consolas', 9),
            bg='#F7F8FA',
            fg=ModernGUI.COLORS['dark'],
            insertbackground=ModernGUI.COLORS['dark'],
            relief=tk.FLAT,
            bd=0,
            padx=10,
            pady=5
        )
        self.log_text.pack(fill=tk.X, padx=15, pady=(0, 10))

    def _setup_logging(self):
        """设置日志（避免重复添加处理器）"""
        logger = logging.getLogger('SuperPXE')
        logger.setLevel(logging.INFO)
        logger.propagate = False

        if self._log_handler is not None:
            try:
                logger.removeHandler(self._log_handler)
            except Exception:
                pass

        text_handler = TextHandler(self.log_text, self.root)
        formatter = logging.Formatter('%(asctime)s - %(levelname)s - %(message)s', datefmt='%H:%M:%S')
        text_handler.setFormatter(formatter)
        logger.addHandler(text_handler)
        self._log_handler = text_handler

        if not any(isinstance(h, logging.StreamHandler) and not isinstance(h, TextHandler)
                   for h in logger.handlers):
            console_handler = logging.StreamHandler()
            console_handler.setFormatter(formatter)
            logger.addHandler(console_handler)

    def _refresh_interfaces(self):
        """刷新网卡列表"""
        interfaces = get_network_interfaces()

        choices = []
        for iface in interfaces:
            name = iface['name']
            ips = ', '.join(iface['ip_addresses']) if iface['ip_addresses'] else self.tr("iface_no_ip")
            choices.append(f"{name} ({ips})")

        if choices:
            self.interface_combo['values'] = choices
            self.interface_combo.current(0)
        else:
            self.interface_combo['values'] = [self.tr("iface_none")]
            messagebox.showwarning(self.tr("title_warning"), self.tr("msg_no_interfaces"))

    def _load_config(self):
        """加载配置"""
        config_path = CONFIG_PATH
        if not config_path.exists():
            config_path = EXAMPLE_CONFIG_PATH

        if config_path.exists():
            try:
                with open(config_path, 'r', encoding='utf-8') as f:
                    config = json.load(f)

                dhcp = config.get('dhcp', {})

                self.dhcp_enabled.set(dhcp.get('enabled', True))
                self.server_ip_entry.delete(0, tk.END)
                self.server_ip_entry.insert(0, dhcp.get('server_ip', '192.168.1.1'))
                self.dhcp_start_ip.delete(0, tk.END)
                self.dhcp_start_ip.insert(0, dhcp.get('start_ip', '192.168.1.100'))
                self.dhcp_end_ip.delete(0, tk.END)
                self.dhcp_end_ip.insert(0, dhcp.get('end_ip', '192.168.1.200'))
                self.subnet_mask.delete(0, tk.END)
                self.subnet_mask.insert(0, dhcp.get('subnet_mask', '255.255.255.0'))
                self.gateway_entry.delete(0, tk.END)
                self.gateway_entry.insert(0, dhcp.get('gateway', '192.168.1.1'))

                tftp = config.get('tftp', {})
                self.tftp_enabled.set(tftp.get('enabled', True))

                http = config.get('http', {})
                self.http_enabled.set(http.get('enabled', True))
                self.http_port.delete(0, tk.END)
                self.http_port.insert(0, str(http.get('port', 8080)))

                self._update_service_labels(config)

            except Exception as e:
                messagebox.showerror(self.tr("title_error"),
                                     self.tr("msg_load_config_failed", err=e))

    def _save_config(self, notify=True):
        """保存配置；notify=False 时静默保存（供启动服务器前调用）。"""
        try:
            config = {
                'dhcp': {
                    'enabled': self.dhcp_enabled.get(),
                    'interface': self.interface_var.get().split('(')[0].strip(),
                    'port': 67,
                    'server_ip': self.server_ip_entry.get(),
                    'start_ip': self.dhcp_start_ip.get(),
                    'end_ip': self.dhcp_end_ip.get(),
                    'subnet_mask': self.subnet_mask.get(),
                    'gateway': self.gateway_entry.get(),
                    'dns_servers': ['8.8.8.8', '8.8.4.4'],
                    'boot_file': 'pxelinux.0',
                    'lease_time': 3600
                },
                'tftp': {
                    'enabled': self.tftp_enabled.get(),
                    'interface': '0.0.0.0',
                    'port': 69,
                    'root_dir': './tftpboot'
                },
                'http': {
                    'enabled': self.http_enabled.get(),
                    'interface': '0.0.0.0',
                    'port': int(self.http_port.get()),
                    'root_dir': './httpboot'
                },
                'log_level': 'INFO'
            }
            with open(CONFIG_PATH, 'w', encoding='utf-8') as f:
                json.dump(config, f, indent=4, ensure_ascii=False)
        except Exception as e:
            messagebox.showerror(self.tr("title_error"), self.tr("msg_save_config_failed", err=e))
            return False

        if notify:
            messagebox.showinfo(self.tr("title_success"), self.tr("msg_config_saved"))
        return True

    def _start_server(self):
        """启动服务器"""
        if self.dhcp_enabled.get() and not check_admin_privileges():
            messagebox.showwarning(self.tr("title_permission"), self.tr("msg_permission"))
            return

        if self.running:
            return

        try:
            if not self._save_config(notify=False):
                return

            self.pxe = SuperPXE(str(CONFIG_PATH))
            self.running = True
            self._server_stop_event = threading.Event()

            self.pxe_thread = threading.Thread(target=self._run_server, daemon=True)
            self.pxe_thread.start()

            self.start_button.configure(state=tk.DISABLED)
            self.stop_button.configure(state=tk.DISABLED)
            self._set_server_status("status_stopped")
            self._update_service_labels(self.pxe.config, running=False)

        except Exception as e:
            messagebox.showerror(self.tr("title_error"), self.tr("msg_start_failed", err=e))
            self.running = False

    def _run_server(self):
        """运行服务器"""
        server = self.pxe
        try:
            if server is None:
                return
            server.start(
                on_ready=lambda: self.root.after(0, self._on_server_ready),
                stop_event=self._server_stop_event,
            )
        except Exception as e:
            logging.getLogger('SuperPXE').error(
                self.tr("log_server_error", err=e), exc_info=True,
            )
            try:
                self.root.after(0, self._on_server_start_error, str(e))
            except tk.TclError:
                pass

    def _on_server_ready(self):
        if not self.running or self.pxe is None:
            return
        self.stop_button.configure(state=tk.NORMAL)
        self._set_server_status("status_running")
        self._update_service_labels(self.pxe.config, running=True)

    def _on_server_start_error(self, error):
        if self._closing:
            return
        self.running = False
        self.pxe = None
        self.start_button.configure(state=tk.NORMAL)
        self.stop_button.configure(state=tk.DISABLED)
        self._set_server_status("status_stopped")
        self._update_service_labels({}, running=False)
        messagebox.showerror(
            self.tr("title_error"), self.tr("msg_start_failed", err=error),
        )

    def _stop_server(self):
        """停止服务器"""
        if not self.running:
            return
        self.start_button.configure(state=tk.DISABLED)
        self.stop_button.configure(state=tk.DISABLED)
        self._server_stop_event.set()
        server = self.pxe

        def stop_in_background():
            error = None
            try:
                if server is not None:
                    server.stop()
            except Exception as exc:
                error = str(exc)
            try:
                self.root.after(0, self._finish_server_stop, error)
            except tk.TclError:
                pass

        threading.Thread(target=stop_in_background, daemon=True,
                         name="PXE-Service-Stop").start()

    def _finish_server_stop(self, error=None):
        if self._closing:
            return
        self.pxe = None
        self.running = False
        self.start_button.configure(state=tk.NORMAL)
        self.stop_button.configure(state=tk.DISABLED)
        self._set_server_status("status_stopped")
        self._update_service_labels({}, running=False)
        if error:
            messagebox.showerror(
                self.tr("title_error"), self.tr("msg_stop_failed", err=error),
            )

    def _on_close(self):
        self._closing = True
        self._server_stop_event.set()
        server = self.pxe
        if server is not None:
            threading.Thread(target=server.stop, daemon=True,
                             name="PXE-Window-Cleanup").start()
        if self._log_handler is not None:
            logger = logging.getLogger("SuperPXE")
            logger.removeHandler(self._log_handler)
            self._log_handler.close()
            self._log_handler = None
        self.root.destroy()

    def _update_service_labels(self, config, running=False):
        """更新服务状态"""
        self._last_service_config = config or {}
        self._last_service_running = running
        services = ['dhcp', 'tftp', 'http']

        for service in services:
            enabled = self._last_service_config.get(service, {}).get('enabled', False)
            indicator = self.service_indicators[service]
            label = self.service_labels[service]

            if enabled and running:
                indicator.config(text="🟢")
                label.config(text=self.tr("status_service_running"),
                             fg=ModernGUI.COLORS['success'])
            elif enabled:
                indicator.config(text="🔵")
                label.config(text=self.tr("status_enabled"),
                             fg=ModernGUI.COLORS['primary'])
            else:
                indicator.config(text="⚪")
                label.config(text=self.tr("status_disabled"),
                             fg=ModernGUI.COLORS['gray'])

    def _refresh_menus(self):
        """刷新菜单"""
        menus = self.boot_manager.list_menus()
        self.menu_combo['values'] = menus

        if menus:
            default_menu = self.boot_manager.config['default_menu']
            if default_menu in menus:
                self.menu_var.set(default_menu)
            else:
                self.menu_var.set(menus[0])
            self._refresh_boot_entries()

    def _on_menu_changed(self, event):
        """菜单改变"""
        self._refresh_boot_entries()

    def _refresh_boot_entries(self):
        """刷新启动项"""
        for item in self.boot_tree.get_children():
            self.boot_tree.delete(item)

        menu_name = self.menu_var.get()
        if not menu_name:
            return

        entries = self.boot_manager.list_entries(menu_name)
        for entry in entries:
            self.boot_tree.insert('', tk.END, values=(entry['name'], entry['type']))

    def _add_boot_entry(self):
        """添加启动项"""
        dialog = tk.Toplevel(self.root)
        dialog.title(self.tr("title_add_boot"))
        dialog.geometry("450x400")
        dialog.transient(self.root)
        dialog.grab_set()

        frame = tk.Frame(dialog, bg=ModernGUI.COLORS['bg_color'], padx=20, pady=20)
        frame.pack(fill=tk.BOTH, expand=True)

        self._t(tk.Label(frame, font=ModernGUI.FONTS['heading'],
                         bg=ModernGUI.COLORS['bg_color']), "btn_add_boot").grid(
            row=0, column=0, columnspan=2, pady=(0, 15))

        self._t(tk.Label(frame, font=ModernGUI.FONTS['body'],
                         bg=ModernGUI.COLORS['bg_color']), "label_name").grid(
            row=1, column=0, sticky=tk.W, pady=5)
        name_entry = ttk.Entry(frame, width=35)
        name_entry.grid(row=1, column=1, sticky=(tk.W, tk.E), pady=5, padx=(10, 0))

        self._t(tk.Label(frame, font=ModernGUI.FONTS['body'],
                         bg=ModernGUI.COLORS['bg_color']), "label_type").grid(
            row=2, column=0, sticky=tk.W, pady=5)
        type_var = tk.StringVar(value="local")
        type_combo = ttk.Combobox(frame, textvariable=type_var,
                                  values=["local", "linux", "iso"], state='readonly', width=33)
        type_combo.grid(row=2, column=1, sticky=(tk.W, tk.E), pady=5, padx=(10, 0))

        self._t(tk.Label(frame, font=ModernGUI.FONTS['body'],
                         bg=ModernGUI.COLORS['bg_color']), "label_kernel").grid(
            row=3, column=0, sticky=tk.W, pady=5)
        kernel_entry = ttk.Entry(frame, width=35)
        kernel_entry.grid(row=3, column=1, sticky=(tk.W, tk.E), pady=5, padx=(10, 0))

        self._t(tk.Label(frame, font=ModernGUI.FONTS['body'],
                         bg=ModernGUI.COLORS['bg_color']), "label_initrd").grid(
            row=4, column=0, sticky=tk.W, pady=5)
        initrd_entry = ttk.Entry(frame, width=35)
        initrd_entry.grid(row=4, column=1, sticky=(tk.W, tk.E), pady=5, padx=(10, 0))

        self._t(tk.Label(frame, font=ModernGUI.FONTS['body'],
                         bg=ModernGUI.COLORS['bg_color']), "label_append").grid(
            row=5, column=0, sticky=tk.W, pady=5)
        append_entry = ttk.Entry(frame, width=35)
        append_entry.grid(row=5, column=1, sticky=(tk.W, tk.E), pady=5, padx=(10, 0))

        self._t(tk.Label(frame, font=ModernGUI.FONTS['body'],
                         bg=ModernGUI.COLORS['bg_color']), "label_iso").grid(
            row=6, column=0, sticky=tk.W, pady=5)
        iso_entry = ttk.Entry(frame, width=35)
        iso_entry.grid(row=6, column=1, sticky=(tk.W, tk.E), pady=5, padx=(10, 0))

        def on_ok():
            name = name_entry.get().strip()
            type_ = type_var.get()
            if not name:
                messagebox.showwarning(self.tr("title_warning"), self.tr("msg_enter_name"))
                return

            kwargs = {}
            if type_ == "linux":
                if kernel_entry.get():
                    kwargs['kernel'] = kernel_entry.get()
                if initrd_entry.get():
                    kwargs['initrd'] = initrd_entry.get()
                if append_entry.get():
                    kwargs['append'] = append_entry.get()
            elif type_ == "iso":
                if iso_entry.get():
                    kwargs['iso_path'] = iso_entry.get()

            menu_name = self.menu_var.get()
            if self.boot_manager.add_boot_entry(menu_name, name, type_, **kwargs):
                messagebox.showinfo(self.tr("title_success"), self.tr("msg_entry_added"))
                self._refresh_boot_entries()
                dialog.destroy()
            else:
                messagebox.showerror(self.tr("title_error"), self.tr("msg_entry_add_failed"))

        button_frame = tk.Frame(frame, bg=ModernGUI.COLORS['bg_color'])
        button_frame.grid(row=7, column=0, columnspan=2, pady=20)

        self._t(ttk.Button(
            button_frame,
            command=on_ok,
            style='Success.TButton',
        ), "btn_ok").pack(side=tk.LEFT, padx=(0, 10))

        self._t(ttk.Button(
            button_frame,
            command=dialog.destroy,
            style='Secondary.TButton',
        ), "btn_cancel").pack(side=tk.LEFT)

        frame.columnconfigure(1, weight=1)

    def _remove_boot_entry(self):
        """删除启动项"""
        selected = self.boot_tree.selection()
        if not selected:
            messagebox.showwarning(self.tr("title_warning"), self.tr("msg_select_entry"))
            return

        item = self.boot_tree.item(selected[0])
        name = item['values'][0]

        if messagebox.askyesno(self.tr("title_confirm"),
                               self.tr("msg_confirm_delete", name=name)):
            menu_name = self.menu_var.get()
            if self.boot_manager.remove_boot_entry(menu_name, name):
                messagebox.showinfo(self.tr("title_success"), self.tr("msg_entry_deleted"))
                self._refresh_boot_entries()
            else:
                messagebox.showerror(self.tr("title_error"), self.tr("msg_entry_delete_failed"))


def main(argv=None):
    """启动GUI"""
    parser = argparse.ArgumentParser(add_help=False)
    parser.add_argument("--lang", choices=("zh", "en"))
    args, _ = parser.parse_known_args(argv)
    if args.lang:
        os.environ["XIAOSI_LANG"] = args.lang

    _enable_dpi_awareness()
    root = tk.Tk()

    try:
        root.iconbitmap(default=str(BASE_DIR / 'icon.ico'))
    except Exception:
        pass

    app = MainWindow(root)
    root.mainloop()


if __name__ == '__main__':
    main()
