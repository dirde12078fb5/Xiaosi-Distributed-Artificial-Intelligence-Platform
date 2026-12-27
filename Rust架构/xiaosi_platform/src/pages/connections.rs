// SPDX-License-Identifier: MIT
// Copyright (c) 2026 小思分布式人工智能平台
use crate::app::XiaosiApp;
use crate::connections;
use crate::ui::widgets::{self, card};
use egui::{pos2, vec2, Align2, FontId, Rounding, Sense, Ui};
use std::collections::HashMap;
use std::time::{Duration, Instant};

impl XiaosiApp {
    pub(crate) fn page_connections(&mut self, ui: &mut Ui) {
        let theme = self.theme.clone();
        widgets::page_header(ui, &theme, "连接", "当前 TCP / UDP 网络连接与监听端口");

        // 页面可见时每 3 秒自动刷新
        let due = self
            .connections
            .last_refresh
            .map(|at| at.elapsed() > Duration::from_secs(3))
            .unwrap_or(true);
        if due {
            self.refresh_connections();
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
                    egui::TextEdit::singleline(&mut self.connections.filter)
                        .hint_text("进程 / PID / 地址 / 端口"),
                );
                ui.label(
                    egui::RichText::new(format!("连接 {}", self.connections.rows.len()))
                        .size(10.5)
                        .color(theme.secondary),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if widgets::pill_button(ui, &theme, "刷新", false, Some(72.0)).clicked() {
                        self.refresh_connections();
                    }
                    if widgets::pill_button(ui, &theme, "结束进程", false, Some(96.0)).clicked() {
                        self.request_kill_connection();
                    }
                });
            });
        });

        ui.add_space(8.0);

        // ===== 连接列表 =====
        let filter = self.connections.filter.trim().to_lowercase();
        let rows: Vec<connections::ConnectionRow> = self
            .connections
            .rows
            .iter()
            .filter(|row| {
                if filter.is_empty() {
                    return true;
                }
                let text = format!(
                    "{} {} {} {} {} {}",
                    row.name, row.pid, row.proto, row.local, row.remote, row.status
                )
                .to_lowercase();
                text.contains(&filter)
            })
            .cloned()
            .collect();
        let selected = self.connections.selected;

        card(ui, &theme, |ui| {
            ui.set_width(ui.available_width());
            let (header, _) = ui.allocate_exact_size(vec2(ui.available_width(), 28.0), Sense::hover());
            let painter = ui.painter();
            painter.rect_filled(header, Rounding::same(6.0), theme.table_header_bg);
            let widths = column_widths(header.width());
            let headers = ["进程", "PID", "协议", "本地地址", "远程地址", "状态"];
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
                .id_salt("connections_table")
                .max_height(450.0)
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    if rows.is_empty() {
                        ui.add_space(8.0);
                        ui.label(
                            egui::RichText::new("没有匹配的连接")
                                .size(11.0)
                                .color(theme.secondary),
                        );
                        return;
                    }
                    for (index, row) in rows.iter().enumerate() {
                        let (rect, response) =
                            ui.allocate_exact_size(vec2(ui.available_width(), 24.0), Sense::click());
                        let is_selected = selected == Some(index);
                        let painter = ui.painter();
                        if is_selected {
                            painter.rect_filled(rect, Rounding::ZERO, theme.accent_light);
                        } else if index % 2 == 1 {
                            painter.rect_filled(rect, Rounding::ZERO, theme.hover_bg);
                        }
                        let pid_text = row.pid.to_string();
                        let values = [
                            &row.name,
                            &pid_text,
                            &row.proto,
                            &row.local,
                            &row.remote,
                            &row.status,
                        ];
                        let mut x = rect.left() + 12.0;
                        for (column, value) in values.iter().enumerate() {
                            let color = match column {
                                2 => theme.accent_soft,
                                5 if row.status.contains("监听") => theme.success,
                                5 if row.status.contains("已建立") => theme.warning,
                                _ => theme.text,
                            };
                            painter.text(
                                pos2(x, rect.center().y),
                                Align2::LEFT_CENTER,
                                value.as_str(),
                                FontId::proportional(10.5),
                                color,
                            );
                            x += widths[column];
                        }
                        if response.clicked() {
                            self.connections.selected = Some(index);
                        }
                    }
                });

            ui.add_space(4.0);
            ui.label(
                egui::RichText::new("提示：列表每 3 秒自动刷新；结束进程会强制终止该进程及其子进程。")
                    .size(10.0)
                    .color(theme.secondary),
            );
        });

        self.kill_confirm_window(ui.ctx());
    }

    pub(crate) fn refresh_connections(&mut self) {
        let names: HashMap<u32, String> = self.snapshot.pid_names.clone();
        let collected = connections::collect(&names);
        self.connections.rows = collected;
        self.connections.last_refresh = Some(Instant::now());
        if let Some(index) = self.connections.selected {
            if index >= self.connections.rows.len() {
                self.connections.selected = None;
            }
        }
    }

    fn request_kill_connection(&mut self) {
        let Some(index) = self.connections.selected else {
            self.toast("请先选择一个连接");
            return;
        };
        let Some(row) = self.connections.rows.get(index) else {
            return;
        };
        if row.pid == 0 {
            self.toast("系统连接无法结束");
            return;
        }
        if row.pid == std::process::id() {
            self.toast("不能结束当前程序自身");
            return;
        }
        self.connections.pending_kill = Some((row.pid, row.name.clone()));
    }

    fn kill_confirm_window(&mut self, ctx: &egui::Context) {
        let Some((pid, name)) = self.connections.pending_kill.clone() else {
            return;
        };
        let theme = self.theme.clone();
        let mut decision: Option<bool> = None;
        egui::Window::new("结束进程")
            .collapsible(false)
            .resizable(false)
            .anchor(Align2::CENTER_CENTER, vec2(0.0, 0.0))
            .frame(
                egui::Frame::window(&ctx.style())
                    .fill(theme.card_bg)
                    .rounding(Rounding::same(12.0))
                    .inner_margin(egui::Margin::same(16.0)),
            )
            .show(ctx, |ui| {
                ui.label(
                    egui::RichText::new(format!("确定要结束 {} (PID {}) 吗？", name, pid))
                        .size(12.0)
                        .color(theme.text),
                );
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    if widgets::pill_button(ui, &theme, "结束进程", true, Some(96.0)).clicked() {
                        decision = Some(true);
                    }
                    if widgets::pill_button(ui, &theme, "取消", false, Some(80.0)).clicked() {
                        decision = Some(false);
                    }
                });
            });
        match decision {
            Some(true) => {
                self.connections.pending_kill = None;
                match connections::kill_process(pid) {
                    Ok(()) => {
                        self.toast(format!("已结束 {} (PID {})", name, pid));
                        self.refresh_connections();
                    }
                    Err(message) => self.toast(message),
                }
            }
            Some(false) => self.connections.pending_kill = None,
            None => {}
        }
    }
}

fn column_widths(total: f32) -> [f32; 6] {
    let process = 170.0;
    let pid = 64.0;
    let proto = 56.0;
    let local = 175.0;
    let remote = 175.0;
    let status = (total - process - pid - proto - local - remote - 24.0).max(90.0);
    [process, pid, proto, local, remote, status]
}
