"""Generation 5 架构（第五代GEN架构）可运行底座演示：一个采样源 + 两个页面。

运行：
    cd GEN架构
    python -m gen_base.demo            # 打开最小外壳
    python -m gen_base.demo --headless # 不开窗口，跑一次自检
"""

from __future__ import annotations

import argparse
import logging
import time

import tkinter as tk

from .adapters import DemoSampler
from .contracts import ModuleContext, ModuleInfo, Snapshot
from .runtime import Runtime
from .ui_shell import ACCENT, BG, CARD, FONT, FONT_MONO, FONT_TITLE, MUTED, TEXT


class HomePage:
    """首页：演示快照订阅与后台任务回传。"""

    info = ModuleInfo(
        key="demo.home",
        title="首页",
        layer="page",
        order=10,
        description="快照订阅、后台任务与线程回传",
    )

    def build(self, parent: tk.Misc, context: ModuleContext) -> None:
        self._context = context
        self._frame = tk.Frame(parent, bg=BG)
        self._frame.pack(fill="both", expand=True, padx=8, pady=8)

        tk.Label(
            self._frame, text="Generation 5 架构底座（第五代GEN架构）", bg=BG, fg=TEXT, font=FONT_TITLE
        ).pack(anchor="w")
        tk.Label(
            self._frame,
            text="这里只有契约与装配，平台核心实现不随底座发布。",
            bg=BG,
            fg=MUTED,
            font=FONT,
        ).pack(anchor="w", pady=(4, 14))

        snapshot_card = tk.Frame(self._frame, bg=CARD, padx=18, pady=16)
        snapshot_card.pack(fill="x", pady=(0, 12))
        tk.Label(
            snapshot_card,
            text="采样快照（独立线程产出，每秒一条）",
            bg=CARD,
            fg=MUTED,
            font=FONT,
        ).pack(anchor="w")
        self._snapshot_var = tk.StringVar(value="等待采样…")
        tk.Label(
            snapshot_card,
            textvariable=self._snapshot_var,
            bg=CARD,
            fg=TEXT,
            font=FONT_MONO,
            justify="left",
        ).pack(anchor="w", pady=(6, 0))

        job_card = tk.Frame(self._frame, bg=CARD, padx=18, pady=16)
        job_card.pack(fill="x", pady=(0, 12))
        tk.Label(job_card, text="后台任务", bg=CARD, fg=MUTED, font=FONT).pack(anchor="w")
        self._job_var = tk.StringVar(value="尚未运行")
        tk.Label(
            job_card, textvariable=self._job_var, bg=CARD, fg=TEXT, font=FONT_MONO
        ).pack(anchor="w", pady=(6, 10))
        tk.Button(
            job_card,
            text="运行一次后台任务",
            command=self._run_job,
            bg=ACCENT,
            fg="#04121a",
            activebackground="#7ed7ff",
            activeforeground="#04121a",
            bd=0,
            padx=14,
            pady=7,
            font=FONT,
            cursor="hand2",
        ).pack(anchor="w")

        tk.Label(
            self._frame,
            text="工作线程只返回结果，界面更新统一由 ModuleContext.post 投递。",
            bg=BG,
            fg=MUTED,
            font=("Microsoft YaHei UI", 9),
        ).pack(anchor="w")

        self._unsubscribe = context.bus.subscribe(
            "snapshot", lambda snap: context.post(self._render, snap)
        )
        self._frame.bind("<Destroy>", self._on_destroy)

    def _render(self, snapshot: Snapshot) -> None:
        self._snapshot_var.set(
            f"seq={snapshot.seq}  "
            f"CPU {snapshot.value('cpu'):5.1f}%  "
            f"内存 {snapshot.value('mem'):5.1f}%  "
            f"网络 {snapshot.value('net'):5.1f} MB/s"
        )

    def _run_job(self) -> None:
        self._job_var.set("后台任务执行中…")
        future = self._context.runtime.submit(self._job)
        future.add_done_callback(lambda done: self._context.post(self._job_done, done))

    @staticmethod
    def _job() -> str:
        time.sleep(0.6)
        return f"后台任务完成：{time.strftime('%H:%M:%S')}"

    def _job_done(self, future: object) -> None:
        try:
            self._job_var.set(future.result())  # type: ignore[attr-defined]
        except Exception as exc:
            self._job_var.set(f"后台任务失败：{exc}")

    def _on_destroy(self, event: tk.Event) -> None:
        if event.widget is self._frame and self._unsubscribe is not None:
            self._unsubscribe()
            self._unsubscribe = None


class AboutPage:
    """关于页：说明开放边界，避免把底座误当成完整平台。"""

    info = ModuleInfo(
        key="demo.about",
        title="关于底座",
        layer="page",
        order=90,
        description="开放边界与扩展点说明",
    )

    def build(self, parent: tk.Misc, context: ModuleContext) -> None:
        frame = tk.Frame(parent, bg=BG)
        frame.pack(fill="both", expand=True, padx=8, pady=8)
        tk.Label(frame, text="开放边界", bg=BG, fg=TEXT, font=FONT_TITLE).pack(anchor="w")
        tk.Label(
            frame,
            text="底座只保留「契约 + 装配 + 最小演示」，核心实现留在平台内部。",
            bg=BG,
            fg=MUTED,
            font=FONT,
        ).pack(anchor="w", pady=(4, 14))

        opened = tk.Frame(frame, bg=CARD, padx=18, pady=14)
        opened.pack(fill="x", pady=(0, 10))
        tk.Label(opened, text="本目录包含", bg=CARD, fg=TEXT, font=FONT).pack(anchor="w")
        tk.Label(
            opened,
            text="模块契约、消息总线、运行时、存储最小实现、最小外壳、演示采样器",
            bg=CARD,
            fg=MUTED,
            font=FONT,
            justify="left",
        ).pack(anchor="w", pady=(4, 0))

        closed = tk.Frame(frame, bg=CARD, padx=18, pady=14)
        closed.pack(fill="x")
        tk.Label(closed, text="本目录不包含", bg=CARD, fg=TEXT, font=FONT).pack(anchor="w")
        tk.Label(
            closed,
            text="GPU 光栅内核、NVML / PDH / DXGI 采集实现、\n"
                 "Agent 分发与 NAS 服务实现、业务页面与工具入口。",
            bg=CARD,
            fg=MUTED,
            font=FONT,
            justify="left",
        ).pack(anchor="w", pady=(4, 0))


def build_runtime() -> Runtime:
    runtime = Runtime(workers=2)
    runtime.register(DemoSampler(interval=1.0))
    runtime.register(HomePage())
    runtime.register(AboutPage())
    return runtime


def run_headless(runtime: Runtime, seconds: float) -> None:
    seen: list[Snapshot] = []
    runtime.bus.subscribe("snapshot", seen.append)
    runtime.start()
    deadline = time.time() + max(1.0, float(seconds))
    while time.time() < deadline and len(seen) < 3:
        time.sleep(0.05)
    runtime.shutdown()

    if len(seen) < 2:
        raise SystemExit("底座自检失败：没有收到足够的采样快照")

    last = seen[-1]
    print(
        f"[GEN5 底座] 快照 {len(seen)} 条 · seq={last.seq} · "
        f"CPU {last.value('cpu'):.1f}% · 内存 {last.value('mem'):.1f}% · "
        f"网络 {last.value('net'):.1f} MB/s"
    )
    print("[GEN5 底座] 自检通过：注册表、采样线程、消息总线、生命周期均正常。")


def main(argv: list[str] | None = None) -> None:
    parser = argparse.ArgumentParser(
        description="Generation 5 架构（第五代GEN架构）底座演示")
    parser.add_argument("--headless", action="store_true", help="不打开窗口，跑一次自检")
    parser.add_argument("--seconds", type=float, default=3.0, help="自检最长等待秒数")
    args = parser.parse_args(argv)

    logging.basicConfig(
        level=logging.INFO,
        format="%(asctime)s %(levelname)s [%(threadName)s] %(message)s",
    )
    runtime = build_runtime()
    if args.headless:
        run_headless(runtime, args.seconds)
        return

    from .ui_shell import Shell

    Shell(runtime).mainloop()


if __name__ == "__main__":
    if __package__ in (None, ""):
        raise SystemExit("请在 GEN架构 目录下运行：python -m gen_base.demo")
    main()
