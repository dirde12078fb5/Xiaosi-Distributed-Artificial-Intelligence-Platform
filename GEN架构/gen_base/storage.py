# SPDX-License-Identifier: MIT
# Copyright (c) 2026 小思分布式人工智能平台
"""基础设施层的最小实现：JSON 配置、TTL 缓存与审计日志。

生产环境可替换为 SQLite / 系统凭据库 / 远程存储；
接口保持简单，避免业务模块直接依赖具体存储。
"""

from __future__ import annotations

import json
import os
import threading
import time
from pathlib import Path
from typing import Any


class JsonStore:
    """原子写入的 JSON 配置存储：先写临时文件，再整体替换。"""

    def __init__(self, path: str | os.PathLike[str]) -> None:
        self.path = Path(path)
        self._lock = threading.Lock()

    def load(self, default: dict[str, Any] | None = None) -> dict[str, Any]:
        with self._lock:
            try:
                text = self.path.read_text(encoding="utf-8")
            except FileNotFoundError:
                return dict(default or {})
            except OSError:
                return dict(default or {})
        try:
            data = json.loads(text)
        except json.JSONDecodeError:
            return dict(default or {})
        return data if isinstance(data, dict) else dict(default or {})

    def save(self, data: dict[str, Any]) -> None:
        with self._lock:
            self.path.parent.mkdir(parents=True, exist_ok=True)
            tmp = self.path.with_name(self.path.name + ".tmp")
            tmp.write_text(
                json.dumps(data, ensure_ascii=False, indent=2),
                encoding="utf-8",
            )
            os.replace(tmp, self.path)


class TtlCache:
    """带过期时间的线程安全内存缓存，适合保存短生命周期的查询结果。"""

    def __init__(self, ttl: float = 60.0) -> None:
        self._ttl = max(0.0, float(ttl))
        self._lock = threading.Lock()
        self._items: dict[str, tuple[float, Any]] = {}

    def get(self, key: str, default: Any = None) -> Any:
        now = time.time()
        with self._lock:
            item = self._items.get(key)
            if item is None:
                return default
            expire_at, value = item
            if expire_at <= now:
                self._items.pop(key, None)
                return default
            return value

    def set(self, key: str, value: Any, ttl: float | None = None) -> None:
        life = self._ttl if ttl is None else max(0.0, float(ttl))
        with self._lock:
            self._items[key] = (time.time() + life, value)

    def clear_expired(self) -> int:
        now = time.time()
        with self._lock:
            expired = [key for key, (expire_at, _) in self._items.items() if expire_at <= now]
            for key in expired:
                self._items.pop(key, None)
        return len(expired)


class AuditLog:
    """JSONL 追加审计日志：一行一条，便于 grep 与归档。"""

    def __init__(self, path: str | os.PathLike[str]) -> None:
        self.path = Path(path)
        self._lock = threading.Lock()

    def write(self, action: str, detail: str = "", user: str = "system") -> None:
        record = {
            "at": time.time(),
            "action": action,
            "detail": detail,
            "user": user,
        }
        line = json.dumps(record, ensure_ascii=False)
        with self._lock:
            self.path.parent.mkdir(parents=True, exist_ok=True)
            with self.path.open("a", encoding="utf-8") as handle:
                handle.write(line + "\n")

    def tail(self, limit: int = 50) -> list[dict[str, Any]]:
        with self._lock:
            try:
                lines = self.path.read_text(encoding="utf-8").splitlines()
            except (FileNotFoundError, OSError):
                return []
        rows: list[dict[str, Any]] = []
        for line in lines[-max(0, int(limit)):]:
            try:
                item = json.loads(line)
            except json.JSONDecodeError:
                continue
            if isinstance(item, dict):
                rows.append(item)
        return rows
