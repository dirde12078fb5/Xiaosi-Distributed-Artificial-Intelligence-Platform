// SPDX-License-Identifier: MIT
// Copyright (c) 2026 小思分布式人工智能平台
use crate::app::XiaosiApp;
use crate::services;
use crate::ui::widgets::{self, card};
use egui::{pos2, vec2, Align2, FontId, Rounding, Sense, Ui};

impl XiaosiApp {
    pub(crate) fn page_services(&mut self, ui: &mut Ui) {
        let theme = self.theme.clone();
        widgets::page_header(
            ui,
            &theme,
            "服务",
            "管理系统服务，启动或停止不需要的后台服务",
        );

        if !self.services.loaded_once && !self.services.loading {
            self.services.loading = true;
            self.services.loaded_once = true;
            services::refresh_services(self.worker_tx.clone());
        }

        // ===== 工具栏 =====
        card(ui, &theme, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new("搜索")
                        .size(10.5)
                        .color(theme.secondary),
                );
                ui.add_sized(
                    [220.0, 28.0],
                    egui::TextEdit::singleline(&mut self.services.filter)
                        .hint_text("按名称或显示名称过滤"),
                );
                let count = self.services.rows.len();
                ui.label(
                    egui::RichText::new(format!("服务 {}", count))
                        .size(10.5)
                        .color(theme.secondary),
                );
                if self.services.loading {
                    ui.label(
                        egui::RichText::new("刷新中…")
                            .size(10.5)
                            .color(theme.warning),
                    );
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if widgets::pill_button(ui, &theme, "刷新", false, Some(72.0)).clicked()
                        && !self.services.loading
                    {
                        self.services.loading = true;
                        services::refresh_services(self.worker_tx.clone());
                    }
                    if widgets::pill_button(ui, &theme, "停止", false, Some(72.0)).clicked() {
                        self.service_action(false);
                    }
                    if widgets::pill_button(ui, &theme, "启动", true, Some(72.0)).clicked() {
                        self.service_action(true);
                    }
                });
            });
        });

        ui.add_space(8.0);

        // ===== 服务列表 =====
        let filter = self.services.filter.trim().to_lowercase();
        let rows: Vec<services::ServiceRow> = self
            .services
            .rows
            .iter()
            .filter(|row| {
                filter.is_empty()
                    || row.name.to_lowercase().contains(&filter)
                    || row.display.to_lowercase().contains(&filter)
            })
            .cloned()
            .collect();
        let selected = self.services.selected.clone();

        card(ui, &theme, |ui| {
            ui.set_width(ui.available_width());
            let (header, _) = ui.allocate_exact_size(vec2(ui.available_width(), 28.0), Sense::hover());
            let painter = ui.painter();
            painter.rect_filled(header, Rounding::same(6.0), theme.table_header_bg);
            let widths = column_widths(header.width());
            let headers = ["名称", "显示名称", "状态", "启动类型"];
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
                .id_salt("services_table")
                .max_height(440.0)
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    if rows.is_empty() {
                        ui.add_space(8.0);
                        ui.label(
                            egui::RichText::new(if self.services.loading {
                                "正在枚举系统服务…"
                            } else {
                                "没有匹配的服务"
                            })
                            .size(11.0)
                            .color(theme.secondary),
                        );
                        return;
                    }
                    for (index, row) in rows.iter().enumerate() {
                        let (rect, response) =
                            ui.allocate_exact_size(vec2(ui.available_width(), 24.0), Sense::click());
                        let is_selected = selected.as_deref() == Some(row.name.as_str());
                        let painter = ui.painter();
                        if is_selected {
                            painter.rect_filled(rect, Rounding::ZERO, theme.accent_light);
                        } else if index % 2 == 1 {
                            painter.rect_filled(rect, Rounding::ZERO, theme.hover_bg);
                        }
                        let values = [&row.name, &row.display, &row.state, &row.start_mode];
                        let mut x = rect.left() + 12.0;
                        for (column, value) in values.iter().enumerate() {
                            let color = if column == 2 {
                                if row.state.contains("运行") {
                                    theme.success
                                } else if row.state.contains("正在") {
                                    theme.warning
                                } else {
                                    theme.secondary
                                }
                            } else {
                                theme.text
                            };
                            painter.text(
                                pos2(x, rect.center().y),
                                Align2::LEFT_CENTER,
                                value.as_str(),
                                FontId::proportional(11.0),
                                color,
                            );
                            x += widths[column];
                        }
                        if response.clicked() {
                            self.services.selected = Some(row.name.clone());
                        }
                    }
                });

            ui.add_space(4.0);
            ui.label(
                egui::RichText::new("提示：启动 / 停止系统服务需要管理员权限，失败时请以管理员身份运行本程序。")
                    .size(10.0)
                    .color(theme.secondary),
            );
        });
    }

    fn service_action(&mut self, start: bool) {
        let Some(name) = self.services.selected.clone() else {
            self.toast("请先选择一个服务");
            return;
        };
        self.toast(format!(
            "{} {} …",
            if start { "正在启动" } else { "正在停止" },
            name
        ));
        services::control_service(self.worker_tx.clone(), name, start);
    }
}

fn column_widths(total: f32) -> [f32; 4] {
    let name = 220.0;
    let status = 100.0;
    let start_mode = 110.0;
    let display = (total - name - status - start_mode - 24.0).max(160.0);
    [name, display, status, start_mode]
}
