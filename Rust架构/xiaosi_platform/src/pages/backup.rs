// SPDX-License-Identifier: MIT
// Copyright (c) 2026 小思分布式人工智能平台
use crate::app::XiaosiApp;
use crate::backup;
use crate::theme::Theme;
use crate::ui::widgets::{self, card};
use egui::{vec2, Align2, FontId, Margin, Rounding, Sense, Stroke, Ui};
use std::path::{Path, PathBuf};

impl XiaosiApp {
    pub(crate) fn page_backup(&mut self, ui: &mut Ui) {
        let theme = self.theme.clone();
        widgets::page_header(ui, &theme, "备份与还原", "系统与数据备份 · 一键还原");

        // ===== 创建备份 =====
        card(ui, &theme, |ui| {
            ui.set_width(ui.available_width());
            ui.label(
                egui::RichText::new("创建备份")
                    .size(13.0)
                    .strong()
                    .color(theme.text),
            );
            ui.add_space(8.0);

            let mut browse_src = false;
            ui.horizontal(|ui| {
                glyph_chip(ui, &theme, "源");
                ui.add_space(2.0);
                ui.vertical(|ui| {
                    ui.label(
                        egui::RichText::new("备份源")
                            .size(12.0)
                            .color(theme.text),
                    );
                    ui.label(
                        egui::RichText::new("要打包的目录")
                            .size(10.0)
                            .color(theme.secondary),
                    );
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if widgets::pill_button(ui, &theme, "浏览", false, Some(66.0)).clicked() {
                        browse_src = true;
                    }
                    ui.add_sized(
                        [360.0, 28.0],
                        egui::TextEdit::singleline(&mut self.backup.src),
                    );
                });
            });
            if browse_src {
                self.pick_backup_dir(true);
            }

            ui.add_space(6.0);
            let mut browse_dst = false;
            ui.horizontal(|ui| {
                glyph_chip(ui, &theme, "存");
                ui.add_space(2.0);
                ui.vertical(|ui| {
                    ui.label(
                        egui::RichText::new("备份到")
                            .size(12.0)
                            .color(theme.text),
                    );
                    ui.label(
                        egui::RichText::new("ZIP 备份文件的保存位置")
                            .size(10.0)
                            .color(theme.secondary),
                    );
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if widgets::pill_button(ui, &theme, "浏览", false, Some(66.0)).clicked() {
                        browse_dst = true;
                    }
                    ui.add_sized(
                        [360.0, 28.0],
                        egui::TextEdit::singleline(&mut self.backup.dst),
                    );
                });
            });
            if browse_dst {
                self.pick_backup_dir(false);
            }

            ui.add_space(10.0);
            let mut start = false;
            ui.horizontal(|ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if widgets::pill_button(ui, &theme, "开始备份", true, Some(110.0)).clicked() {
                        start = true;
                    }
                    if self.backup.busy {
                        ui.label(
                            egui::RichText::new("正在执行…")
                                .size(10.0)
                                .color(theme.warning),
                        );
                    }
                });
            });
            if start {
                self.start_backup_task();
            }
        });

        ui.add_space(8.0);

        // ===== 还原备份 =====
        card(ui, &theme, |ui| {
            ui.set_width(ui.available_width());
            ui.label(
                egui::RichText::new("还原备份")
                    .size(13.0)
                    .strong()
                    .color(theme.text),
            );
            ui.add_space(8.0);

            let mut pick_file = false;
            ui.horizontal(|ui| {
                glyph_chip(ui, &theme, "还");
                ui.add_space(2.0);
                ui.vertical(|ui| {
                    ui.label(
                        egui::RichText::new("备份文件")
                            .size(12.0)
                            .color(theme.text),
                    );
                    ui.label(
                        egui::RichText::new("选择要还原的 ZIP 文件")
                            .size(10.0)
                            .color(theme.secondary),
                    );
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if widgets::pill_button(ui, &theme, "选择", false, Some(66.0)).clicked() {
                        pick_file = true;
                    }
                    ui.add_sized(
                        [360.0, 28.0],
                        egui::TextEdit::singleline(&mut self.backup.restore_file),
                    );
                });
            });
            if pick_file {
                self.pick_restore_file();
            }

            ui.add_space(10.0);
            let mut restore = false;
            ui.horizontal(|ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if widgets::pill_button(ui, &theme, "开始还原", true, Some(110.0)).clicked() {
                        restore = true;
                    }
                });
            });
            if restore {
                self.start_restore_task();
            }
        });

        ui.add_space(8.0);

        // ===== 操作日志 =====
        card(ui, &theme, |ui| {
            ui.set_width(ui.available_width());
            ui.label(
                egui::RichText::new("操作日志")
                    .size(13.0)
                    .strong()
                    .color(theme.text),
            );
            ui.add_space(6.0);
            egui::Frame::none()
                .fill(theme.input_bg)
                .stroke(Stroke::new(1.0, theme.border))
                .rounding(Rounding::same(6.0))
                .inner_margin(Margin::same(10.0))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    egui::ScrollArea::vertical()
                        .id_salt("backup_log")
                        .max_height(220.0)
                        .auto_shrink([false, false])
                        .stick_to_bottom(true)
                        .show(ui, |ui| {
                            if self.backup.log.is_empty() {
                                ui.label(
                                    egui::RichText::new("备份与还原的进度将显示在这里")
                                        .size(10.0)
                                        .color(theme.secondary),
                                );
                                return;
                            }
                            for line in &self.backup.log {
                                let color = if line.contains('×') {
                                    theme.error
                                } else if line.contains('√') {
                                    theme.success
                                } else {
                                    theme.text
                                };
                                ui.label(
                                    egui::RichText::new(line)
                                        .size(10.0)
                                        .monospace()
                                        .color(color),
                                );
                            }
                        });
                });
        });
    }

    fn pick_backup_dir(&mut self, is_src: bool) {
        let (title, current) = if is_src {
            ("选择备份源目录", self.backup.src.clone())
        } else {
            ("选择备份目标目录", self.backup.dst.clone())
        };
        if let Some(path) = backup::pick_directory(title, &current) {
            if is_src {
                self.backup.src = path;
            } else {
                self.backup.dst = path;
            }
        }
    }

    fn pick_restore_file(&mut self) {
        let initial = self.backup.dst.clone();
        if let Some(path) = backup::pick_backup_file("选择备份文件", &initial) {
            self.backup.restore_file = path;
        }
    }

    fn start_backup_task(&mut self) {
        let src = self.backup.src.trim().to_owned();
        let dst = self.backup.dst.trim().to_owned();
        if src.is_empty() || dst.is_empty() {
            self.toast("请选择备份源和目标");
            return;
        }
        if self.backup.busy {
            self.toast("任务进行中，请稍候");
            return;
        }
        if !Path::new(&src).is_dir() {
            self.toast("备份源目录不存在");
            return;
        }
        self.backup.busy = true;
        backup::start_backup(self.worker_tx.clone(), src, dst);
        self.toast("已开始备份");
    }

    fn start_restore_task(&mut self) {
        let file = self.backup.restore_file.trim().to_owned();
        if file.is_empty() || !Path::new(&file).is_file() {
            self.toast("请选择备份文件");
            return;
        }
        if self.backup.busy {
            self.toast("任务进行中，请稍候");
            return;
        }
        let initial = PathBuf::from(&file)
            .parent()
            .map(|path| path.to_string_lossy().into_owned())
            .unwrap_or_else(|| self.backup.dst.clone());
        let Some(target) = backup::pick_directory("还原到", &initial) else {
            return;
        };
        self.backup.busy = true;
        backup::start_restore(self.worker_tx.clone(), file, target);
        self.toast("已开始还原");
    }
}

/// 左端的小字图标底板，与原版设置行的 "源 / 存 / 还" 标识一致。
fn glyph_chip(ui: &mut Ui, theme: &Theme, glyph: &str) {
    let (rect, _) = ui.allocate_exact_size(vec2(26.0, 26.0), Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(rect, Rounding::same(7.0), widgets::alpha(theme.accent, 26));
    painter.text(
        rect.center(),
        Align2::CENTER_CENTER,
        glyph,
        FontId::proportional(11.0),
        theme.accent_soft,
    );
}
