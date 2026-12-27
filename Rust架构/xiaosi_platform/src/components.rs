// SPDX-License-Identifier: MIT
// Copyright (c) 2026 小思分布式人工智能平台
use crate::monitor::Snapshot;
use std::collections::BTreeMap;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ComponentSection {
    Tray,
    Desktop,
    Taskbar,
    Thresholds,
    More,
}

impl ComponentSection {
    pub const ALL: [ComponentSection; 5] = [
        ComponentSection::Tray,
        ComponentSection::Desktop,
        ComponentSection::Taskbar,
        ComponentSection::Thresholds,
        ComponentSection::More,
    ];

    pub fn glyph(self) -> &'static str {
        match self {
            ComponentSection::Tray => "盘",
            ComponentSection::Desktop => "窗",
            ComponentSection::Taskbar => "栏",
            ComponentSection::Thresholds => "限",
            ComponentSection::More => "库",
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            ComponentSection::Tray => "托盘",
            ComponentSection::Desktop => "桌面监控",
            ComponentSection::Taskbar => "任务栏监控",
            ComponentSection::Thresholds => "阈值",
            ComponentSection::More => "更多组件",
        }
    }
}

pub struct ComponentsState {
    pub active: ComponentSection,
    pub show_tune_taskbar: bool,
}

impl Default for ComponentsState {
    fn default() -> Self {
        Self {
            active: ComponentSection::Tray,
            show_tune_taskbar: false,
        }
    }
}

pub fn pref_bool(prefs: &BTreeMap<String, String>, key: &str, default: bool) -> bool {
    match prefs.get(key).map(String::as_str) {
        Some("true") => true,
        Some("false") => false,
        _ => default,
    }
}

pub fn pref_text(prefs: &BTreeMap<String, String>, key: &str, default: &str) -> String {
    prefs
        .get(key)
        .cloned()
        .unwrap_or_else(|| default.to_owned())
}

/// 「显示的读数」分组，与原版 COMPONENT_READING_GROUPS 一一对应。
pub const READING_GROUPS: &[(&str, &[(&str, &str, bool)])] = &[
    (
        "处理器",
        &[
            ("CPU 利用率", "reading_cpu_util", true),
            ("CPU 温度", "reading_cpu_temp", true),
            ("CPU 频率", "reading_cpu_freq", false),
            ("CPU 功耗", "reading_cpu_power", false),
        ],
    ),
    (
        "内存",
        &[
            ("占比", "reading_mem_percent", true),
            ("用量", "reading_mem_used", false),
        ],
    ),
    (
        "每块 GPU",
        &[
            ("利用率", "reading_gpu_util", true),
            ("温度", "reading_gpu_temp", true),
            ("显存", "reading_gpu_mem", true),
            ("频率", "reading_gpu_clock", false),
            ("功耗", "reading_gpu_power", false),
            ("风扇", "reading_gpu_fan", false),
        ],
    ),
    (
        "磁盘",
        &[
            ("读写速度", "reading_disk_rate", true),
            ("活动时间", "reading_disk_active", false),
            ("温度", "reading_disk_temp", false),
        ],
    ),
    ("网卡", &[("收发速率", "reading_net_rate", true)]),
    (
        "其他",
        &[
            ("电量", "reading_battery", false),
            ("正常运行时间", "reading_uptime", false),
        ],
    ),
];

/// 任务栏读数可勾选的项（原版「调整各项」）。
pub const TASKBAR_ITEMS: &[(&str, &str, bool)] = &[
    ("利用率", "taskbar_item_util", true),
    ("温度", "taskbar_item_temp", true),
    ("频率", "taskbar_item_clock", false),
    ("功耗", "taskbar_item_power", false),
    ("显存", "taskbar_item_mem", false),
    ("风扇", "taskbar_item_fan", false),
    ("读写速度", "taskbar_item_disk", true),
    ("收发速率", "taskbar_item_net", true),
];

/// 阈值表：读数名称、key、偏高默认值、严重默认值。
pub const THRESHOLD_ROWS: &[(&str, &str, &str, &str)] = &[
    ("CPU 利用率", "cpu_util", "80", "95"),
    ("CPU 温度", "cpu_temp", "80", "95"),
    ("内存 占比", "mem_percent", "80", "95"),
    ("GPU 利用率", "gpu_util", "80", "95"),
    ("GPU 温度", "gpu_temp", "80", "95"),
    ("GPU 显存", "gpu_mem", "80", "95"),
];

pub const HOLD_OPTIONS: &[&str] = &["立即", "持续 5 秒", "持续 10 秒", "持续 30 秒"];

/// 阈值表「当前」列：直接取最近一次监控采样。
pub fn current_readings(snapshot: &Snapshot) -> BTreeMap<&'static str, String> {
    let mut readings = BTreeMap::new();
    readings.insert("cpu_util", format!("{:.0}%", snapshot.cpu_usage));
    readings.insert("cpu_temp", "—".to_owned());
    readings.insert("mem_percent", format!("{:.0}%", snapshot.mem_percent()));
    match &snapshot.gpu {
        Some(gpu) => {
            readings.insert("gpu_util", format!("{:.0}%", gpu.utilization));
            readings.insert("gpu_temp", format!("{:.0} °C", gpu.temp));
            readings.insert(
                "gpu_mem",
                format!(
                    "{:.1} / {:.1} GB",
                    gpu.mem_used as f64 / 1_073_741_824.0,
                    gpu.mem_total as f64 / 1_073_741_824.0
                ),
            );
        }
        None => {
            readings.insert("gpu_util", "—".to_owned());
            readings.insert("gpu_temp", "—".to_owned());
            readings.insert("gpu_mem", "—".to_owned());
        }
    }
    readings
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_prefs_with_defaults() {
        let mut prefs = BTreeMap::new();
        prefs.insert("desktop_opacity".to_owned(), "70%".to_owned());
        prefs.insert("desktop_topmost".to_owned(), "false".to_owned());
        assert_eq!(pref_text(&prefs, "desktop_opacity", "80%"), "70%");
        assert_eq!(pref_text(&prefs, "missing", "默认"), "默认");
        assert!(!pref_bool(&prefs, "desktop_topmost", true));
        assert!(pref_bool(&prefs, "missing", true));
        assert!(!pref_bool(&prefs, "missing", false));
    }

    #[test]
    fn sections_cover_original_titles() {
        let titles: Vec<&str> = ComponentSection::ALL
            .iter()
            .map(|section| section.title())
            .collect();
        assert_eq!(
            titles,
            vec!["托盘", "桌面监控", "任务栏监控", "阈值", "更多组件"]
        );
    }

    #[test]
    fn derives_current_readings_from_snapshot() {
        let mut snapshot = Snapshot::default();
        snapshot.cpu_usage = 42.4;
        snapshot.mem_total = 100;
        snapshot.mem_used = 55;
        let readings = current_readings(&snapshot);
        assert_eq!(readings.get("cpu_util").map(String::as_str), Some("42%"));
        assert_eq!(readings.get("mem_percent").map(String::as_str), Some("55%"));
        assert_eq!(readings.get("gpu_util").map(String::as_str), Some("—"));
    }
}
