# SPDX-License-Identifier: MIT
# Copyright (c) 2026 小思分布式人工智能平台
"""演示用适配器。

这些实现只用于把底座跑起来，展示扩展点应该长什么样；
平台真实的采集器与渲染器不在开源范围内。
"""

from __future__ import annotations

import logging
import math
import threading
import time
from typing import Any, Callable

from .contracts import Metric, ModuleInfo, Snapshot


class DemoSampler:
    """演示采样源：生成正弦曲线读数，替代真实的硬件采集。"""

    info = ModuleInfo(
        key="demo.sampler",
        title="演示采样",
        layer="sampler",
        order=20,
        description="生成 CPU / 内存 / 网络演示读数",
    )

    def __init__(self, interval: float = 1.0) -> None:
        self.interval = max(0.05, float(interval))
        self._stop = threading.Event()
        self._thread: threading.Thread | None = None
        self._seq = 0
        self._started_at = time.time()
        self._logger = logging.getLogger("gen.adapters.sampler")

    def start(self, emit: Callable[[Snapshot], None]) -> None:
        if self._thread is not None and self._thread.is_alive():
            return
        self._stop.clear()
        self._thread = threading.Thread(
            target=self._loop, args=(emit,), name="gen-demo-sampler", daemon=True
        )
        self._thread.start()

    def stop(self) -> None:
        self._stop.set()
        thread = self._thread
        if thread is not None and thread.is_alive():
            thread.join(timeout=2.0)
        self._thread = None

    def _loop(self, emit: Callable[[Snapshot], None]) -> None:
        while not self._stop.is_set():
            try:
                emit(self._sample())
            except Exception:
                self._logger.exception("演示采样回调失败")
            self._stop.wait(self.interval)

    def _sample(self) -> Snapshot:
        self._seq += 1
        elapsed = time.time() - self._started_at
        cpu = 38.0 + 18.0 * math.sin(elapsed / 3.0)
        mem = 52.0 + 7.0 * math.sin(elapsed / 7.0)
        net = 6.0 + 4.0 * math.sin(elapsed / 2.0)
        return Snapshot(
            seq=self._seq,
            at=time.time(),
            metrics={
                "cpu": Metric("cpu", round(cpu, 1), "%", "CPU 利用率"),
                "mem": Metric("mem", round(mem, 1), "%", "内存占比"),
                "net": Metric("net", round(max(0.0, net), 1), "MB/s", "网络速率"),
            },
            extras={"source": "demo", "elapsed": round(elapsed, 2)},
        )


class NullRenderer:
    """渲染扩展点占位。

    真实的 GPU 光栅实现（像素级圆角、光晕与纹理缓存）属于平台核心，
    不随底座发布。调用方拿到 None 时必须回退到矢量绘制。
    """

    name = "null"

    def available(self) -> bool:
        return False

    def render_round_rect(self, *_args: Any, **_kwargs: Any) -> bytes | None:
        return None
