// SPDX-License-Identifier: MIT
// Copyright (c) 2026 小思分布式人工智能平台
mod agent;
mod app;
mod backup;
mod components;
mod config;
mod connections;
mod devtools;
mod file_manager;
mod ftp;
mod i18n;
mod monitor;
mod nas;
mod netpro;
mod pages;
mod remote;
mod security;
mod services;
mod startup;
mod theme;
mod ui;

use app::XiaosiApp;
use std::sync::Arc;

/// 通知 NVIDIA 驱动优先使用高性能独立显卡（Optimus 官方机制）。
#[no_mangle]
pub static NvOptimusEnablement: u32 = 0x0000_0001;

fn main() -> eframe::Result<()> {
    #[allow(deprecated)]
    let _ = rustls::crypto::ring::default_provider().install_default();
    let cfg = config::AppConfig::load();
    let mut viewport = egui::ViewportBuilder::default()
        .with_inner_size([1360.0, 868.0])
        .with_min_inner_size([980.0, 620.0])
        .with_position([80.0, 40.0])
        .with_title("小思分布式人工智能™ 多功能平台 12 Ultra X3D RTX Spark (Rust)");
    if let Some(icon) = load_icon() {
        viewport = viewport.with_icon(Arc::new(icon));
    }
    let options = eframe::NativeOptions {
        viewport,
        hardware_acceleration: hardware_acceleration_for(&cfg.render_backend),
        ..Default::default()
    };

    eframe::run_native(
        "xiaosi_platform",
        options,
        Box::new(|cc| Ok(Box::new(XiaosiApp::new(cc)))),
    )
}

/// 渲染后端选项映射：cuda 强制硬件 GPU 加速，cpu 允许软件回退。
fn hardware_acceleration_for(backend: &str) -> eframe::HardwareAcceleration {
    match backend {
        "cuda" => eframe::HardwareAcceleration::Required,
        "cpu" => eframe::HardwareAcceleration::Off,
        _ => eframe::HardwareAcceleration::Preferred,
    }
}

/// 统一使用项目指定的 xiao-si.ico 作为窗口图标。
fn load_icon() -> Option<egui::IconData> {
    let bytes = include_bytes!("../assets/xiao-si.ico");
    let image = image::load_from_memory_with_format(bytes, image::ImageFormat::Ico)
        .ok()?
        .to_rgba8();
    let (width, height) = image.dimensions();
    Some(egui::IconData {
        rgba: image.into_raw(),
        width,
        height,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_render_backend_to_acceleration() {
        assert!(matches!(
            hardware_acceleration_for("cuda"),
            eframe::HardwareAcceleration::Required
        ));
        assert!(matches!(
            hardware_acceleration_for("cpu"),
            eframe::HardwareAcceleration::Off
        ));
        assert!(matches!(
            hardware_acceleration_for("auto"),
            eframe::HardwareAcceleration::Preferred
        ));
        assert!(matches!(
            hardware_acceleration_for("unknown"),
            eframe::HardwareAcceleration::Preferred
        ));
    }
}
