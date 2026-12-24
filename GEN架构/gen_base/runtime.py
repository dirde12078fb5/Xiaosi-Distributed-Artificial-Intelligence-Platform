"""模块注册表与运行时。

职责边界：
- 注册模块、维护装配顺序；
- 启动采集源、把快照转发到消息总线；
- 提供受控的后台任务线程池；
- 统一处理异常与退出。

这里不包含任何具体采集或业务逻辑。
"""

from __future__ import annotations

import logging
import threading
from concurrent.futures import Future, ThreadPoolExecutor
from typing import Any, Callable

from .bus import Bus
from .contracts import MessageBus, ModuleContext, ModuleInfo, Page, Sampler, Snapshot


class Runtime:
    """Generation 5 架构底座运行时：模块只通过契约与上下文交互。"""

    def __init__(
        self,
        bus: MessageBus | None = None,
        workers: int = 4,
        config: dict[str, Any] | None = None,
        logger: logging.Logger | None = None,
        i18n: Any = None,
    ) -> None:
        self._logger = logger or logging.getLogger("gen.runtime")
        self._bus = bus or Bus(self._logger)
        self._lock = threading.RLock()
        self._modules: dict[str, Any] = {}
        self._order: list[Any] = []
        self._config: dict[str, Any] = config if config is not None else {}
        self._ui: Any = None
        self._i18n: Any = i18n
        self._latest: Snapshot | None = None
        self._started = False
        self._submitted = 0
        self._failed = 0
        self._pool = ThreadPoolExecutor(
            max_workers=max(1, int(workers)), thread_name_prefix="gen-worker"
        )

    # ---------- 装配 ----------
    @property
    def bus(self) -> MessageBus:
        return self._bus

    @property
    def latest_snapshot(self) -> Snapshot | None:
        return self._latest

    def bind_ui(self, ui: Any) -> None:
        """界面外壳接入后，模块的 UI 更新统一走这条通道。"""
        self._ui = ui

    @property
    def i18n(self) -> Any:
        return self._i18n

    def bind_i18n(self, i18n: Any) -> None:
        """注入国际化对象，页面可通过 ModuleContext.i18n 取词。"""
        self._i18n = i18n

    def register(self, module: Any) -> None:
        """注册一个页面、采集源或服务模块。"""
        info = getattr(module, "info", None)
        if not isinstance(info, ModuleInfo):
            raise TypeError(f"模块缺少 ModuleInfo: {module!r}")
        with self._lock:
            if info.key in self._modules:
                raise ValueError(f"模块 key 重复: {info.key}")
            self._modules[info.key] = module
            self._order.append(module)
            self._order.sort(key=lambda item: (item.info.order, item.info.key))

    def get(self, key: str) -> Any | None:
        with self._lock:
            return self._modules.get(key)

    def modules(self, layer: str | None = None) -> list[Any]:
        with self._lock:
            items = list(self._order)
        if layer is None:
            return items
        return [item for item in items if item.info.layer == layer]

    def pages(self) -> list[Page]:
        return [item for item in self.modules("page") if hasattr(item, "build")]

    def context(self, module: Any | None = None) -> ModuleContext:
        """为模块创建上下文；每个模块拥有独立的配置命名空间。"""
        info = getattr(module, "info", None)
        if isinstance(info, ModuleInfo):
            config = self._config.setdefault(info.key, {})
        else:
            config = self._config
        return ModuleContext(
            bus=self._bus,
            log=self._logger,
            config=config,
            runtime=self,
            ui=self._ui,
            i18n=self._i18n,
        )

    # ---------- 生命周期 ----------
    def start(self) -> None:
        """启动所有采集源；重复调用安全。"""
        if self._started:
            return
        self._started = True
        for sampler in self.modules("sampler"):
            if not isinstance(sampler, Sampler):
                self._logger.warning("模块 %s 标记为 sampler 但未实现协议", sampler.info.key)
                continue
            try:
                sampler.start(self._make_emitter(sampler))
            except Exception:
                self._logger.exception("采集源启动失败: %s", sampler.info.key)

    def _make_emitter(self, sampler: Sampler) -> Callable[[Snapshot], None]:
        def _emit(snapshot: Snapshot) -> None:
            self._latest = snapshot
            self._bus.publish("snapshot", snapshot)
            self._bus.publish(f"snapshot/{sampler.info.key}", snapshot)

        return _emit

    def shutdown(self) -> None:
        """先停采集源，再停线程池，保证退出时没有后台写入。"""
        for sampler in reversed(self.modules("sampler")):
            try:
                sampler.stop()
            except Exception:
                self._logger.exception("采集源停止失败: %s", sampler.info.key)
        self._started = False
        self._pool.shutdown(wait=False, cancel_futures=True)

    # ---------- 后台任务 ----------
    def submit(self, fn: Callable[..., Any], *args: Any, **kwargs: Any) -> Future:
        """提交后台任务；异常会写入日志并原样传给 Future。"""
        self._submitted += 1

        def _run() -> Any:
            try:
                return fn(*args, **kwargs)
            except Exception:
                self._failed += 1
                self._logger.exception("后台任务失败: %s", getattr(fn, "__name__", fn))
                raise

        return self._pool.submit(_run)

    def stats(self) -> dict[str, Any]:
        with self._lock:
            modules = len(self._modules)
        return {
            "modules": modules,
            "submitted": self._submitted,
            "failed": self._failed,
            "started": self._started,
        }
