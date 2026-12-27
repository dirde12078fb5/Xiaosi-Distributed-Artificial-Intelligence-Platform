// SPDX-License-Identifier: MIT
// Copyright (c) 2026 小思分布式人工智能平台
use crate::app::XiaosiApp;
use crate::ui::widgets::{self, alpha, card};
use egui::{vec2, Rounding, Sense, Ui};

struct ModuleStatus {
    name: &'static str,
    status: u8, // 0 已移植 / 1 移植中 / 2 规划中
}

impl XiaosiApp {
    pub(crate) fn page_about(&mut self, ui: &mut Ui) {
        let theme = self.theme.clone();
        widgets::page_header(
            ui,
            &theme,
            self.i18n.t("page_about_title"),
            self.i18n.t("page_about_sub"),
        );

        card(ui, &theme, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                let (rect, _) = ui.allocate_exact_size(vec2(64.0, 64.0), Sense::hover());
                ui.painter()
                    .rect_filled(rect, Rounding::same(14.0), theme.accent);
                ui.painter().text(
                    rect.center(),
                    egui::Align2::CENTER_CENTER,
                    "思",
                    egui::FontId::proportional(30.0),
                    theme.accent_fg,
                );
                ui.add_space(12.0);
                ui.vertical(|ui| {
                    ui.label(
                        egui::RichText::new(self.i18n.t("app_title"))
                            .size(18.0)
                            .strong()
                            .color(theme.text),
                    );
                    ui.label(
                        egui::RichText::new(self.i18n.t("version"))
                            .size(11.0)
                            .color(theme.secondary),
                    );
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        for tag in ["Rust", "eframe / egui", "sysinfo", "nvidia-smi"] {
                            widgets::chip(ui, theme.accent_soft, tag);
                        }
                    });
                });
            });
            ui.add_space(10.0);
            ui.label(
                egui::RichText::new(
                    "由 Python 版「小思分布式人工智能™ 多功能平台 12 Ultra X3D RTX Spark」逐步移植，\
                     保持 Argus 风格界面与 Windows 11 交互逻辑。",
                )
                .size(11.5)
                .color(theme.secondary),
            );
        });

        ui.add_space(8.0);

        card(ui, &theme, |ui| {
            ui.set_width(ui.available_width());
            ui.label(
                egui::RichText::new(self.i18n.t("port_status"))
                    .size(13.0)
                    .strong()
                    .color(theme.text),
            );
            ui.add_space(8.0);

            let modules = [
                ModuleStatus { name: "UI 骨架 / 主题系统 / 导航", status: 0 },
                ModuleStatus { name: "顶部实时指标带", status: 0 },
                ModuleStatus { name: "硬件检测（CPU / 内存 / 磁盘 / 网络 / GPU）", status: 0 },
                ModuleStatus { name: "性能页（30fps 波形 / 每核负载）", status: 0 },
                ModuleStatus { name: "进程列表", status: 0 },
                ModuleStatus { name: "核心功能（GPU 监控 / 35 个工具入口）", status: 0 },
                ModuleStatus { name: "Agent 智能体（连接 / 模型列表 / 流式对话 / 思考块）", status: 0 },
                ModuleStatus { name: "设置持久化 / 中英双语", status: 0 },
                ModuleStatus { name: "Agent 模型加载 / 模型下载 / 服务分发", status: 0 },
                ModuleStatus { name: "超级网络PRO（网络信息 / HTTP 文件服务 / 日志）", status: 0 },
                ModuleStatus { name: "服务管理（枚举 / 搜索 / 启停）", status: 0 },
                ModuleStatus { name: "启动项管理（注册表 / 启动文件夹）", status: 0 },
                ModuleStatus { name: "连接管理（TCP/UDP / 结束进程）", status: 0 },
                ModuleStatus { name: "历史曲线（1 / 5 / 15 分钟）", status: 0 },
                ModuleStatus { name: "NAS 服务（HTTP/HTTPS/FTP · 四档权限 · 账号 · 访问记录）", status: 0 },
                ModuleStatus { name: "远程管理（服务器列表 / SSH 终端 / 命令 / 指标）", status: 0 },
                ModuleStatus { name: "网络 PRO 的 HTTPS / FTP / P2P 服务", status: 1 },
                ModuleStatus { name: "Agent 多模态图片消息", status: 1 },
                ModuleStatus { name: "NAS 服务（HTTP / HTTPS / FTP）", status: 1 },
                ModuleStatus { name: "服务 / 启动 / 连接 / 历史", status: 1 },
                ModuleStatus { name: "远程管理 / 文件管理 / 备份 / 安全", status: 1 },
                ModuleStatus { name: "开发工具 / 组件", status: 1 },
                ModuleStatus { name: "CUDA / GPU 渲染后端", status: 0 },
                ModuleStatus { name: "安装包 / 图标资源 / CLI", status: 2 },
            ];

            egui::Grid::new("port_status_grid")
                .num_columns(2)
                .spacing([16.0, 8.0])
                .show(ui, |ui| {
                    for module in modules {
                        ui.label(
                            egui::RichText::new(module.name)
                                .size(11.5)
                                .color(theme.text),
                        );
                        let (label, color) = match module.status {
                            0 => (self.i18n.t("status_done"), theme.success),
                            1 => (self.i18n.t("status_wip"), theme.warning),
                            _ => (self.i18n.t("status_todo"), theme.secondary),
                        };
                        widgets::chip(ui, color, label);
                        ui.end_row();
                    }
                });

            ui.add_space(8.0);
            let current = crate::theme::variant_label(&self.cfg.theme, self.i18n.lang == crate::i18n::Lang::Zh);
            ui.label(
                egui::RichText::new(format!(
                    "{}: {} · {}",
                    self.i18n.t("tech_stack"),
                    "Rust 2021 + eframe 0.29",
                    current
                ))
                .size(10.5)
                .color(theme.secondary),
            );
        });

        ui.add_space(8.0);
        card(ui, &theme, |ui| {
            ui.set_width(ui.available_width());
            ui.label(
                egui::RichText::new("数据采集口径")
                    .size(13.0)
                    .strong()
                    .color(theme.text),
            );
            ui.add_space(4.0);
            ui.label(
                egui::RichText::new(
                    "CPU / 内存 / 磁盘 / 网络：sysinfo 每秒采样；GPU：nvidia-smi 查询，\
                     与 Windows 任务管理器保持同源口径，不依赖网络连接。",
                )
                .size(11.0)
                .color(theme.secondary),
            );
            let _ = alpha(theme.accent, 10);
        });
    }
}
