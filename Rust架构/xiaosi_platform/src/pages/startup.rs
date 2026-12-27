// SPDX-License-Identifier: MIT
// Copyright (c) 2026 小思分布式人工智能平台
use crate::app::XiaosiApp;
use crate::startup;
use crate::ui::widgets::{self, card};
use egui::{pos2, vec2, Align2, FontId, Rounding, Sense, Ui};
use std::path::PathBuf;

impl XiaosiApp {
    pub(crate) fn page_startup(&mut self, ui: &mut Ui) {
        let theme = self.theme.clone();
        widgets::page_header(ui, &theme, "启动", "开机自动运行的程序与启动文件夹");

        if !self.startup.loaded_once && !self.startup.loading {
            self.startup.loading = true;
            self.startup.loaded_once = true;
            startup::refresh_startup(self.worker_tx.clone());
        }

        // ===== 工具栏 =====
        card(ui, &theme, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new(format!("启动项 {}", self.startup.rows.len()))
                        .size(11.0)
                        .color(theme.text),
                );
                if self.startup.loading {
                    ui.label(
                        egui::RichText::new("刷新中…")
                            .size(10.5)
                            .color(theme.warning),
                    );
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if widgets::pill_button(ui, &theme, "打开启动文件夹", false, Some(120.0))
                        .clicked()
                    {
                        self.open_startup_folder();
                    }
                    if widgets::pill_button(ui, &theme, "打开所在位置", false, Some(110.0))
                        .clicked()
                    {
                        self.open_selected_startup();
                    }
                    if widgets::pill_button(ui, &theme, "刷新", false, Some(72.0)).clicked()
                        && !self.startup.loading
                    {
                        self.startup.loading = true;
                        startup::refresh_startup(self.worker_tx.clone());
                    }
                });
            });
        });

        ui.add_space(8.0);

        // ===== 启动项列表 =====
        let selected = self.startup.selected;
        let rows = self.startup.rows.clone();
        card(ui, &theme, |ui| {
            ui.set_width(ui.available_width());
            let (header, _) = ui.allocate_exact_size(vec2(ui.available_width(), 28.0), Sense::hover());
            let painter = ui.painter();
            painter.rect_filled(header, Rounding::same(6.0), theme.table_header_bg);
            let widths = column_widths(header.width());
            let headers = ["名称", "命令", "位置", "来源"];
            let mut x = header.left() + 12.0;
            for (index, text) in headers.iter().enumerate() {
                painter.text(
                    pos2(x, header.center().y),
                    Align2::LEFT_CENTER,
                    *text,
                    FontId::proportional(11.0),
                    theme.table_header_fg,
                );
                x += widths[index];
            }

            egui::ScrollArea::vertical()
                .id_salt("startup_table")
                .max_height(470.0)
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    if rows.is_empty() {
                        ui.add_space(8.0);
                        ui.label(
                            egui::RichText::new(if self.startup.loading {
                                "正在读取启动项…"
                            } else {
                                "没有发现启动项"
                            })
                            .size(11.0)
                            .color(theme.secondary),
                        );
                        return;
                    }
                    for (index, row) in rows.iter().enumerate() {
                        let (rect, response) =
                            ui.allocate_exact_size(vec2(ui.available_width(), 26.0), Sense::click());
                        if selected == Some(index) {
                            ui.painter()
                                .rect_filled(rect, Rounding::ZERO, theme.accent_light);
                        } else if index % 2 == 1 {
                            ui.painter()
                                .rect_filled(rect, Rounding::ZERO, theme.hover_bg);
                        }
                        let values = [&row.name, &row.command, &row.location, &row.source];
                        let mut x = rect.left() + 12.0;
                        for (column, value) in values.iter().enumerate() {
                            ui.painter().text(
                                pos2(x, rect.center().y),
                                Align2::LEFT_CENTER,
                                value.as_str(),
                                FontId::proportional(11.0),
                                if column == 3 {
                                    theme.secondary
                                } else {
                                    theme.text
                                },
                            );
                            x += widths[column];
                        }
                        if response.clicked() {
                            self.startup.selected = Some(index);
                        }
                        if response.double_clicked() {
                            self.startup.selected = Some(index);
                            self.open_selected_startup();
                        }
                    }
                });

            ui.add_space(4.0);
            ui.label(
                egui::RichText::new("提示：双击启动项可直接打开所在位置；注册表项的值可能包含启动参数。")
                    .size(10.0)
                    .color(theme.secondary),
            );
        });
    }

    fn open_startup_folder(&mut self) {
        let folder = startup::user_startup_folder();
        let _ = std::fs::create_dir_all(&folder);
        startup::open_path(&folder, true);
    }

    fn open_selected_startup(&mut self) {
        let Some(index) = self.startup.selected else {
            self.toast("请先选择一个启动项");
            return;
        };
        let Some(row) = self.startup.rows.get(index).cloned() else {
            return;
        };
        let target = command_target(&row.command);
        if target.exists() {
            let directory = if target.is_dir() {
                target.clone()
            } else {
                target
                    .parent()
                    .map(|parent| parent.to_path_buf())
                    .unwrap_or(target.clone())
            };
            startup::open_path(&directory, true);
        } else {
            self.toast(row.command.clone());
        }
    }
}

fn command_target(command: &str) -> PathBuf {
    let trimmed = command.trim();
    if let Some(rest) = trimmed.strip_prefix('"') {
        if let Some(end) = rest.find('"') {
            return PathBuf::from(&rest[..end]);
        }
    }
    let token = trimmed.split(" /").next().unwrap_or(trimmed);
    let token = token.split(" -").next().unwrap_or(token);
    PathBuf::from(token.trim())
}

fn column_widths(total: f32) -> [f32; 4] {
    let name = 200.0;
    let location = 170.0;
    let source = 100.0;
    let command = (total - name - location - source - 24.0).max(200.0);
    [name, command, location, source]
}
