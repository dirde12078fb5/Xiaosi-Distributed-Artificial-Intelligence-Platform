"""GEN 架构底座国际化：中英文文案与语言偏好。

底座保持自包含，不依赖仓库根目录模块；语言偏好保存在 GEN架构/语言配置.json，
也可用环境变量 XIAOSI_LANG 临时覆盖。
"""

from __future__ import annotations

import json
import os
from pathlib import Path

CONFIG_PATH = Path(__file__).resolve().parents[1] / "语言配置.json"

TRANSLATIONS: dict[str, dict[str, str]] = {
    "zh": {
        "lang_name": "中文",
        "lang_switch": "English",
        "window_title": "Generation 5 架构（第五代GEN架构）· 演示外壳",
        "header_title": "Generation 5 架构（第五代GEN架构）",
        "header_subtitle": "契约 · 总线 · 运行时 · 最小外壳",
        "metric_cpu": "CPU",
        "metric_mem": "内存",
        "metric_net": "网络",
        "sidebar_modules": "模块",
        "status_ready": "就绪",
        "status_current": "当前页面：{title}",
        "page_build_failed": "页面构建失败，详情见日志。",
        "page_demo_home": "首页",
        "page_demo_about": "关于底座",
        "home_title": "Generation 5 架构底座（第五代GEN架构）",
        "home_desc": "这里只有契约与装配，平台核心实现不随底座发布。",
        "home_snapshot_card": "采样快照（独立线程产出，每秒一条）",
        "home_waiting": "等待采样…",
        "home_job_card": "后台任务",
        "home_job_idle": "尚未运行",
        "home_job_run": "运行一次后台任务",
        "home_job_hint": "工作线程只返回结果，界面更新统一由 ModuleContext.post 投递。",
        "home_render": "seq={seq}  CPU {cpu:5.1f}%  内存 {mem:5.1f}%  网络 {net:5.1f} MB/s",
        "job_running": "后台任务执行中…",
        "job_done": "后台任务完成：{time}",
        "job_failed": "后台任务失败：{error}",
        "about_title": "开放边界",
        "about_desc": "底座只保留「契约 + 装配 + 最小演示」，核心实现留在平台内部。",
        "about_opened_title": "本目录包含",
        "about_opened_body": "模块契约、消息总线、运行时、存储最小实现、最小外壳、演示采样器",
        "about_closed_title": "本目录不包含",
        "about_closed_body": (
            "GPU 光栅内核、NVML / PDH / DXGI 采集实现、\n"
            "Agent 分发与 NAS 服务实现、业务页面与工具入口。"
        ),
        "headless_snapshot": (
            "[GEN5 底座] 快照 {count} 条 · seq={seq} · "
            "CPU {cpu:.1f}% · 内存 {mem:.1f}% · 网络 {net:.1f} MB/s"
        ),
        "headless_passed": "[GEN5 底座] 自检通过：注册表、采样线程、消息总线、生命周期均正常。",
        "headless_failed": "底座自检失败：没有收到足够的采样快照",
        "cli_desc": "Generation 5 架构（第五代GEN架构）底座演示",
        "cli_headless": "不打开窗口，跑一次自检",
        "cli_seconds": "自检最长等待秒数",
        "cli_lang": "界面语言 / UI language",
        "run_hint": "请在 GEN架构 目录下运行：python -m gen_base.demo",
    },
    "en": {
        "lang_name": "English",
        "lang_switch": "中文",
        "window_title": "Generation 5 Architecture · Demo Shell",
        "header_title": "Generation 5 Architecture",
        "header_subtitle": "Contracts · Bus · Runtime · Minimal Shell",
        "metric_cpu": "CPU",
        "metric_mem": "Memory",
        "metric_net": "Network",
        "sidebar_modules": "Modules",
        "status_ready": "Ready",
        "status_current": "Current page: {title}",
        "page_build_failed": "Failed to build page. See logs for details.",
        "page_demo_home": "Home",
        "page_demo_about": "About Base",
        "home_title": "Generation 5 Architecture Base",
        "home_desc": "Only contracts and assembly live here; core platform code is not included.",
        "home_snapshot_card": "Sampling snapshot (produced by a dedicated thread, once per second)",
        "home_waiting": "Waiting for samples...",
        "home_job_card": "Background job",
        "home_job_idle": "Not run yet",
        "home_job_run": "Run background job",
        "home_job_hint": "Worker threads only return results; UI updates go through ModuleContext.post.",
        "home_render": "seq={seq}  CPU {cpu:5.1f}%  Memory {mem:5.1f}%  Network {net:5.1f} MB/s",
        "job_running": "Background job running...",
        "job_done": "Background job finished: {time}",
        "job_failed": "Background job failed: {error}",
        "about_title": "Open Boundaries",
        "about_desc": "The base keeps only contracts, assembly and a minimal demo; core code stays internal.",
        "about_opened_title": "Included in this directory",
        "about_opened_body": (
            "Module contracts, message bus, runtime, minimal storage, minimal shell, demo sampler"
        ),
        "about_closed_title": "Not included in this directory",
        "about_closed_body": (
            "GPU raster kernels, NVML / PDH / DXGI collectors,\n"
            "Agent dispatch and NAS services, business pages and tool entries."
        ),
        "headless_snapshot": (
            "[GEN5 base] {count} snapshots · seq={seq} · "
            "CPU {cpu:.1f}% · Memory {mem:.1f}% · Network {net:.1f} MB/s"
        ),
        "headless_passed": (
            "[GEN5 base] Self-check passed: registry, sampler thread, message bus and lifecycle OK."
        ),
        "headless_failed": "Base self-check failed: not enough sampling snapshots received",
        "cli_desc": "Generation 5 Architecture base demo",
        "cli_headless": "Run a self-check without opening a window",
        "cli_seconds": "Maximum seconds to wait for the self-check",
        "cli_lang": "Interface language / 界面语言",
        "run_hint": "Run from the GEN架构 directory: python -m gen_base.demo",
    },
}


class I18n:
    """中英文翻译器，支持语言持久化与切换回调。"""

    def __init__(self, default: str = "zh", config_path: Path | str | None = None) -> None:
        self._config_path = Path(config_path) if config_path else CONFIG_PATH
        self._callbacks: list = []
        self.lang = self._load(default)

    def _load(self, default: str) -> str:
        code = os.environ.get("XIAOSI_LANG", "").strip().lower()
        if code not in ("zh", "en"):
            try:
                data = json.loads(self._config_path.read_text(encoding="utf-8"))
                code = str(data.get("language", "")).strip().lower()
            except Exception:
                code = ""
        if code.startswith("en"):
            return "en"
        if code.startswith("zh"):
            return "zh"
        return default if default in ("zh", "en") else "zh"

    def save(self) -> None:
        try:
            self._config_path.write_text(
                json.dumps({"language": self.lang}, ensure_ascii=False, indent=2),
                encoding="utf-8",
            )
        except Exception:
            pass

    def set(self, lang: str) -> None:
        code = "en" if str(lang).strip().lower().startswith("en") else "zh"
        if code == self.lang:
            return
        self.lang = code
        self.save()
        for callback in list(self._callbacks):
            try:
                callback()
            except Exception:
                pass

    def toggle(self) -> None:
        self.set("en" if self.lang == "zh" else "zh")

    def on_change(self, callback) -> None:
        self._callbacks.append(callback)

    def has(self, key: str) -> bool:
        return key in TRANSLATIONS.get(self.lang, {}) or key in TRANSLATIONS["zh"]

    def t(self, key: str, **params) -> str:
        table = TRANSLATIONS.get(self.lang, {})
        text = table.get(key)
        if text is None:
            text = TRANSLATIONS["zh"].get(key, key)
        if params:
            try:
                text = text.format(**params)
            except (KeyError, IndexError, ValueError):
                pass
        return text
