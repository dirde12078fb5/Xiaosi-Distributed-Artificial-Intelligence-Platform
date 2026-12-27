# SPDX-License-Identifier: MIT
# Copyright (c) 2026 小思分布式人工智能平台
"""GEN 架构公共契约。

本模块只定义数据形状与扩展协议，不包含任何采集、渲染或业务实现。
平台核心实现（GPU 光栅、NVML/PDH 采集、Agent 分发、NAS 服务等）
不随这份底座发布。
"""

from __future__ import annotations

import time
from dataclasses import dataclass, field
from typing import Any, Callable, Mapping, Protocol, runtime_checkable


@dataclass(frozen=True, slots=True)
class Metric:
    """单项读数：只承载数值与单位，不携带任何绘制方式。"""

    key: str
    value: float
    unit: str = ""
    title: str = ""


@dataclass(frozen=True, slots=True)
class Snapshot:
    """一次采样的不可变快照。

    由采集线程产出，经消息总线发布；界面层只读，不修改快照内容。
    """

    seq: int
    at: float = field(default_factory=time.time)
    metrics: Mapping[str, Metric] = field(default_factory=dict)
    extras: Mapping[str, Any] = field(default_factory=dict)

    def metric(self, key: str) -> Metric | None:
        return self.metrics.get(key)

    def value(self, key: str, default: float = 0.0) -> float:
        item = self.metrics.get(key)
        return default if item is None else item.value


@dataclass(frozen=True, slots=True)
class ModuleInfo:
    """模块清单：注册表与导航都以此为准。"""

    key: str
    title: str
    layer: str = "page"  # page | sampler | service
    order: int = 100
    description: str = ""


@runtime_checkable
class MessageBus(Protocol):
    """发布 / 订阅协议；实现见 bus.Bus。"""

    def publish(self, topic: str, payload: Any = None) -> None: ...

    def subscribe(self, topic: str, handler: Callable[[Any], None]) -> Callable[[], None]: ...


@runtime_checkable
class Sampler(Protocol):
    """采集源协议：自己管理线程，只向外发射不可变快照。"""

    info: ModuleInfo

    def start(self, emit: Callable[[Snapshot], None]) -> None: ...

    def stop(self) -> None: ...


@runtime_checkable
class Page(Protocol):
    """页面协议：首次进入时构建，构建后长期复用。"""

    info: ModuleInfo

    def build(self, parent: Any, context: "ModuleContext") -> None: ...


@dataclass(slots=True)
class ModuleContext:
    """模块拿到的受控上下文，不暴露运行时内部状态。"""

    bus: MessageBus
    log: Any
    config: dict[str, Any] = field(default_factory=dict)
    runtime: Any = None
    ui: Any = None

    def post(self, fn: Callable[..., None], *args: Any) -> None:
        """把界面更新送回主线程。

        有界面外壳时投递到 UI 队列；headless 运行时直接执行。
        """
        if self.ui is None:
            fn(*args)
        else:
            self.ui.post(fn, *args)
