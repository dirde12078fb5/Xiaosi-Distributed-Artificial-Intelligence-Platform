// SPDX-License-Identifier: MIT
// Copyright (c) 2026 小思分布式人工智能平台
use crate::app::XiaosiApp;
use crate::security::{self, MetricLevel, PortRow};
use crate::theme::Theme;
use crate::ui::widgets::{self, card};
use egui::{pos2, vec2, Align2, Color32, FontId, Margin, Rounding, Sense, Stroke, Ui};

impl XiaosiApp {
    pub(crate) fn page_security(&mut self, ui: &mut Ui) {
        let theme = self.theme.clone();
        widgets::page_header(ui, &theme, "安全中心", "端口审计、防火墙与服务状态");

        // ===== 系统安全 =====
        let metrics: Vec<(String, MetricLevel)> = self
            .security
            .metrics
            .iter()
            .map(|metric| (metric.text.clone(), metric.level))
            .collect();
        let scanning = self.security.scanning;
        card(ui, &theme, |ui| {
            ui.set_width(ui.available_width());
            ui.label(
                egui::RichText::new("系统安全")
                    .size(13.0)
                    .strong()
                    .color(theme.text),
            );
            ui.add_space(10.0);
            ui.columns(5, |columns| {
                for (index, label) in [
                    "防火墙",
                    "杀毒软件",
                    "系统更新",
                    "端口扫描",
                    "密码强度",
                ]
                .iter()
                .enumerate()
                {
                    columns[index].label(
                        egui::RichText::new(*label)
                            .size(9.5)
                            .color(theme.secondary),
                    );
                    let (text, level) = &metrics[index];
                    columns[index].label(
                        egui::RichText::new(text)
                            .size(12.0)
                            .strong()
                            .color(metric_color(&theme, *level)),
                    );
                }
            });
            ui.add_space(10.0);
            let mut scan = false;
            ui.horizontal(|ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if widgets::pill_button(ui, &theme, "安全扫描", true, Some(110.0)).clicked() {
                        scan = true;
                    }
                    if scanning {
                        ui.label(
                            egui::RichText::new("扫描中…")
                                .size(10.0)
                                .color(theme.warning),
                        );
                    }
                });
            });
            if scan {
                self.run_security_scan();
            }
        });

        ui.add_space(8.0);

        // ===== 端口与服务状态 =====
        let rows: Vec<PortRow> = self.security.rows.clone();
        let selected = self.security.selected;
        let summary = self.security.summary.clone();
        let checking = self.security.checking_ports;
        card(ui, &theme, |ui| {
            ui.set_width(ui.available_width());
            ui.label(
                egui::RichText::new("端口与服务状态（TCP）")
                    .size(13.0)
                    .strong()
                    .color(theme.text),
            );
            ui.add_space(8.0);

            let mut check = false;
            let mut toggled = false;
            ui.horizontal(|ui| {
                if widgets::pill_button(ui, &theme, "检测端口", false, Some(96.0)).clicked() {
                    check = true;
                }
                if ui.checkbox(&mut self.security.show_all, "显示全部监听端口").changed() {
                    toggled = true;
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(
                        egui::RichText::new(&summary)
                            .size(10.0)
                            .color(if checking {
                                theme.warning
                            } else {
                                theme.secondary
                            }),
                    );
                });
            });
            if check || toggled {
                self.start_port_check();
            }
            ui.add_space(6.0);

            let total = ui.available_width();
            let base = [70.0, 55.0, 110.0, 230.0, 210.0, 170.0];
            let scale = (total / 845.0).min(1.0);
            let widths: Vec<f32> = base.iter().map(|width| width * scale).collect();
            let headers = ["端口", "协议", "状态", "服务", "进程 / PID", "监听地址"];
            let (header, _) = ui.allocate_exact_size(vec2(total, 26.0), Sense::hover());
            let painter = ui.painter();
            painter.rect_filled(header, Rounding::same(6.0), theme.table_header_bg);
            let mut x = header.left() + 10.0;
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
            ui.add_space(2.0);

            egui::ScrollArea::vertical()
                .id_salt("security_ports")
                .max_height(260.0)
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    if rows.is_empty() {
                        ui.add_space(8.0);
                        ui.label(
                            egui::RichText::new("尚未检测，点击“检测端口”获取本机 TCP 监听状态")
                                .size(10.5)
                                .color(theme.secondary),
                        );
                        return;
                    }
                    for (index, row) in rows.iter().enumerate() {
                        let (rect, response) =
                            ui.allocate_exact_size(vec2(ui.available_width(), 24.0), Sense::click());
                        let painter = ui.painter();
                        if selected == Some(index) {
                            painter.rect_filled(rect, Rounding::ZERO, theme.accent_light);
                        } else if index % 2 == 1 {
                            painter.rect_filled(rect, Rounding::ZERO, theme.hover_bg);
                        }
                        let status_color = if row.own {
                            theme.accent
                        } else if row.listening {
                            theme.success
                        } else {
                            theme.secondary
                        };
                        let values = [
                            row.port.to_string(),
                            row.proto.clone(),
                            row.status.clone(),
                            row.service.clone(),
                            row.process.clone(),
                            row.address.clone(),
                        ];
                        let mut x = rect.left() + 10.0;
                        for (column, value) in values.iter().enumerate() {
                            let color = match column {
                                1 | 5 => theme.secondary,
                                2 => status_color,
                                _ => theme.text,
                            };
                            let limit = ((widths[column] - 10.0) / 11.5).max(3.0) as usize;
                            painter.text(
                                pos2(x, rect.center().y),
                                Align2::LEFT_CENTER,
                                ellipsis(value, limit),
                                FontId::proportional(10.5),
                                color,
                            );
                            x += widths[column];
                        }
                        if response.clicked() {
                            self.security.selected = Some(index);
                        }
                        if response.double_clicked() {
                            self.security.selected = Some(index);
                            self.show_port_detail(index);
                        }
                    }
                });

            ui.add_space(4.0);
            ui.label(
                egui::RichText::new(
                    "提示：检测直接读取系统 TCP 监听表，不发起网络连接，因此不受防火墙影响；仅当监听表不可用时才回退为连通性探测。双击行可查看进程详情。",
                )
                .size(10.0)
                .color(theme.secondary),
            );
        });

        ui.add_space(8.0);

        // ===== 安全日志 =====
        card(ui, &theme, |ui| {
            ui.set_width(ui.available_width());
            ui.label(
                egui::RichText::new("安全日志")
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
                        .id_salt("security_log")
                        .max_height(180.0)
                        .auto_shrink([false, false])
                        .stick_to_bottom(true)
                        .show(ui, |ui| {
                            if self.security.log.is_empty() {
                                ui.label(
                                    egui::RichText::new("安全检查的进度将显示在这里")
                                        .size(10.0)
                                        .color(theme.secondary),
                                );
                                return;
                            }
                            for line in &self.security.log {
                                ui.label(
                                    egui::RichText::new(line)
                                        .size(10.0)
                                        .monospace()
                                        .color(theme.text),
                                );
                            }
                        });
                });
        });
    }

    fn run_security_scan(&mut self) {
        if self.security.scanning {
            return;
        }
        self.security.begin_scan();
        security::start_scan(self.worker_tx.clone());
        self.start_port_check();
    }

    fn start_port_check(&mut self) {
        let labels = security::platform_labels(
            &self.nas.port,
            &self.nas.https_port,
            &self.nas.ftp_port,
            &self.netpro.http_port_intra,
            &self.netpro.http_port_extra,
        );
        self.security.checking_ports = true;
        self.security.summary = "检测中...".to_owned();
        security::start_port_check(
            self.worker_tx.clone(),
            self.security.show_all,
            labels,
            self.snapshot.pid_names.clone(),
        );
    }

    fn show_port_detail(&mut self, index: usize) {
        let Some(row) = self.security.rows.get(index).cloned() else {
            return;
        };
        let mut lines = vec![
            format!("端口：{} / {}", row.port, row.proto),
            format!("状态：{}", row.status),
            format!("服务：{}", row.service),
            format!("进程：{}", row.process),
            format!("监听地址：{}", row.address),
        ];
        if let Some(pid) = row.pids.first() {
            let pid = sysinfo::Pid::from_u32(*pid);
            let mut system = sysinfo::System::new();
            system.refresh_processes(sysinfo::ProcessesToUpdate::Some(&[pid]), true);
            if let Some(process) = system.process(pid) {
                if let Some(exe) = process.exe() {
                    lines.push(format!("可执行文件：{}", exe.display()));
                }
                let command: Vec<String> = process
                    .cmd()
                    .iter()
                    .map(|part| part.to_string_lossy().into_owned())
                    .collect();
                if !command.is_empty() {
                    lines.push(format!("命令行：{}", command.join(" ")));
                }
            }
        }
        self.info_dialog = Some(("端口详情".to_owned(), lines.join("\n")));
    }
}

fn metric_color(theme: &Theme, level: MetricLevel) -> Color32 {
    match level {
        MetricLevel::Success => theme.success,
        MetricLevel::Warning => theme.warning,
        MetricLevel::Error => theme.error,
        MetricLevel::Normal => theme.secondary,
    }
}

fn ellipsis(text: &str, max_chars: usize) -> String {
    if text.chars().count() <= max_chars {
        text.to_owned()
    } else {
        let mut short: String = text.chars().take(max_chars.saturating_sub(1)).collect();
        short.push('…');
        short
    }
}
