use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// 与 Python 原版一致的配置缓存：所有设置项自动保存，重启后恢复。
#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AppConfig {
    pub theme: String,
    pub language: String,
    pub sidebar_collapsed: bool,
    pub animation_mode: String,
    pub render_backend: String,
    pub show_tray: bool,
    pub show_desktop_monitor: bool,
    pub show_taskbar_monitor: bool,
    pub threshold_alert: bool,
    pub start_at_launch: bool,
    pub history_range: u32,
    pub agent_preset: usize,
    pub agent_endpoint: String,
    pub agent_api_key: String,
    pub agent_model: String,
    pub agent_profile: String,
    pub agent_compare_mode: bool,
    pub agent_compare_models: Vec<String>,
    pub window_width: f32,
    pub window_height: f32,
    /// 组件页选项（托盘 / 浮窗 / 任务栏 / 阈值），统一按 key 存储字符串。
    pub component_prefs: std::collections::BTreeMap<String, String>,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            theme: "dark-anime".to_owned(),
            language: "zh".to_owned(),
            sidebar_collapsed: false,
            animation_mode: "均衡（30 帧/秒）".to_owned(),
            render_backend: "auto".to_owned(),
            show_tray: true,
            show_desktop_monitor: false,
            show_taskbar_monitor: false,
            threshold_alert: true,
            start_at_launch: false,
            history_range: 60,
            agent_preset: 0,
            agent_endpoint: "http://127.0.0.1:1234/v1".to_owned(),
            agent_api_key: String::new(),
            agent_model: String::new(),
            agent_profile: "platform_ops".to_owned(),
            agent_compare_mode: false,
            agent_compare_models: Vec::new(),
            window_width: 1680.0,
            window_height: 1038.0,
            component_prefs: std::collections::BTreeMap::new(),
        }
    }
}

pub fn config_dir() -> PathBuf {
    std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
        .join("XiaosiPlatform")
}

pub fn config_path() -> PathBuf {
    config_dir().join("config.json")
}

impl AppConfig {
    pub fn load() -> Self {
        std::fs::read_to_string(config_path())
            .ok()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default()
    }

    pub fn save(&self) {
        let _ = std::fs::create_dir_all(config_dir());
        if let Ok(text) = serde_json::to_string_pretty(self) {
            let _ = std::fs::write(config_path(), text);
        }
    }
}
