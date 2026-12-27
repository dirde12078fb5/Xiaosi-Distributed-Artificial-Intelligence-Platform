// SPDX-License-Identifier: MIT
// Copyright (c) 2026 小思分布式人工智能平台
use crate::app::XiaosiApp;
use crate::monitor::{fmt_rate, Snapshot};
use crate::ui::charts;
use crate::ui::widgets::{self, card};
use egui::{vec2, Color32, Rounding, Sense, Ui};

impl XiaosiApp {
    pub(crate) fn page_performance(&mut self, ui: &mut Ui) {
        let theme = self.theme.clone();
        widgets::page_header(
            ui,
            &theme,
            self.i18n.t("page_monitor_title"),
            self.i18n.t("page_monitor_sub"),
        );

        let snap = self.snapshot.clone();
        let net_max = self
            .history
            .net
            .iter()
            .cloned()
            .fold(16.0f32, f32::max)
            * 1.2;

        let cpu_label = self.i18n.t("cpu").to_owned();
        let mem_label = self.i18n.t("ram").to_owned();
        let disk_label = self.i18n.t("disk").to_owned();
        let net_label = self.i18n.t("net").to_owned();

        ui.columns(2, |cols| {
            chart_card(
                &mut cols[0],
                &theme,
                &cpu_label,
                &format!("{:.1}% · {:.2} GHz", snap.cpu_usage, snap.cpu_freq as f32 / 1000.0),
                &self.history.cpu,
                100.0,
                theme.chart_cpu,
            );
            chart_card(
                &mut cols[1],
                &theme,
                &mem_label,
                &format!(
                    "{:.1}% · {} / {}",
                    snap.mem_percent(),
                    crate::monitor::fmt_bytes(snap.mem_used),
                    crate::monitor::fmt_bytes(snap.mem_total)
                ),
                &self.history.mem,
                100.0,
                theme.chart_mem,
            );
        });
        ui.add_space(8.0);
        ui.columns(2, |cols| {
            chart_card(
                &mut cols[0],
                &theme,
                &disk_label,
                &format!("{:.1}%", snap.disk_percent()),
                &self.history.disk,
                100.0,
                theme.chart_disk,
            );
            chart_card(
                &mut cols[1],
                &theme,
                &net_label,
                &format!(
                    "{} / {}",
                    fmt_rate(snap.net_rx_rate),
                    fmt_rate(snap.net_tx_rate)
                ),
                &self.history.net,
                net_max,
                theme.chart_net,
            );
        });
        ui.add_space(8.0);
        self.core_grid(ui, &theme, &snap);
    }

    fn core_grid(&mut self, ui: &mut Ui, theme: &crate::theme::Theme, snap: &Snapshot) {
        card(ui, theme, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new("每核负载与频率")
                        .size(13.0)
                        .strong()
                        .color(theme.text),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(
                        egui::RichText::new(format!("{} 核心", snap.core_usage.len()))
                            .size(11.0)
                            .color(theme.secondary),
                    );
                });
            });
            ui.add_space(6.0);
            egui::Grid::new("core_grid")
                .num_columns(4)
                .spacing([14.0, 6.0])
                .show(ui, |ui| {
                    for (index, usage) in snap.core_usage.iter().enumerate() {
                        ui.label(
                            egui::RichText::new(format!("#{:02}", index))
                                .size(11.0)
                                .color(theme.secondary),
                        );
                        let (rect, _) =
                            ui.allocate_exact_size(vec2(200.0, 8.0), Sense::hover());
                        ui.painter()
                            .rect_filled(rect, Rounding::same(4.0), theme.hover_bg);
                        let color = bar_color(*usage, theme);
                        let fill = egui::Rect::from_min_size(
                            rect.min,
                            vec2(rect.width() * (usage / 100.0).clamp(0.0, 1.0), rect.height()),
                        );
                        ui.painter().rect_filled(fill, Rounding::same(4.0), color);
                        ui.label(
                            egui::RichText::new(format!("{:.0}%", usage))
                                .size(11.0)
                                .color(theme.text),
                        );
                        let freq = snap.core_freq.get(index).copied().unwrap_or(0);
                        ui.label(
                            egui::RichText::new(format!("{:.2} GHz", freq as f32 / 1000.0))
                                .size(11.0)
                                .color(theme.secondary),
                        );
                        ui.end_row();
                    }
                });
        });
    }
}

fn chart_card(
    ui: &mut Ui,
    theme: &crate::theme::Theme,
    title: &str,
    value: &str,
    data: &std::collections::VecDeque<f32>,
    max: f32,
    color: Color32,
) {
    card(ui, theme, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            ui.label(
                egui::RichText::new(title)
                    .size(13.0)
                    .strong()
                    .color(theme.text),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(egui::RichText::new(value).size(12.0).color(color));
            });
        });
        ui.add_space(4.0);
        charts::waveform(ui, theme, data, max, color, 118.0);
    });
}

fn bar_color(usage: f32, theme: &crate::theme::Theme) -> Color32 {
    if usage >= 85.0 {
        theme.error
    } else if usage >= 65.0 {
        theme.warning
    } else {
        theme.accent
    }
}
