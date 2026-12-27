// SPDX-License-Identifier: MIT
// Copyright (c) 2026 小思分布式人工智能平台
use crate::app::XiaosiApp;
use crate::config::AppConfig;
use crate::i18n::Lang;
use crate::theme;
use crate::ui::widgets::{self, card, pill_small, setting_row, ToggleSwitch};
use egui::Ui;

const ANIM_MODES: [&str; 6] = [
    "极速（240 帧/秒）",
    "超流畅（120 帧/秒）",
    "流畅（60 帧/秒）",
    "均衡（30 帧/秒）",
    "省电",
    "关闭",
];

impl XiaosiApp {
    pub(crate) fn page_settings(&mut self, ui: &mut Ui, ctx: &egui::Context) {
        let theme = self.theme.clone();
        widgets::page_header(
            ui,
            &theme,
            self.i18n.t("page_settings_title"),
            self.i18n.t("page_settings_sub"),
        );

        // ===== 外观与语言 =====
        card(ui, &theme, |ui| {
            ui.set_width(ui.available_width());
            ui.label(
                egui::RichText::new(self.i18n.t("settings_appearance"))
                    .size(13.0)
                    .strong()
                    .color(theme.text),
            );
            ui.add_space(8.0);
            ui.label(
                egui::RichText::new(self.i18n.t("theme"))
                    .size(11.0)
                    .color(theme.secondary),
            );
            ui.horizontal_wrapped(|ui| {
                for (id, cn, en) in theme::VARIANTS {
                    let selected = self.cfg.theme == *id;
                    if pill_small(ui, &theme, if self.i18n.lang == Lang::Zh { cn } else { en }, selected)
                        .clicked()
                    {
                        self.set_theme(id, ctx);
                    }
                }
            });
            ui.add_space(10.0);
            ui.label(
                egui::RichText::new(self.i18n.t("language"))
                    .size(11.0)
                    .color(theme.secondary),
            );
            ui.horizontal(|ui| {
                if pill_small(ui, &theme, "简体中文", self.i18n.lang == Lang::Zh).clicked() {
                    self.i18n.set(Lang::Zh);
                    self.cfg.language = "zh".to_owned();
                    self.cfg.save();
                }
                if pill_small(ui, &theme, "English", self.i18n.lang == Lang::En).clicked() {
                    self.i18n.set(Lang::En);
                    self.cfg.language = "en".to_owned();
                    self.cfg.save();
                }
            });
        });

        ui.add_space(8.0);

        // ===== 常规 =====
        card(ui, &theme, |ui| {
            ui.set_width(ui.available_width());
            ui.label(
                egui::RichText::new(self.i18n.t("settings_general"))
                    .size(13.0)
                    .strong()
                    .color(theme.text),
            );
            ui.add_space(6.0);
            if setting_switch(ui, &theme, self.i18n.t("show_tray"), &mut self.cfg.show_tray) {
                self.cfg.save();
            }
            if setting_switch(
                ui,
                &theme,
                self.i18n.t("show_desktop_monitor"),
                &mut self.cfg.show_desktop_monitor,
            ) {
                self.cfg.save();
            }
            if setting_switch(
                ui,
                &theme,
                self.i18n.t("show_taskbar_monitor"),
                &mut self.cfg.show_taskbar_monitor,
            ) {
                self.cfg.save();
            }
            if setting_switch(
                ui,
                &theme,
                self.i18n.t("threshold_alert"),
                &mut self.cfg.threshold_alert,
            ) {
                self.cfg.save();
            }
            if setting_switch(
                ui,
                &theme,
                self.i18n.t("start_at_launch"),
                &mut self.cfg.start_at_launch,
            ) {
                self.cfg.save();
            }
        });

        ui.add_space(8.0);

        // ===== 曲线动画 =====
        card(ui, &theme, |ui| {
            ui.set_width(ui.available_width());
            ui.label(
                egui::RichText::new(self.i18n.t("settings_animation"))
                    .size(13.0)
                    .strong()
                    .color(theme.text),
            );
            ui.add_space(6.0);
            egui::ComboBox::from_id_salt("anim_mode")
                .selected_text(self.cfg.animation_mode.clone())
                .width(260.0)
                .show_ui(ui, |ui| {
                    for mode in ANIM_MODES {
                        if ui
                            .selectable_label(self.cfg.animation_mode == *mode, mode)
                            .clicked()
                        {
                            self.cfg.animation_mode = (*mode).to_owned();
                            self.cfg.save();
                        }
                    }
                });
        });

        ui.add_space(8.0);

        // ===== 渲染后端 =====
        card(ui, &theme, |ui| {
            ui.set_width(ui.available_width());
            ui.label(
                egui::RichText::new(self.i18n.t("settings_render"))
                    .size(13.0)
                    .strong()
                    .color(theme.text),
            );
            ui.add_space(6.0);
            let current = match self.cfg.render_backend.as_str() {
                "cuda" => self.i18n.t("render_cuda"),
                "cpu" => self.i18n.t("render_cpu"),
                _ => self.i18n.t("render_auto"),
            };
            egui::ComboBox::from_id_salt("render_backend")
                .selected_text(current.to_owned())
                .width(260.0)
                .show_ui(ui, |ui| {
                    for (key, label) in [
                        ("auto", self.i18n.t("render_auto")),
                        ("cuda", self.i18n.t("render_cuda")),
                        ("cpu", self.i18n.t("render_cpu")),
                    ] {
                        if ui
                            .selectable_label(self.cfg.render_backend == key, label)
                            .clicked()
                        {
                            self.cfg.render_backend = key.to_owned();
                            self.cfg.save();
                        }
                    }
                });
            ui.add_space(4.0);
            ui.label(
                egui::RichText::new(format!("当前渲染器：{}", self.render_info))
                    .size(10.5)
                    .color(theme.accent_soft),
            );
            ui.label(
                egui::RichText::new(
                    "Rust 版使用 eframe/egui（OpenGL）渲染：CUDA 选项强制硬件 GPU 加速并优先 NVIDIA 高性能显卡，CPU 选项允许软件回退；切换后重启生效。",
                )
                .size(10.0)
                .color(theme.secondary),
            );
        });

        ui.add_space(8.0);

        // ===== 数据与配置 =====
        card(ui, &theme, |ui| {
            ui.set_width(ui.available_width());
            ui.label(
                egui::RichText::new(self.i18n.t("settings_data"))
                    .size(13.0)
                    .strong()
                    .color(theme.text),
            );
            ui.add_space(6.0);
            ui.label(
                egui::RichText::new(crate::config::config_path().display().to_string())
                    .size(10.5)
                    .color(theme.secondary),
            );
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                if widgets::pill_button(ui, &theme, self.i18n.t("open_config_dir"), false, Some(150.0))
                    .clicked()
                {
                    #[cfg(windows)]
                    {
                        let _ = std::process::Command::new("explorer")
                            .arg(crate::config::config_dir())
                            .spawn();
                    }
                }
                if widgets::pill_button(ui, &theme, self.i18n.t("reset_config"), false, Some(150.0))
                    .clicked()
                {
                    self.cfg = AppConfig::default();
                    self.cfg.save();
                    self.i18n.set(Lang::from_code(&self.cfg.language));
                    self.theme = theme::build(&self.cfg.theme, self.system_light);
                    self.apply_style(ctx);
                }
            });
        });
    }
}

fn setting_switch(ui: &mut Ui, theme: &crate::theme::Theme, label: &str, value: &mut bool) -> bool {
    let mut changed = false;
    setting_row(ui, theme, label, None, |ui| {
        if ui.add(ToggleSwitch { on: value }).changed() {
            changed = true;
        }
    });
    changed
}
