# SPDX-License-Identifier: MIT
# Copyright (c) 2026 小思分布式人工智能平台
"""最小可视化外壳：侧栏导航 + 顶部指标带 + 懒加载页面。

外壳只做三件事：
1. 把采集线程产生的快照投递到主线程；
2. 按模块清单构建侧栏，首次进入页面时才调用 build；
3. 退出时按顺序停止采集源与后台任务。
"""

from __future__ import annotations

import logging
import queue
import tkinter as tk
from typing import Any, Callable

from .contracts import Snapshot
from .runtime import Runtime

BG = "#101418"
PANEL = "#171d24"
CARD = "#1e2630"
BORDER = "#2a3542"
TEXT = "#e8eef5"
MUTED = "#8b98a5"
ACCENT = "#4cc2ff"

FONT = ("Microsoft YaHei UI", 10)
FONT_TITLE = ("Microsoft YaHei UI", 16, "bold")
FONT_MONO = ("Consolas", 10)


class UiDispatcher:
    """线程安全的 UI 队列：后台线程只投递，主线程统一执行。"""

    def __init__(self) -> None:
        self._queue: "queue.Queue[tuple[Callable[..., None], tuple[Any, ...]]]" = queue.Queue()
        self._logger = logging.getLogger("gen.ui")

    def post(self, fn: Callable[..., None], *args: Any) -> None:
        self._queue.put((fn, args))

    def drain(self, limit: int = 256) -> None:
        for _ in range(limit):
            try:
                fn, args = self._queue.get_nowait()
            except queue.Empty:
                return
            try:
                fn(*args)
            except Exception:
                self._logger.exception("界面回调失败")


class Shell(tk.Tk):
    """演示外壳：不包含任何业务页面。"""

    def __init__(self, runtime: Runtime) -> None:
        super().__init__()
        self.runtime = runtime
        self.dispatcher = UiDispatcher()
        runtime.bind_ui(self.dispatcher)

        self.title("GEN 架构底座 · 演示外壳")
        self.geometry("1120x700")
        self.minsize(880, 560)
        self.configure(bg=BG)

        self._pages = {page.info.key: page for page in runtime.pages()}
        self._frames: dict[str, tk.Frame] = {}
        self._buttons: dict[str, tk.Button] = {}
        self._current: str | None = None
        self._closing = False
        self._metric_vars: dict[str, tk.StringVar] = {
            key: tk.StringVar(value="--") for key in ("cpu", "mem", "net")
        }

        self._build_layout()

        runtime.bus.subscribe("snapshot", self._on_snapshot)
        runtime.start()
        self.protocol("WM_DELETE_WINDOW", self._close)
        self.after(16, self._pump)

        if self._pages:
            self._show(next(iter(self._pages)))

    # ---------- 布局 ----------
    def _build_layout(self) -> None:
        header = tk.Frame(self, bg=BG)
        header.pack(fill="x", padx=20, pady=(16, 8))

        tk.Label(header, text="GEN 架构底座", bg=BG, fg=TEXT, font=FONT_TITLE).pack(
            side="left"
        )
        tk.Label(
            header,
            text="契约 · 总线 · 运行时 · 最小外壳",
            bg=BG,
            fg=MUTED,
            font=FONT,
        ).pack(side="left", padx=(12, 0), pady=(6, 0))

        meters = tk.Frame(header, bg=BG)
        meters.pack(side="right")
        for key, title in (("cpu", "CPU"), ("mem", "内存"), ("net", "网络")):
            box = tk.Frame(meters, bg=CARD, padx=12, pady=6)
            box.pack(side="left", padx=(8, 0))
            tk.Label(box, text=title, bg=CARD, fg=MUTED, font=("Microsoft YaHei UI", 8)).pack(
                anchor="w"
            )
            tk.Label(
                box, textvariable=self._metric_vars[key], bg=CARD, fg=TEXT, font=FONT_MONO
            ).pack(anchor="w")

        body = tk.Frame(self, bg=BG)
        body.pack(fill="both", expand=True, padx=20, pady=(4, 12))

        sidebar = tk.Frame(body, bg=PANEL, width=196)
        sidebar.pack(side="left", fill="y")
        sidebar.pack_propagate(False)

        tk.Label(
            sidebar, text="模块", bg=PANEL, fg=MUTED, font=("Microsoft YaHei UI", 9)
        ).pack(anchor="w", padx=16, pady=(14, 6))

        for page in self._pages.values():
            button = tk.Button(
                sidebar,
                text=page.info.title,
                command=lambda key=page.info.key: self._show(key),
                bg=PANEL,
                fg=TEXT,
                activebackground=CARD,
                activeforeground=TEXT,
                bd=0,
                relief="flat",
                anchor="w",
                padx=16,
                pady=9,
                font=FONT,
                cursor="hand2",
            )
            button.pack(fill="x", padx=8, pady=2)
            self._buttons[page.info.key] = button

        self._content = tk.Frame(body, bg=BG)
        self._content.pack(side="left", fill="both", expand=True, padx=(16, 0))

        self._status_var = tk.StringVar(value="就绪")
        tk.Label(
            self,
            textvariable=self._status_var,
            bg="#0b0f13",
            fg=MUTED,
            anchor="w",
            padx=16,
            pady=6,
            font=("Microsoft YaHei UI", 9),
        ).pack(fill="x", side="bottom")

    # ---------- 页面 ----------
    def _show(self, key: str) -> None:
        page = self._pages.get(key)
        if page is None:
            return
        if key not in self._frames:
            frame = tk.Frame(self._content, bg=BG)
            self._frames[key] = frame
            try:
                page.build(frame, self.runtime.context(page))
            except Exception:
                logging.getLogger("gen.ui").exception("页面构建失败: %s", key)
                tk.Label(
                    frame, text="页面构建失败，详情见日志。", bg=BG, fg=TEXT, font=FONT
                ).pack(anchor="w", padx=8, pady=8)
        for other_key, frame in self._frames.items():
            if other_key != key and frame.winfo_ismapped():
                frame.pack_forget()
        self._frames[key].pack(fill="both", expand=True)
        self._current = key
        for button_key, button in self._buttons.items():
            button.configure(bg=CARD if button_key == key else PANEL)
        self._status_var.set(f"当前页面：{page.info.title}")

    # ---------- 数据 ----------
    def _on_snapshot(self, snapshot: Snapshot) -> None:
        # 采样线程：只投递，不碰控件。
        self.dispatcher.post(self._apply_snapshot, snapshot)

    def _apply_snapshot(self, snapshot: Snapshot) -> None:
        for key, var in self._metric_vars.items():
            metric = snapshot.metric(key)
            if metric is None:
                var.set("--")
            else:
                var.set(f"{metric.value:.1f} {metric.unit}".strip())

    def _pump(self) -> None:
        self.dispatcher.drain()
        if not self._closing:
            self.after(16, self._pump)

    def _close(self) -> None:
        self._closing = True
        self.runtime.shutdown()
        self.destroy()
