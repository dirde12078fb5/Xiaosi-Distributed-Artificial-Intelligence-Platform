// SPDX-License-Identifier: MIT
// Copyright (c) 2026 小思分布式人工智能平台
use crate::app::XiaosiApp;
use crate::devtools::{self, Tool};
use crate::ui::widgets::{self, card};
use egui::Ui;

impl XiaosiApp {
    pub(crate) fn page_devtools(&mut self, ui: &mut Ui) {
        let theme = self.theme.clone();
        widgets::page_header(ui, &theme, "开发工具", "常用开发与调试工具");

        // ===== 快捷工具 =====
        let mut clicked: Option<Tool> = None;
        card(ui, &theme, |ui| {
            ui.set_width(ui.available_width());
            ui.label(
                egui::RichText::new("快捷工具")
                    .size(13.0)
                    .strong()
                    .color(theme.text),
            );
            ui.add_space(8.0);
            let button_width = ((ui.available_width() - 16.0) / 3.0).max(120.0);
            for row in devtools::TOOLS.chunks(3) {
                ui.horizontal(|ui| {
                    for (tool, label) in row {
                        if widgets::pill_button(ui, &theme, label, false, Some(button_width))
                            .clicked()
                        {
                            clicked = Some(*tool);
                        }
                    }
                });
                ui.add_space(2.0);
            }
        });
        if let Some(tool) = clicked {
            self.run_devtool(tool);
        }

        ui.add_space(8.0);

        // ===== 工作区 =====
        let title = format!("工作区 · {}", self.devtools.hint);
        card(ui, &theme, |ui| {
            ui.set_width(ui.available_width());
            ui.label(
                egui::RichText::new(title)
                    .size(13.0)
                    .strong()
                    .color(theme.text),
            );
            ui.add_space(8.0);
            ui.add(
                egui::TextEdit::multiline(&mut self.devtools.input)
                    .code_editor()
                    .desired_width(f32::INFINITY)
                    .desired_rows(6)
                    .hint_text("在此输入内容"),
            );
            ui.add_space(8.0);
            ui.add(
                egui::TextEdit::multiline(&mut self.devtools.output)
                    .code_editor()
                    .desired_width(f32::INFINITY)
                    .desired_rows(8),
            );
        });
    }

    fn run_devtool(&mut self, tool: Tool) {
        let (hint, output) = devtools::run_tool(tool, &self.devtools.input);
        self.devtools.hint = hint;
        self.devtools.output = output;
    }
}
