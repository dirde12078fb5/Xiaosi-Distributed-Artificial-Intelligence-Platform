"""小思桌面工具公共模块。

统一提供：
    * 主题配色 THEME
    * 中英文国际化 I18n（支持界面文案绑定与语言偏好持久化）
    * Windows 高 DPI 适配
    * 线程安全的界面回调投递
"""

from __future__ import annotations

import json
import os
import sys
import threading
import tkinter as tk
from tkinter import ttk
from typing import Any, Callable

APP_DIR = os.path.dirname(os.path.abspath(__file__))
LANG_CONFIG_PATH = os.path.join(APP_DIR, "语言配置.json")

THEME = {
    "bg": "#f3f3f3",
    "card": "#ffffff",
    "surface_alt": "#f8f8f8",
    "input": "#ffffff",
    "border": "#e5e5e5",
    "primary": "#0067c0",
    "primary_dark": "#005a9e",
    "text": "#1b1b1b",
    "muted": "#5d5d5d",
    "success": "#107c10",
    "success_dark": "#0b6a0b",
    "warning": "#9d5d00",
    "warning_dark": "#7f4b00",
    "danger": "#c42b1c",
    "danger_dark": "#a42618",
    "log_bg": "#f7f8fa",
    "log_fg": "#303030",
}

LANGUAGES = ("zh", "en")
FONT_UI = ("Microsoft YaHei UI", 10)


def configure_ttk_style(root: tk.Misc) -> ttk.Style:
    """应用 Windows 11 原生控件主题与 Fluent 风格颜色。"""
    style = ttk.Style(root)
    preferred = "vista" if sys.platform.startswith("win") else "clam"
    if preferred in style.theme_names():
        style.theme_use(preferred)
    elif "clam" in style.theme_names():
        style.theme_use("clam")

    style.configure("TFrame", background=THEME["bg"])
    style.configure("TLabel", background=THEME["card"], foreground=THEME["text"],
                    font=FONT_UI)
    style.configure("TLabelframe", background=THEME["card"], foreground=THEME["text"],
                    bordercolor=THEME["border"], borderwidth=1, relief="solid")
    style.configure("TLabelframe.Label", background=THEME["card"],
                    foreground=THEME["text"], font=(FONT_UI[0], FONT_UI[1], "bold"))
    style.configure("TButton", font=FONT_UI, padding=(12, 7),
                    foreground=THEME["text"], background=THEME["card"])
    style.map("TButton", background=[("disabled", THEME["surface_alt"]),
                                      ("pressed", "#e5e5e5"),
                                      ("active", "#f5f5f5")])
    style.configure("Primary.TButton", font=FONT_UI, padding=(14, 8),
                    foreground="#ffffff", background=THEME["primary"])
    style.map("Primary.TButton", background=[("disabled", "#c8d9e8"),
                                              ("pressed", THEME["primary_dark"]),
                                              ("active", "#0874cf")])
    style.configure("Success.TButton", font=FONT_UI, padding=(14, 8),
                    foreground="#ffffff", background=THEME["success"])
    style.map("Success.TButton", background=[("disabled", "#d8e8d8"),
                                              ("pressed", THEME["success_dark"]),
                                              ("active", "#168a16")])
    style.configure("Danger.TButton", font=FONT_UI, padding=(14, 8),
                    foreground="#ffffff", background=THEME["danger"])
    style.map("Danger.TButton", background=[("disabled", "#ead6d4"),
                                             ("pressed", THEME["danger_dark"]),
                                             ("active", "#d23a2a")])
    style.configure("TEntry", fieldbackground=THEME["input"], foreground=THEME["text"],
                    padding=(8, 6))
    style.configure("TCombobox", fieldbackground=THEME["input"],
                    background=THEME["card"], foreground=THEME["text"],
                    arrowcolor=THEME["text"], padding=(8, 5))
    style.map("TCombobox", fieldbackground=[("readonly", THEME["input"])],
              selectbackground=[("readonly", THEME["input"])],
              selectforeground=[("readonly", THEME["text"])])
    style.configure("Treeview", background=THEME["card"],
                    fieldbackground=THEME["card"], foreground=THEME["text"],
                    rowheight=30, font=FONT_UI)
    style.configure("Treeview.Heading", background=THEME["surface_alt"],
                    foreground=THEME["text"], font=(FONT_UI[0], FONT_UI[1], "bold"))
    style.map("Treeview", background=[("selected", THEME["primary"])],
              foreground=[("selected", "#ffffff")])
    return style


def enable_dpi_awareness() -> None:
    """Windows 下开启高 DPI 感知，避免高分屏界面模糊。"""
    if not sys.platform.startswith("win"):
        return
    try:
        import ctypes

        try:
            ctypes.windll.shcore.SetProcessDpiAwareness(1)
        except Exception:
            ctypes.windll.user32.SetProcessDPIAware()
    except Exception:
        pass


def ui_call(root: tk.Misc, fn: Callable[..., None], *args: Any) -> None:
    """把界面更新投递到主线程：后台线程只排队，不直接操作控件。"""
    if threading.current_thread() is threading.main_thread():
        fn(*args)
    else:
        try:
            root.after(0, fn, *args)
        except tk.TclError:
            pass


class I18n:
    """中英文翻译与界面文案绑定器。

    translations 形如 {"zh": {...}, "en": {...}}。
    语言偏好保存在项目根目录的 语言配置.json，也可用环境变量 XIAOSI_LANG 覆盖。
    """

    def __init__(
        self,
        translations: dict[str, dict[str, str]],
        default: str = "zh",
        config_path: str = LANG_CONFIG_PATH,
    ) -> None:
        self._translations = translations
        self._config_path = config_path
        self._bindings: list[tuple[Any, str, str, dict[str, Any]]] = []
        self._headings: list[tuple[Any, str, str]] = []
        self._tabs: list[tuple[Any, Any, str]] = []
        self._callbacks: list[Callable[[], None]] = []
        self._switch_buttons: list[ttk.Button] = []
        self.lang = self._load(default)

    # ---------- 语言读写 ----------
    def _load(self, default: str) -> str:
        code = os.environ.get("XIAOSI_LANG", "").strip().lower()
        if code not in LANGUAGES:
            try:
                with open(self._config_path, "r", encoding="utf-8") as f:
                    data = json.load(f)
                code = str(data.get("language", "")).strip().lower() if isinstance(data, dict) else ""
            except Exception:
                code = ""
        if code.startswith("en"):
            return "en"
        if code.startswith("zh"):
            return "zh"
        return default if default in LANGUAGES else "zh"

    def save(self) -> None:
        try:
            with open(self._config_path, "w", encoding="utf-8") as f:
                json.dump({"language": self.lang}, f, ensure_ascii=False, indent=2)
        except Exception:
            pass

    def set(self, lang: str) -> None:
        code = "en" if str(lang).strip().lower().startswith("en") else "zh"
        if code == self.lang:
            return
        self.lang = code
        self.save()
        self.apply()

    def toggle(self) -> None:
        self.set("en" if self.lang == "zh" else "zh")

    # ---------- 取词 ----------
    def t(self, key: str, **params: Any) -> str:
        table = self._translations.get(self.lang, {})
        text = table.get(key)
        if text is None:
            text = self._translations.get("zh", {}).get(key, key)
        if params:
            try:
                text = text.format(**params)
            except (KeyError, IndexError, ValueError):
                pass
        return text

    # ---------- 界面绑定 ----------
    def bind(self, widget: Any, key: str, option: str = "text", **params: Any) -> Any:
        """登记控件文案，语言切换时自动刷新。"""
        self._bindings.append((widget, option, key, params))
        try:
            widget.configure(**{option: self.t(key, **params)})
        except Exception:
            pass
        return widget

    def bind_heading(self, tree: Any, column: str, key: str) -> None:
        """登记 Treeview 列标题文案。"""
        self._headings.append((tree, column, key))
        try:
            tree.heading(column, text=self.t(key))
        except Exception:
            pass

    def bind_tab(self, notebook: Any, tab: Any, key: str) -> None:
        """登记 Notebook 标签页文案。"""
        self._tabs.append((notebook, tab, key))
        try:
            notebook.tab(tab, text=self.t(key))
        except Exception:
            pass

    def on_change(self, callback: Callable[[], None]) -> None:
        self._callbacks.append(callback)

    def make_switch_button(self, parent: tk.Misc, **kwargs: Any) -> ttk.Button:
        """创建语言切换按钮：中文界面显示 English，英文界面显示 中文。"""
        kwargs.setdefault("command", self.toggle)
        background = kwargs.pop("bg", THEME["card"])
        foreground = kwargs.pop("fg", THEME["text"])
        active_background = kwargs.pop("activebackground", "#f5f5f5")
        active_foreground = kwargs.pop("activeforeground", foreground)
        font = kwargs.pop("font", FONT_UI)
        padx = kwargs.pop("padx", 10)
        pady = kwargs.pop("pady", 5)
        kwargs.pop("relief", None)
        kwargs.pop("bd", None)
        kwargs.pop("cursor", None)
        style = ttk.Style(parent)
        style.configure("Language.TButton", background=background, foreground=foreground,
                        font=font, padding=(padx, pady))
        style.map("Language.TButton", background=[("pressed", active_background),
                                                   ("active", active_background)],
                  foreground=[("pressed", active_foreground),
                              ("active", active_foreground)])
        button = ttk.Button(parent, style="Language.TButton", **kwargs)
        self._switch_buttons.append(button)
        self._refresh_switch_buttons()
        return button

    def _refresh_switch_buttons(self) -> None:
        text = "English" if self.lang == "zh" else "中文"
        for button in self._switch_buttons:
            try:
                button.configure(text=text)
            except Exception:
                pass

    def apply(self) -> None:
        """刷新所有已登记文案与回调。"""
        for widget, option, key, params in self._bindings:
            try:
                widget.configure(**{option: self.t(key, **params)})
            except Exception:
                pass
        for tree, column, key in self._headings:
            try:
                tree.heading(column, text=self.t(key))
            except Exception:
                pass
        for notebook, tab, key in self._tabs:
            try:
                notebook.tab(tab, text=self.t(key))
            except Exception:
                pass
        self._refresh_switch_buttons()
        for callback in self._callbacks:
            try:
                callback()
            except Exception:
                pass
