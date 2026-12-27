// SPDX-License-Identifier: MIT
// Copyright (c) 2026 小思分布式人工智能平台
use crate::app::XiaosiApp;
use crate::ui::charts;
use crate::ui::widgets::{self, card};
use egui::Ui;
use std::collections::VecDeque;

impl XiaosiApp {
    pub(crate) fn page_history(&mut self, ui: &mut Ui) {
        let theme = self.theme.clone();
        widgets::page_header(
            ui,
            &theme,
            "历史",
            "回顾最近的 CPU、内存、磁盘、网络与 GPU 读数",
        );

        let mut range = self.cfg.history_range;
        if !matches!(range, 60 | 300 | 900) {
            range = 60;
        }

        // ===== 范围切换 =====
        card(ui, &theme, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                for (samples, label) in
                    [(60u32, "最近 1 分钟"), (300, "最近 5 分钟"), (900, "最近 15 分钟")]
                {
                    if widgets::pill_small(ui, &theme, label, range == samples).clicked()
                        && range != samples
                    {
                        self.cfg.history_range = samples;
                        self.cfg.save();
                    }
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(
                        egui::RichText::new("数据来自每秒采样，最多保留 15 分钟")
                            .size(10.5)
                            .color(theme.secondary),
                    );
                });
            });
        });

        ui.add_space(8.0);

        let count = range as usize;
        let caption = match range {
            300 => "最近 5 分钟内自动记录",
            900 => "最近 15 分钟内自动记录",
            _ => "最近 1 分钟内自动记录",
        };
        let net_data = tail(&self.history.net, count);
        let net_max = net_data.iter().cloned().fold(16.0f32, f32::max) * 1.2;

        let series: [(&str, VecDeque<f32>, f32, egui::Color32); 5] = [
            ("CPU", tail(&self.history.cpu, count), 100.0, theme.chart_cpu),
            ("内存", tail(&self.history.mem, count), 100.0, theme.chart_mem),
            ("磁盘", tail(&self.history.disk, count), 100.0, theme.chart_disk),
            ("网络", net_data, net_max, theme.chart_net),
            ("GPU", tail(&self.history.gpu, count), 100.0, theme.chart_gpu),
        ];

        for (label, data, max, color) in &series {
            card(ui, &theme, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new(*label)
                            .size(11.5)
                            .strong()
                            .color(theme.text),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let latest = data.back().copied().unwrap_or(0.0);
                        ui.label(
                            egui::RichText::new(if *label == "网络" {
                                format!("{:.1} KB/s · {}", latest, caption)
                            } else {
                                format!("{:.1}% · {}", latest, caption)
                            })
                            .size(10.0)
                            .color(theme.secondary),
                        );
                    });
                });
                ui.add_space(4.0);
                charts::waveform(ui, &theme, data, *max, *color, 120.0);
            });
            ui.add_space(6.0);
        }
    }
}

fn tail(queue: &VecDeque<f32>, count: usize) -> VecDeque<f32> {
    let skip = queue.len().saturating_sub(count);
    queue.iter().skip(skip).copied().collect()
}
