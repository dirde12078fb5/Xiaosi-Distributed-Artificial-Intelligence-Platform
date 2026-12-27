# SPDX-License-Identifier: MIT
# Copyright (c) 2026 小思分布式人工智能平台
"""线程安全的发布 / 订阅总线。

设计约束：
- 回调在发布线程执行，因此回调里不能直接操作界面控件；
  需要更新界面时，通过 ModuleContext.post 投递到 UI 队列。
- 单个订阅者抛异常不会影响其他订阅者，异常写入日志。
"""

from __future__ import annotations

import logging
import threading
from collections import defaultdict
from typing import Any, Callable


class Bus:
    """最小消息总线：精确主题 + "*" 通配订阅。"""

    def __init__(self, logger: logging.Logger | None = None) -> None:
        self._lock = threading.RLock()
        self._handlers: dict[str, list[Callable[[Any], None]]] = defaultdict(list)
        self._logger = logger or logging.getLogger("gen.bus")

    def subscribe(self, topic: str, handler: Callable[[Any], None]) -> Callable[[], None]:
        """订阅主题，返回取消订阅函数。"""
        with self._lock:
            self._handlers[topic].append(handler)

        def _unsubscribe() -> None:
            with self._lock:
                items = self._handlers.get(topic)
                if not items:
                    return
                try:
                    items.remove(handler)
                except ValueError:
                    return

        return _unsubscribe

    def publish(self, topic: str, payload: Any = None) -> None:
        """向订阅者分发消息；回调异常只记录，不向上抛出。"""
        with self._lock:
            handlers = list(self._handlers.get(topic, ())) + list(self._handlers.get("*", ()))
        for handler in handlers:
            try:
                handler(payload)
            except Exception:
                self._logger.exception("订阅回调失败: topic=%s handler=%r", topic, handler)

    def subscriber_count(self, topic: str) -> int:
        with self._lock:
            return len(self._handlers.get(topic, ()))
