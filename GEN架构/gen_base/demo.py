"""Generation 5 架构（第五代GEN架构）可运行底座演示：一个采样源 + 两个页面。

运行：
    cd GEN架构
    python -m gen_base.demo            # 打开最小外壳
    python -m gen_base.demo --headless # 不开窗口，跑一次自检
    python -m gen_base.demo --lang en  # 指定英文界面
"""

from __future__ import annotations

import argparse
import logging
import os
import time

import tkinter as tk

from .adapters import DemoSampler
from .contracts import ModuleContext, ModuleInfo, Snapshot
from .i18n import I18n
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
        self._i18n = context.i18n or I18n()
        t = self._i18n.t
        self._frame = tk.Frame(parent, bg=BG)
        self._frame.pack(fill="both", expand=True, padx=8, pady=8)

        tk.Label(
            self._frame, text=t("home_title"), bg=BG, fg=TEXT, font=FONT_TITLE
        ).pack(anchor="w")
        tk.Label(
            self._frame,
            text=t("home_desc"),
            bg=BG,
            fg=MUTED,
            font=FONT,
        ).pack(anchor="w", pady=(4, 14))

        snapshot_card = tk.Frame(self._frame, bg=CARD, padx=18, pady=16)
        snapshot_card.pack(fill="x", pady=(0, 12))
        tk.Label(
            snapshot_card,
            text=t("home_snapshot_card"),
            bg=CARD,
            fg=MUTED,
            font=FONT,
        ).pack(anchor="w")
        self._snapshot_var = tk.StringVar(value=t("home_waiting"))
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
        tk.Label(job_card, text=t("home_job_card"), bg=CARD, fg=MUTED, font=FONT).pack(anchor="w")
        self._job_var = tk.StringVar(value=t("home_job_idle"))
        tk.Label(
            job_card, textvariable=self._job_var, bg=CARD, fg=TEXT, font=FONT_MONO
        ).pack(anchor="w", pady=(6, 10))
        tk.Button(
            job_card,
            text=t("home_job_run"),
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
            text=t("home_job_hint"),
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
            self._i18n.t(
                "home_render",
                seq=snapshot.seq,
                cpu=snapshot.value("cpu"),
                mem=snapshot.value("mem"),
                net=snapshot.value("net"),
            )
        )

    def _run_job(self) -> None:
        self._job_var.set(self._i18n.t("job_running"))
        future = self._context.runtime.submit(self._job)
        future.add_done_callback(lambda done: self._context.post(self._job_done, done))

    @staticmethod
    def _job() -> str:
        time.sleep(0.6)
        return time.strftime("%H:%M:%S")

    def _job_done(self, future: object) -> None:
        try:
            self._job_var.set(self._i18n.t("job_done", time=future.result()))  # type: ignore[attr-defined]
        except Exception as exc:
            self._job_var.set(self._i18n.t("job_failed", error=exc))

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
        i18n = context.i18n or I18n()
        t = i18n.t
        frame = tk.Frame(parent, bg=BG)
        frame.pack(fill="both", expand=True, padx=8, pady=8)
        tk.Label(frame, text=t("about_title"), bg=BG, fg=TEXT, font=FONT_TITLE).pack(anchor="w")
        tk.Label(
            frame,
            text=t("about_desc"),
            bg=BG,
            fg=MUTED,
            font=FONT,
        ).pack(anchor="w", pady=(4, 14))

        opened = tk.Frame(frame, bg=CARD, padx=18, pady=14)
        opened.pack(fill="x", pady=(0, 10))
        tk.Label(opened, text=t("about_opened_title"), bg=CARD, fg=TEXT, font=FONT).pack(anchor="w")
        tk.Label(
            opened,
            text=t("about_opened_body"),
            bg=CARD,
            fg=MUTED,
            font=FONT,
            justify="left",
        ).pack(anchor="w", pady=(4, 0))

        closed = tk.Frame(frame, bg=CARD, padx=18, pady=14)
        closed.pack(fill="x")
        tk.Label(closed, text=t("about_closed_title"), bg=CARD, fg=TEXT, font=FONT).pack(anchor="w")
        tk.Label(
            closed,
            text=t("about_closed_body"),
            bg=CARD,
            fg=MUTED,
            font=FONT,
            justify="left",
        ).pack(anchor="w", pady=(4, 0))


def build_runtime(i18n: I18n | None = None) -> Runtime:
    runtime = Runtime(workers=2, i18n=i18n)
    runtime.register(DemoSampler(interval=1.0))
    runtime.register(HomePage())
    runtime.register(AboutPage())
    return runtime


def run_headless(runtime: Runtime, seconds: float, i18n: I18n | None = None) -> None:
    i18n = i18n or runtime.i18n or I18n()
    t = i18n.t
    seen: list[Snapshot] = []
    runtime.bus.subscribe("snapshot", seen.append)
    runtime.start()
    deadline = time.time() + max(1.0, float(seconds))
    while time.time() < deadline and len(seen) < 3:
        time.sleep(0.05)
    runtime.shutdown()

    if len(seen) < 2:
        raise SystemExit(t("headless_failed"))

    last = seen[-1]
    print(
        t(
            "headless_snapshot",
            count=len(seen),
            seq=last.seq,
            cpu=last.value("cpu"),
            mem=last.value("mem"),
            net=last.value("net"),
        )
    )
    print(t("headless_passed"))


def main(argv: list[str] | None = None) -> None:
    # 先解析语言参数，再构建翻译对象
    pre_parser = argparse.ArgumentParser(add_help=False)
    pre_parser.add_argument("--lang", choices=("zh", "en"))
    pre_args, _ = pre_parser.parse_known_args(argv)
    if pre_args.lang:
        os.environ["XIAOSI_LANG"] = pre_args.lang
    i18n = I18n()

    parser = argparse.ArgumentParser(description=i18n.t("cli_desc"))
    parser.add_argument("--headless", action="store_true", help=i18n.t("cli_headless"))
    parser.add_argument("--seconds", type=float, default=3.0, help=i18n.t("cli_seconds"))
    parser.add_argument("--lang", choices=("zh", "en"), help=i18n.t("cli_lang"))
    args = parser.parse_args(argv)

    logging.basicConfig(
        level=logging.INFO,
        format="%(asctime)s %(levelname)s [%(threadName)s] %(message)s",
    )
    runtime = build_runtime(i18n)
    if args.headless:
        run_headless(runtime, args.seconds, i18n)
        return

    from .ui_shell import Shell

    Shell(runtime, i18n).mainloop()


if __name__ == "__main__":
    if __package__ in (None, ""):
        raise SystemExit("请在 GEN架构 目录下运行：python -m gen_base.demo")
    main()
