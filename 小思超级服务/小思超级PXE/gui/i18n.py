"""小思超级 PXE 界面国际化：中英文文案与语言偏好。

语言偏好保存在 PXE 目录下的 语言配置.json，可用环境变量 XIAOSI_LANG 临时覆盖。
"""

from __future__ import annotations

import json
import os
from pathlib import Path

CONFIG_PATH = Path(__file__).resolve().parents[1] / "语言配置.json"

TRANSLATIONS: dict[str, dict[str, str]] = {
    "zh": {
        "lang_switch": "English",
        "app_title": "🚀 小思超级PXE - Python跨平台网络安装系统",
        "server_ip": "服务器IP: {ip}",
        "section_control": "🎛️ 服务器控制",
        "btn_start": "▶️ 启动服务器",
        "btn_stop": "⏹️ 停止服务器",
        "status_not_running": "⏸️ 状态: 未运行",
        "status_stopped": "⏸️ 状态: 已停止",
        "status_running": "✅ 状态: 运行中",
        "tab_network": "🌐 网络配置",
        "tab_server": "📊 服务器状态",
        "tab_boot": "📋 启动菜单",
        "tab_about": "ℹ️ 关于",
        "label_select_nic": "选择网卡接口",
        "label_nic": "网卡:",
        "btn_refresh_nics": "🔄 刷新网卡列表",
        "section_dhcp": "DHCP服务器配置",
        "chk_dhcp": "启用DHCP服务",
        "label_server_ip": "服务器IP:",
        "label_dhcp_start": "DHCP起始IP:",
        "label_dhcp_end": "DHCP结束IP:",
        "label_subnet": "子网掩码:",
        "label_gateway": "网关:",
        "section_tftp_http": "TFTP/HTTP配置",
        "chk_tftp": "启用TFTP服务",
        "chk_http": "启用HTTP服务",
        "label_http_port": "HTTP端口:",
        "btn_save_config": "💾 保存配置",
        "btn_reload_config": "🔄 重新加载",
        "section_service_status": "服务状态监控",
        "svc_dhcp": "🌐 DHCP服务\n端口: 67",
        "svc_tftp": "📁 TFTP服务\n端口: 69",
        "svc_http": "🌍 HTTP服务\n端口: 8080",
        "status_disabled": "已禁用",
        "status_enabled": "已启用",
        "status_service_running": "运行中",
        "section_stats": "连接统计",
        "stats_text": "已分配IP: 0\n活跃租约: 0",
        "section_boot_menu": "启动菜单管理",
        "label_current_menu": "当前菜单:",
        "btn_refresh": "🔄 刷新",
        "label_boot_list": "启动项列表:",
        "col_name": "名称",
        "col_type": "类型",
        "btn_add_boot": "➕ 添加启动项",
        "btn_remove_boot": "➖ 删除启动项",
        "about_text": (
            "\n🎯 小思超级PXE\n\n"
            "一个纯Python实现的跨平台网络安装系统\n\n"
            "✨ 功能特点:\n"
            "  • DHCP服务器 - 自动分配IP地址\n"
            "  • TFTP服务器 - 传输启动文件\n"
            "  • HTTP服务器 - 传输大文件和ISO\n"
            "  • 跨平台支持 - Windows/Linux/macOS\n"
            "  • 图形界面 - 友好的操作界面\n\n"
            "📋 版本: 1.0.0\n"
            "👤 开发者: 小思AI助手\n\n"
            "🔗 使用Python标准库，无需额外依赖\n\n"
            "⚠️ 注意:\n"
            "  • 需要管理员/root权限运行\n"
            "  • 确保网络中没有其他DHCP服务器\n"
            "  • 客户端需要支持PXE网络启动\n"
        ),
        "section_log": "📝 运行日志",
        "title_warning": "警告",
        "title_error": "错误",
        "title_success": "成功",
        "title_confirm": "确认",
        "msg_no_interfaces": "未检测到网络接口，请检查网络连接",
        "iface_no_ip": "无IP",
        "iface_none": "未检测到网卡",
        "msg_load_config_failed": "加载配置失败: {err}",
        "msg_config_saved": "✅ 配置已保存",
        "msg_save_config_failed": "保存配置失败: {err}",
        "title_permission": "权限警告",
        "msg_permission": "⚠️ 建议以管理员/root权限运行，否则可能无法绑定低端口",
        "msg_start_failed": "启动服务器失败: {err}",
        "msg_stop_failed": "停止服务器失败: {err}",
        "log_server_error": "服务器出错: {err}",
        "title_add_boot": "添加启动项",
        "label_name": "名称:",
        "label_type": "类型:",
        "label_kernel": "内核文件:",
        "label_initrd": "Initrd文件:",
        "label_append": "内核参数:",
        "label_iso": "ISO路径:",
        "msg_enter_name": "请输入名称",
        "msg_entry_added": "✅ 启动项已添加",
        "msg_entry_add_failed": "添加失败",
        "btn_ok": "✅ 确定",
        "btn_cancel": "❌ 取消",
        "msg_select_entry": "请选择要删除的启动项",
        "msg_confirm_delete": '确定要删除启动项 "{name}" 吗？',
        "msg_entry_deleted": "✅ 启动项已删除",
        "msg_entry_delete_failed": "删除失败",
    },
    "en": {
        "lang_switch": "中文",
        "app_title": "🚀 Xiao Si Super PXE - Cross-platform Network Installer",
        "server_ip": "Server IP: {ip}",
        "section_control": "🎛️ Server Control",
        "btn_start": "▶️ Start Server",
        "btn_stop": "⏹️ Stop Server",
        "status_not_running": "⏸️ Status: Not Running",
        "status_stopped": "⏸️ Status: Stopped",
        "status_running": "✅ Status: Running",
        "tab_network": "🌐 Network",
        "tab_server": "📊 Server Status",
        "tab_boot": "📋 Boot Menu",
        "tab_about": "ℹ️ About",
        "label_select_nic": "Select Network Interface",
        "label_nic": "Interface:",
        "btn_refresh_nics": "🔄 Refresh Interfaces",
        "section_dhcp": "DHCP Server Settings",
        "chk_dhcp": "Enable DHCP service",
        "label_server_ip": "Server IP:",
        "label_dhcp_start": "DHCP Start IP:",
        "label_dhcp_end": "DHCP End IP:",
        "label_subnet": "Subnet Mask:",
        "label_gateway": "Gateway:",
        "section_tftp_http": "TFTP / HTTP Settings",
        "chk_tftp": "Enable TFTP service",
        "chk_http": "Enable HTTP service",
        "label_http_port": "HTTP Port:",
        "btn_save_config": "💾 Save Config",
        "btn_reload_config": "🔄 Reload",
        "section_service_status": "Service Status Monitor",
        "svc_dhcp": "🌐 DHCP Service\nPort: 67",
        "svc_tftp": "📁 TFTP Service\nPort: 69",
        "svc_http": "🌍 HTTP Service\nPort: 8080",
        "status_disabled": "Disabled",
        "status_enabled": "Enabled",
        "status_service_running": "Running",
        "section_stats": "Connection Statistics",
        "stats_text": "Assigned IPs: 0\nActive leases: 0",
        "section_boot_menu": "Boot Menu Management",
        "label_current_menu": "Current menu:",
        "btn_refresh": "🔄 Refresh",
        "label_boot_list": "Boot entries:",
        "col_name": "Name",
        "col_type": "Type",
        "btn_add_boot": "➕ Add Entry",
        "btn_remove_boot": "➖ Remove Entry",
        "about_text": (
            "\n🎯 Xiao Si Super PXE\n\n"
            "A pure-Python cross-platform network installation system\n\n"
            "✨ Features:\n"
            "  • DHCP server - automatically assigns IP addresses\n"
            "  • TFTP server - transfers boot files\n"
            "  • HTTP server - transfers large files and ISOs\n"
            "  • Cross-platform - Windows / Linux / macOS\n"
            "  • GUI - friendly desktop interface\n\n"
            "📋 Version: 1.0.0\n"
            "👤 Developer: Xiao Si AI Assistant\n\n"
            "🔗 Built on the Python standard library, no extra dependencies\n\n"
            "⚠️ Notes:\n"
            "  • Run with administrator / root privileges\n"
            "  • Make sure no other DHCP server exists on the network\n"
            "  • Clients must support PXE network boot\n"
        ),
        "section_log": "📝 Runtime Log",
        "title_warning": "Warning",
        "title_error": "Error",
        "title_success": "Success",
        "title_confirm": "Confirm",
        "msg_no_interfaces": "No network interface detected. Check your network connection.",
        "iface_no_ip": "No IP",
        "iface_none": "No interface detected",
        "msg_load_config_failed": "Failed to load config: {err}",
        "msg_config_saved": "✅ Configuration saved",
        "msg_save_config_failed": "Failed to save config: {err}",
        "title_permission": "Permission Warning",
        "msg_permission": (
            "⚠️ Run as administrator/root, otherwise binding low ports may fail"
        ),
        "msg_start_failed": "Failed to start server: {err}",
        "msg_stop_failed": "Failed to stop server: {err}",
        "log_server_error": "Server error: {err}",
        "title_add_boot": "Add Boot Entry",
        "label_name": "Name:",
        "label_type": "Type:",
        "label_kernel": "Kernel file:",
        "label_initrd": "Initrd file:",
        "label_append": "Kernel arguments:",
        "label_iso": "ISO path:",
        "msg_enter_name": "Please enter a name",
        "msg_entry_added": "✅ Boot entry added",
        "msg_entry_add_failed": "Failed to add entry",
        "btn_ok": "✅ OK",
        "btn_cancel": "❌ Cancel",
        "msg_select_entry": "Select a boot entry to remove",
        "msg_confirm_delete": 'Remove boot entry "{name}"?',
        "msg_entry_deleted": "✅ Boot entry removed",
        "msg_entry_delete_failed": "Failed to remove entry",
    },
}


class I18n:
    """中英文翻译器，支持控件文案绑定与语言切换回调。"""

    def __init__(self, default: str = "zh", config_path: Path | str | None = None) -> None:
        self._config_path = Path(config_path) if config_path else CONFIG_PATH
        self._bindings: list = []
        self._headings: list = []
        self._tabs: list = []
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
        self.apply()

    def toggle(self) -> None:
        self.set("en" if self.lang == "zh" else "zh")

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

    def bind(self, widget, key: str, option: str = "text", **params):
        self._bindings.append((widget, option, key, params))
        try:
            widget.configure(**{option: self.t(key, **params)})
        except Exception:
            pass
        return widget

    def bind_heading(self, tree, column: str, key: str) -> None:
        self._headings.append((tree, column, key))
        try:
            tree.heading(column, text=self.t(key))
        except Exception:
            pass

    def bind_tab(self, notebook, tab, key: str) -> None:
        self._tabs.append((notebook, tab, key))
        try:
            notebook.tab(tab, text=self.t(key))
        except Exception:
            pass

    def on_change(self, callback) -> None:
        self._callbacks.append(callback)

    def apply(self) -> None:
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
        for callback in list(self._callbacks):
            try:
                callback()
            except Exception:
                pass
