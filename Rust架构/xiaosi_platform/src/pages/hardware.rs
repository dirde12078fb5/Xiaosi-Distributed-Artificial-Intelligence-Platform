// SPDX-License-Identifier: MIT
// Copyright (c) 2026 小思分布式人工智能平台
use crate::app::XiaosiApp;
use crate::monitor::{fmt_bytes, fmt_duration, fmt_rate};
use crate::ui::charts;
use crate::ui::widgets::{self, alpha, card, kv_row};
use egui::{vec2, Align, Color32, Layout, Rounding, Sense, Ui};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Device {
    Cpu,
    Memory,
    Disk,
    Network,
    Gpu,
    System,
}

struct Entry {
    device: Device,
    title: String,
    value: String,
    color: Color32,
    glyph: &'static str,
}

impl XiaosiApp {
    pub(crate) fn page_hardware(&mut self, ui: &mut Ui) {
        let theme = self.theme.clone();
        widgets::page_header(
            ui,
            &theme,
            self.i18n.t("page_hardware_title"),
            self.i18n.t("page_hardware_sub"),
        );

        let snap = self.snapshot.clone();
        let mut entries = vec![
            Entry {
                device: Device::Cpu,
                title: self.i18n.t("processor").to_owned(),
                value: format!("{:.0}% · {:.2} GHz", snap.cpu_usage, snap.cpu_freq as f32 / 1000.0),
                color: theme.chart_cpu,
                glyph: "处",
            },
            Entry {
                device: Device::Memory,
                title: self.i18n.t("memory").to_owned(),
                value: format!("{} / {}", fmt_bytes(snap.mem_used), fmt_bytes(snap.mem_total)),
                color: theme.chart_mem,
                glyph: "内",
            },
            Entry {
                device: Device::Disk,
                title: self.i18n.t("storage").to_owned(),
                value: snap
                    .disks
                    .first()
                    .map(|d| format!("{}", fmt_bytes(d.total)))
                    .unwrap_or_else(|| "--".to_owned()),
                color: theme.chart_disk,
                glyph: "存",
            },
            Entry {
                device: Device::Network,
                title: self.i18n.t("net").to_owned(),
                value: fmt_rate(snap.net_rx_rate + snap.net_tx_rate),
                color: theme.chart_net,
                glyph: "网",
            },
        ];
        if let Some(gpu) = &snap.gpu {
            entries.push(Entry {
                device: Device::Gpu,
                title: self.i18n.t("graphics").to_owned(),
                value: format!("{:.0}% · {:.0}°C", gpu.utilization, gpu.temp),
                color: theme.chart_gpu,
                glyph: "显",
            });
        }
        entries.push(Entry {
            device: Device::System,
            title: self.i18n.t("system").to_owned(),
            value: snap.host.clone(),
            color: theme.secondary,
            glyph: "系",
        });

        if self.selected_device >= entries.len() {
            self.selected_device = 0;
        }
        let selected = entries[self.selected_device].device;
        let theme_for_list = theme.clone();
        let selected_index = self.selected_device;
        let mut clicked: Option<usize> = None;

        ui.horizontal_top(|ui| {
            ui.allocate_ui_with_layout(vec2(268.0, 0.0), Layout::top_down(Align::LEFT), |ui| {
                ui.set_width(268.0);
                card(ui, &theme_for_list, |ui| {
                    ui.set_width(236.0);
                    for (index, entry) in entries.iter().enumerate() {
                        let (rect, resp) = ui.allocate_exact_size(
                            vec2(ui.available_width(), 44.0),
                            Sense::click(),
                        );
                        let painter = ui.painter();
                        if index == selected_index {
                            painter.rect_filled(rect, Rounding::same(8.0), theme_for_list.sidebar_active_bg);
                        } else if resp.hovered() {
                            painter.rect_filled(rect, Rounding::same(8.0), theme_for_list.hover_bg);
                        }
                        let chip = egui::Rect::from_min_size(
                            rect.min + vec2(8.0, 9.0),
                            vec2(26.0, 26.0),
                        );
                        painter.rect_filled(chip, Rounding::same(7.0), alpha(entry.color, 36));
                        painter.text(
                            chip.center(),
                            egui::Align2::CENTER_CENTER,
                            entry.glyph,
                            egui::FontId::proportional(12.0),
                            entry.color,
                        );
                        painter.text(
                            egui::pos2(chip.right() + 9.0, rect.center().y - 7.0),
                            egui::Align2::LEFT_CENTER,
                            &entry.title,
                            egui::FontId::proportional(12.5),
                            theme_for_list.text,
                        );
                        painter.text(
                            egui::pos2(chip.right() + 9.0, rect.center().y + 8.0),
                            egui::Align2::LEFT_CENTER,
                            &entry.value,
                            egui::FontId::proportional(10.5),
                            theme_for_list.secondary,
                        );
                        if resp.clicked() {
                            clicked = Some(index);
                        }
                        ui.add_space(2.0);
                    }
                });
            });
            if let Some(index) = clicked {
                self.selected_device = index;
            }
            ui.add_space(10.0);
            ui.vertical(|ui| {
                self.hardware_detail(ui, selected, &theme);
            });
        });
    }

    fn hardware_detail(&mut self, ui: &mut Ui, device: Device, theme: &crate::theme::Theme) {
        let snap = self.snapshot.clone();
        card(ui, theme, |ui| {
            ui.set_width(ui.available_width());
            match device {
                Device::Cpu => {
                    ui.horizontal_top(|ui| {
                        charts::ring(
                            ui,
                            theme,
                            snap.cpu_usage,
                            self.i18n.t("usage"),
                            theme.chart_cpu,
                            132.0,
                        );
                        ui.add_space(16.0);
                        ui.vertical(|ui| {
                            kv_row(ui, theme, &self.i18n.t("processor"), &snap.cpu_brand);
                            kv_row(
                                ui,
                                theme,
                                &self.i18n.t("cores"),
                                &format!("{}", snap.core_usage.len()),
                            );
                            kv_row(
                                ui,
                                theme,
                                &self.i18n.t("frequency"),
                                &format!("{:.2} GHz", snap.cpu_freq as f32 / 1000.0),
                            );
                            kv_row(
                                ui,
                                theme,
                                &self.i18n.t("tab_processes"),
                                &format!("{}", snap.processes.len()),
                            );
                        });
                    });
                    ui.add_space(10.0);
                    charts::waveform(ui, theme, &self.history.cpu, 100.0, theme.chart_cpu, 150.0);
                    ui.add_space(8.0);
                    ui.horizontal_wrapped(|ui| {
                        for (index, usage) in snap.core_usage.iter().enumerate() {
                            let color = if *usage >= 85.0 {
                                theme.error
                            } else if *usage >= 65.0 {
                                theme.warning
                            } else {
                                theme.chart_cpu
                            };
                            widgets::chip(ui, color, &format!("#{} {:.0}%", index, usage));
                        }
                    });
                }
                Device::Memory => {
                    ui.horizontal_top(|ui| {
                        charts::ring(
                            ui,
                            theme,
                            snap.mem_percent(),
                            self.i18n.t("usage"),
                            theme.chart_mem,
                            132.0,
                        );
                        ui.add_space(16.0);
                        ui.vertical(|ui| {
                            kv_row(ui, theme, &self.i18n.t("total"), &fmt_bytes(snap.mem_total));
                            kv_row(ui, theme, &self.i18n.t("used"), &fmt_bytes(snap.mem_used));
                            kv_row(
                                ui,
                                theme,
                                &self.i18n.t("free"),
                                &fmt_bytes(snap.mem_total.saturating_sub(snap.mem_used)),
                            );
                            kv_row(
                                ui,
                                theme,
                                "Swap",
                                &format!("{} / {}", fmt_bytes(snap.swap_used), fmt_bytes(snap.swap_total)),
                            );
                        });
                    });
                    ui.add_space(10.0);
                    charts::waveform(ui, theme, &self.history.mem, 100.0, theme.chart_mem, 150.0);
                }
                Device::Disk => {
                    ui.horizontal_top(|ui| {
                        charts::ring(
                            ui,
                            theme,
                            snap.disk_percent(),
                            self.i18n.t("usage"),
                            theme.chart_disk,
                            132.0,
                        );
                        ui.add_space(16.0);
                        ui.vertical(|ui| {
                            if let Some(disk) = snap.disks.first() {
                                kv_row(ui, theme, &disk.name, &disk.mount);
                                kv_row(ui, theme, &self.i18n.t("total"), &fmt_bytes(disk.total));
                                kv_row(
                                    ui,
                                    theme,
                                    &self.i18n.t("free"),
                                    &fmt_bytes(disk.available),
                                );
                                kv_row(
                                    ui,
                                    theme,
                                    &self.i18n.t("used"),
                                    &fmt_bytes(disk.total.saturating_sub(disk.available)),
                                );
                            } else {
                                ui.label("--");
                            }
                        });
                    });
                    ui.add_space(10.0);
                    charts::waveform(ui, theme, &self.history.disk, 100.0, theme.chart_disk, 150.0);
                }
                Device::Network => {
                    let rx: u64 = snap.nets.iter().map(|n| n.rx_total).sum();
                    let tx: u64 = snap.nets.iter().map(|n| n.tx_total).sum();
                    let max = self
                        .history
                        .net
                        .iter()
                        .cloned()
                        .fold(16.0f32, f32::max)
                        * 1.2;
                    ui.horizontal_top(|ui| {
                        charts::ring(
                            ui,
                            theme,
                            (max.min(self.history.net.back().copied().unwrap_or(0.0)) / max.max(0.001)
                                * 100.0) as f32,
                            "吞吐",
                            theme.chart_net,
                            132.0,
                        );
                        ui.add_space(16.0);
                        ui.vertical(|ui| {
                            kv_row(
                                ui,
                                theme,
                                &self.i18n.t("download"),
                                &format!("{} · {}", fmt_rate(snap.net_rx_rate), fmt_bytes(rx)),
                            );
                            kv_row(
                                ui,
                                theme,
                                &self.i18n.t("upload"),
                                &format!("{} · {}", fmt_rate(snap.net_tx_rate), fmt_bytes(tx)),
                            );
                            kv_row(
                                ui,
                                theme,
                                &self.i18n.t("net"),
                                &format!("{} 个接口", snap.nets.len()),
                            );
                            if let Some(first) = snap.nets.first() {
                                kv_row(ui, theme, "活动接口", &first.name);
                            }
                        });
                    });
                    ui.add_space(10.0);
                    charts::waveform(ui, theme, &self.history.net, max, theme.chart_net, 150.0);
                }
                Device::Gpu => {
                    if let Some(gpu) = &snap.gpu {
                        ui.horizontal_top(|ui| {
                            charts::ring(
                                ui,
                                theme,
                                gpu.utilization,
                                self.i18n.t("usage"),
                                theme.chart_gpu,
                                132.0,
                            );
                            ui.add_space(16.0);
                            ui.vertical(|ui| {
                                kv_row(ui, theme, &self.i18n.t("graphics"), &gpu.name);
                                kv_row(
                                    ui,
                                    theme,
                                    &self.i18n.t("memory"),
                                    &format!(
                                        "{} / {}",
                                        fmt_bytes(gpu.mem_used),
                                        fmt_bytes(gpu.mem_total)
                                    ),
                                );
                                kv_row(
                                    ui,
                                    theme,
                                    &self.i18n.t("temperature"),
                                    &format!("{:.0} °C", gpu.temp),
                                );
                            });
                        });
                        ui.add_space(10.0);
                        charts::waveform(
                            ui,
                            theme,
                            &self.history.gpu,
                            100.0,
                            theme.chart_gpu,
                            150.0,
                        );
                    } else {
                        ui.label(self.i18n.t("no_gpu"));
                    }
                }
                Device::System => {
                    kv_row(ui, theme, &self.i18n.t("host"), &snap.host);
                    kv_row(ui, theme, &self.i18n.t("os"), &snap.os);
                    kv_row(
                        ui,
                        theme,
                        &self.i18n.t("uptime"),
                        &fmt_duration(snap.uptime),
                    );
                    kv_row(
                        ui,
                        theme,
                        &self.i18n.t("cores"),
                        &format!("{}", snap.core_usage.len()),
                    );
                    ui.add_space(8.0);
                    ui.label(
                        egui::RichText::new(
                            "该页数据与 Windows 任务管理器同源采集：sysinfo + nvidia-smi。",
                        )
                        .size(11.0)
                        .color(theme.secondary),
                    );
                }
            }
        });
    }
}
