// SPDX-License-Identifier: MIT
// Copyright (c) 2026 小思分布式人工智能平台
use crate::app::XiaosiApp;
use crate::components::{self, ComponentSection};
use crate::theme::Theme;
use crate::ui::widgets::{self, alpha};
use egui::{
    pos2, vec2, Align2, Frame, FontId, Layout, Margin, Rect, Response, Rounding, Sense, Stroke, Ui,
};

impl XiaosiApp {
    pub(crate) fn page_components(&mut self, ui: &mut Ui) {
        let theme = self.theme.clone();
        widgets::page_header(ui, &theme, "组件", "托盘、浮窗与任务栏显示");

        ui.horizontal_top(|ui| {
            ui.allocate_ui_with_layout(
                vec2(188.0, 200.0),
                Layout::top_down(egui::Align::LEFT),
                |ui| {
                    ui.set_width(188.0);
                    for section in ComponentSection::ALL {
                        let selected = self.components.active == section;
                        if rail_item(ui, &theme, section.glyph(), section.title(), selected).clicked()
                        {
                            self.components.active = section;
                        }
                        ui.add_space(2.0);
                    }
                },
            );
            ui.add_space(16.0);
            ui.vertical(|ui| {
                match self.components.active {
                    ComponentSection::Tray => self.components_tray(ui),
                    ComponentSection::Desktop => self.components_desktop(ui),
                    ComponentSection::Taskbar => self.components_taskbar(ui),
                    ComponentSection::Thresholds => self.components_thresholds(ui),
                    ComponentSection::More => self.components_more(ui),
                }
            });
        });

        ui.add_space(10.0);
        ui.horizontal(|ui| {
            ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(
                    egui::RichText::new("设置会自动保存并立即生效")
                        .size(10.0)
                        .color(theme.secondary),
                );
            });
        });

        self.components_tune_taskbar(ui.ctx());
    }

    fn components_tray(&mut self, ui: &mut Ui) {
        let theme = self.theme.clone();
        ui.add_space(6.0);

        let mut tray_icon = self.cfg.show_tray;
        component_row(ui, &theme, "盘", "托盘图标", "在通知区域显示应用图标", |ui| {
            if bool_switch(ui, &mut tray_icon) {
                self.cfg.show_tray = tray_icon;
                self.cfg.save();
            }
        });

        component_row(ui, &theme, "卡", "悬浮卡片", "点击托盘图标时显示悬浮卡片", |ui| {
            self.pref_switch(ui, "tray_card", true);
        });

        component_row(
            ui,
            &theme,
            "键",
            "右键单击托盘图标",
            "右键点击托盘图标时执行的动作",
            |ui| {
                self.pref_segment(
                    ui,
                    "tray_right_click",
                    &[("menu", "菜单"), ("panel", "打开面板")],
                    "menu",
                );
            },
        );

        component_row(
            ui,
            &theme,
            "关",
            "关闭窗口时停留在托盘",
            "关闭主窗口后继续在后台运行",
            |ui| {
                self.pref_switch(ui, "tray_close_to_tray", true);
            },
        );

        component_row(ui, &theme, "开", "从托盘打开", "从托盘激活时打开的页面", |ui| {
            self.pref_combo(
                ui,
                "tray_open",
                &["打开面板", "桌面监控", "任务栏监控", "组件设置"],
                "打开面板",
                130.0,
            );
        });

        component_row(
            ui,
            &theme,
            "刷",
            "后台常驻时的刷新间隔",
            "窗口隐藏后继续采样的频率",
            |ui| {
                self.pref_combo(
                    ui,
                    "tray_interval",
                    &["每 1 秒", "每 2 秒", "每 5 秒", "每 10 秒", "每 30 秒"],
                    "每 5 秒",
                    110.0,
                );
            },
        );
    }

    fn components_desktop(&mut self, ui: &mut Ui) {
        let theme = self.theme.clone();
        ui.add_space(6.0);

        let mut desktop_monitor = self.cfg.show_desktop_monitor;
        component_row(
            ui,
            &theme,
            "窗",
            "桌面监控",
            "在桌面上显示实时读数浮窗",
            |ui| {
                if bool_switch(ui, &mut desktop_monitor) {
                    self.cfg.show_desktop_monitor = desktop_monitor;
                    self.cfg.save();
                }
            },
        );

        self.components_readings_card(ui);

        component_row(ui, &theme, "方", "显示方式", "浮窗或横条的排布方式", |ui| {
            self.pref_segment(
                ui,
                "desktop_mode",
                &[("panel", "面板"), ("bar", "横条")],
                "panel",
            );
        });

        component_row(ui, &theme, "样", "样式", "读数在浮窗中的呈现方式", |ui| {
            self.component_style_picker(ui);
        });

        component_row(ui, &theme, "组", "分组", "多个读数之间的分隔方式", |ui| {
            self.pref_segment(
                ui,
                "desktop_group",
                &[("card", "卡片"), ("bar", "色条"), ("line", "分隔线")],
                "card",
            );
        });

        component_row(ui, &theme, "顶", "置顶显示", "浮窗始终显示在其他窗口上方", |ui| {
            self.pref_switch(ui, "desktop_topmost", true);
        });

        component_row(ui, &theme, "锁", "锁定位置", "禁止拖动浮窗改变位置", |ui| {
            self.pref_switch(ui, "desktop_locked", false);
        });

        component_row(ui, &theme, "穿", "鼠标穿透", "鼠标点击直接穿过浮窗", |ui| {
            self.pref_switch(ui, "desktop_click_through", false);
        });

        component_row(ui, &theme, "透", "不透明度", "浮窗背景的透明程度", |ui| {
            self.pref_combo(
                ui,
                "desktop_opacity",
                &["100%", "90%", "80%", "70%", "60%", "50%", "40%", "30%"],
                "80%",
                80.0,
            );
        });
    }

    fn components_taskbar(&mut self, ui: &mut Ui) {
        let theme = self.theme.clone();
        ui.add_space(6.0);

        let mut taskbar_monitor = self.cfg.show_taskbar_monitor;
        component_row(
            ui,
            &theme,
            "栏",
            "任务栏监控",
            "在任务栏中显示实时读数",
            |ui| {
                if bool_switch(ui, &mut taskbar_monitor) {
                    self.cfg.show_taskbar_monitor = taskbar_monitor;
                    self.cfg.save();
                }
            },
        );

        self.components_readings_card(ui);

        component_row(
            ui,
            &theme,
            "样",
            "显示样式",
            "任务栏读数的排布与紧凑程度",
            |ui| {
                if widgets::pill_button(ui, &theme, "调整各项", false, Some(96.0)).clicked() {
                    self.components.show_tune_taskbar = true;
                }
                self.pref_segment(
                    ui,
                    "taskbar_style",
                    &[
                        ("standard", "标准"),
                        ("compact", "紧凑"),
                        ("smooth", "平稳"),
                        ("custom", "自定义"),
                    ],
                    "standard",
                );
            },
        );

        component_row(ui, &theme, "字", "字体", "任务栏读数的字号", |ui| {
            self.pref_segment(
                ui,
                "taskbar_font_size",
                &[("small", "小"), ("medium", "中"), ("large", "大")],
                "medium",
            );
        });

        component_row(ui, &theme, "体", "字体", "任务栏读数使用的字体", |ui| {
            if widgets::pill_button(ui, &theme, "恢复默认", false, Some(88.0)).clicked() {
                self.cfg
                    .component_prefs
                    .insert("taskbar_font_family".to_owned(), "Microsoft YaHei UI".to_owned());
                self.cfg.save();
            }
            self.pref_combo(
                ui,
                "taskbar_font_family",
                &[
                    "Microsoft YaHei UI",
                    "Microsoft YaHei",
                    "Segoe UI",
                    "Consolas",
                    "SimSun",
                    "Arial",
                ],
                "Microsoft YaHei UI",
                170.0,
            );
        });

        component_row(ui, &theme, "透", "不透明度", "任务栏读数的透明程度", |ui| {
            self.pref_combo(
                ui,
                "taskbar_opacity",
                &["100%", "90%", "80%", "70%", "60%", "50%", "40%", "30%"],
                "90%",
                80.0,
            );
        });

        component_row(ui, &theme, "位", "位置", "读数在任务栏中的位置", |ui| {
            self.pref_segment(
                ui,
                "taskbar_position",
                &[("tray", "托盘旁"), ("left", "任务栏左侧")],
                "tray",
            );
        });

        component_row(ui, &theme, "屏", "显示器", "任务栏读数所在的显示器", |ui| {
            self.pref_combo(
                ui,
                "taskbar_monitor_display",
                &["主显示器", "副显示器", "所有显示器"],
                "主显示器",
                110.0,
            );
        });
    }

    fn components_thresholds(&mut self, ui: &mut Ui) {
        let theme = self.theme.clone();
        ui.add_space(6.0);
        ui.label(
            egui::RichText::new("偏高与严重")
                .size(12.0)
                .strong()
                .color(theme.text),
        );
        ui.add_space(8.0);

        let readings = components::current_readings(&self.snapshot);
        row_card(ui, &theme, |ui| {
            ui.set_width(ui.available_width());
            egui::Grid::new("threshold_grid")
                .num_columns(5)
                .spacing([12.0, 6.0])
                .show(ui, |ui| {
                    for (index, title) in ["读数", "当前", "偏高", "严重", "持续"].iter().enumerate()
                    {
                        ui.add_sized(
                            [if index == 0 { 120.0 } else { 96.0 }, 18.0],
                            egui::Label::new(
                                egui::RichText::new(*title)
                                    .size(9.5)
                                    .strong()
                                    .color(theme.secondary),
                            ),
                        );
                    }
                    ui.end_row();
                    for (label, key, warn_default, critical_default) in components::THRESHOLD_ROWS
                    {
                        ui.add_sized(
                            [120.0, 22.0],
                            egui::Label::new(
                                egui::RichText::new(*label).size(11.0).color(theme.text),
                            ),
                        );
                        ui.add_sized(
                            [96.0, 22.0],
                            egui::Label::new(
                                egui::RichText::new(
                                    readings
                                        .get(key)
                                        .cloned()
                                        .unwrap_or_else(|| "—".to_owned()),
                                )
                                .size(10.5)
                                .color(theme.secondary),
                            ),
                        );
                        let warn_key = format!("threshold_{}_warn", key);
                        let mut warn_value = components::pref_text(
                            &self.cfg.component_prefs,
                            &warn_key,
                            warn_default,
                        );
                        if ui
                            .add_sized([64.0, 24.0], egui::TextEdit::singleline(&mut warn_value))
                            .changed()
                        {
                            self.cfg.component_prefs.insert(warn_key, warn_value);
                            self.cfg.save();
                        }
                        let critical_key = format!("threshold_{}_critical", key);
                        let mut critical_value = components::pref_text(
                            &self.cfg.component_prefs,
                            &critical_key,
                            critical_default,
                        );
                        if ui
                            .add_sized(
                                [64.0, 24.0],
                                egui::TextEdit::singleline(&mut critical_value),
                            )
                            .changed()
                        {
                            self.cfg.component_prefs.insert(critical_key, critical_value);
                            self.cfg.save();
                        }
                        self.pref_combo(
                            ui,
                            &format!("threshold_{}_hold", key),
                            components::HOLD_OPTIONS,
                            "立即",
                            96.0,
                        );
                        ui.end_row();
                    }
                });

            ui.add_space(10.0);
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new("超过阈值时在托盘提示，并写入历史记录。")
                        .size(10.0)
                        .color(theme.secondary),
                );
                ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
                    if widgets::pill_button(ui, &theme, "恢复默认", false, Some(88.0)).clicked() {
                        self.reset_thresholds();
                    }
                });
            });
        });
    }

    fn components_more(&mut self, ui: &mut Ui) {
        let theme = self.theme.clone();
        ui.add_space(6.0);
        ui.label(
            egui::RichText::new("已安装的组件")
                .size(12.0)
                .strong()
                .color(theme.text),
        );
        ui.add_space(8.0);

        let mut target: Option<ComponentSection> = None;
        for (glyph, title, description, section) in [
            (
                "盘",
                "托盘",
                "通知区域图标、悬浮卡片与后台常驻",
                ComponentSection::Tray,
            ),
            ("窗", "桌面监控", "桌面浮窗与横条读数", ComponentSection::Desktop),
            ("栏", "任务栏监控", "任务栏内的实时读数", ComponentSection::Taskbar),
            ("限", "阈值", "偏高与严重阈值的提示规则", ComponentSection::Thresholds),
        ] {
            component_row(ui, &theme, glyph, title, description, |ui| {
                if widgets::pill_button(ui, &theme, "查看", false, Some(72.0)).clicked() {
                    target = Some(section);
                }
                ui.label(
                    egui::RichText::new("已启用")
                        .size(10.0)
                        .color(theme.secondary),
                );
            });
        }
        if let Some(section) = target {
            self.components.active = section;
        }

        ui.add_space(10.0);
        ui.label(
            egui::RichText::new("更多组件将在后续版本提供。")
                .size(11.0)
                .color(theme.secondary),
        );
    }

    fn components_readings_card(&mut self, ui: &mut Ui) {
        let theme = self.theme.clone();
        row_card(ui, &theme, |ui| {
            ui.set_width(ui.available_width());
            ui.label(
                egui::RichText::new("显示的读数")
                    .size(10.0)
                    .strong()
                    .color(theme.text),
            );
            ui.add_space(6.0);
            for (title, items) in components::READING_GROUPS {
                ui.horizontal_top(|ui| {
                    ui.add_sized(
                        [80.0, 18.0],
                        egui::Label::new(
                            egui::RichText::new(*title)
                                .size(9.5)
                                .color(theme.secondary),
                        ),
                    );
                    ui.vertical(|ui| {
                        for chunk in items.chunks(4) {
                            ui.horizontal(|ui| {
                                for (label, key, default) in chunk {
                                    let mut value = components::pref_bool(
                                        &self.cfg.component_prefs,
                                        key,
                                        *default,
                                    );
                                    if ui.checkbox(&mut value, *label).changed() {
                                        self.cfg
                                            .component_prefs
                                            .insert((*key).to_owned(), value.to_string());
                                        self.cfg.save();
                                    }
                                }
                            });
                        }
                    });
                });
            }
        });
    }

    fn component_style_picker(&mut self, ui: &mut Ui) {
        let theme = self.theme.clone();
        let current = components::pref_text(&self.cfg.component_prefs, "desktop_style", "curve");
        let mut chosen: Option<&'static str> = None;
        // 在右对齐布局中逆序添加，使视觉顺序为 列表 / 曲线 / 仪表。
        for (kind, label) in [("gauge", "仪表"), ("curve", "曲线"), ("list", "列表")] {
            let selected = current == kind;
            let (rect, response) = ui.allocate_exact_size(vec2(92.0, 64.0), Sense::click());
            let painter = ui.painter();
            painter.rect_filled(
                rect,
                Rounding::same(6.0),
                if selected {
                    theme.accent_light
                } else {
                    theme.input_bg
                },
            );
            painter.rect_stroke(
                rect,
                Rounding::same(6.0),
                Stroke::new(
                    if selected { 2.0 } else { 1.0 },
                    if selected { theme.accent } else { theme.border },
                ),
            );
            let color = if selected {
                theme.accent
            } else {
                theme.secondary
            };
            match kind {
                "list" => {
                    for index in 0..3 {
                        let y = rect.top() + 15.0 + index as f32 * 11.0;
                        painter.circle_filled(pos2(rect.left() + 14.0, y), 2.0, color);
                        painter.line_segment(
                            [
                                pos2(rect.left() + 22.0, y),
                                pos2(rect.left() + 78.0 - index as f32 * 12.0, y),
                            ],
                            Stroke::new(2.0, color),
                        );
                    }
                }
                "curve" => {
                    let points: Vec<egui::Pos2> = (0..25)
                        .map(|index| {
                            let x = rect.left() + 10.0 + index as f32 * 3.0;
                            let y = rect.top() + 26.0 - 11.0 * (index as f32 / 3.2).sin();
                            pos2(x, y)
                        })
                        .collect();
                    painter.add(egui::Shape::line(points, Stroke::new(2.0, color)));
                }
                _ => {
                    let center = pos2(rect.center().x, rect.top() + 30.0);
                    let radius = 15.0;
                    let points: Vec<egui::Pos2> = (0..=22)
                        .map(|step| {
                            let angle = (200.0 - 220.0 * step as f32 / 22.0).to_radians();
                            pos2(
                                center.x + radius * angle.cos(),
                                center.y - radius * angle.sin(),
                            )
                        })
                        .collect();
                    painter.add(egui::Shape::line(points, Stroke::new(3.0, color)));
                    painter.line_segment(
                        [center, pos2(center.x + 9.0, center.y - 9.0)],
                        Stroke::new(2.0, color),
                    );
                }
            }
            painter.text(
                pos2(rect.center().x, rect.top() + 55.0),
                Align2::CENTER_CENTER,
                label,
                FontId::proportional(8.0),
                color,
            );
            if response.clicked() {
                chosen = Some(kind);
            }
        }
        if let Some(value) = chosen {
            self.cfg
                .component_prefs
                .insert("desktop_style".to_owned(), value.to_owned());
            self.cfg.save();
        }
    }

    fn pref_switch(&mut self, ui: &mut Ui, key: &str, default: bool) {
        let mut value = components::pref_bool(&self.cfg.component_prefs, key, default);
        if bool_switch(ui, &mut value) {
            self.cfg
                .component_prefs
                .insert(key.to_owned(), value.to_string());
            self.cfg.save();
        }
    }

    fn pref_segment(&mut self, ui: &mut Ui, key: &str, options: &[(&str, &str)], default: &str) {
        let current = components::pref_text(&self.cfg.component_prefs, key, default);
        let theme = self.theme.clone();
        let mut chosen: Option<String> = None;
        for (value, label) in options.iter().rev() {
            if widgets::pill_small(ui, &theme, label, current == *value).clicked() {
                chosen = Some((*value).to_owned());
            }
        }
        if let Some(value) = chosen {
            self.cfg.component_prefs.insert(key.to_owned(), value);
            self.cfg.save();
        }
    }

    fn pref_combo(&mut self, ui: &mut Ui, key: &str, options: &[&str], default: &str, width: f32) {
        let current = components::pref_text(&self.cfg.component_prefs, key, default);
        let mut chosen: Option<String> = None;
        egui::ComboBox::from_id_salt(key)
            .selected_text(current.clone())
            .width(width)
            .show_ui(ui, |ui| {
                for option in options {
                    if ui.selectable_label(current == *option, *option).clicked() {
                        chosen = Some((*option).to_owned());
                    }
                }
            });
        if let Some(value) = chosen {
            self.cfg.component_prefs.insert(key.to_owned(), value);
            self.cfg.save();
        }
    }

    fn reset_thresholds(&mut self) {
        for (_, key, warn, critical) in components::THRESHOLD_ROWS {
            self.cfg
                .component_prefs
                .insert(format!("threshold_{}_warn", key), (*warn).to_owned());
            self.cfg
                .component_prefs
                .insert(format!("threshold_{}_critical", key), (*critical).to_owned());
            self.cfg
                .component_prefs
                .insert(format!("threshold_{}_hold", key), "立即".to_owned());
        }
        self.cfg.save();
        self.toast("阈值已恢复默认");
    }

    fn components_tune_taskbar(&mut self, ctx: &egui::Context) {
        if !self.components.show_tune_taskbar {
            return;
        }
        let theme = self.theme.clone();
        let mut open = true;
        let mut close = false;
        egui::Window::new("调整各项")
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .default_width(360.0)
            .anchor(Align2::CENTER_CENTER, vec2(0.0, 0.0))
            .frame(
                Frame::window(&ctx.style())
                    .fill(theme.card_bg)
                    .rounding(Rounding::same(12.0))
                    .inner_margin(Margin::same(16.0)),
            )
            .show(ctx, |ui| {
                ui.label(
                    egui::RichText::new("任务栏读数显示的项")
                        .size(11.0)
                        .strong()
                        .color(theme.text),
                );
                ui.add_space(6.0);
                egui::Grid::new("taskbar_item_grid")
                    .num_columns(2)
                    .spacing([24.0, 6.0])
                    .show(ui, |ui| {
                        for (index, (label, key, default)) in
                            components::TASKBAR_ITEMS.iter().enumerate()
                        {
                            let mut value =
                                components::pref_bool(&self.cfg.component_prefs, key, *default);
                            if ui.checkbox(&mut value, *label).changed() {
                                self.cfg
                                    .component_prefs
                                    .insert((*key).to_owned(), value.to_string());
                                self.cfg.save();
                            }
                            if index % 2 == 1 {
                                ui.end_row();
                            }
                        }
                        if components::TASKBAR_ITEMS.len() % 2 == 1 {
                            ui.end_row();
                        }
                    });
                ui.add_space(10.0);
                ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
                    if widgets::pill_button(ui, &theme, "关闭", true, Some(96.0)).clicked() {
                        close = true;
                    }
                });
            });
        self.components.show_tune_taskbar = open && !close;
    }
}

fn bool_switch(ui: &mut Ui, value: &mut bool) -> bool {
    ui.add(widgets::ToggleSwitch { on: value }).changed()
}

/// 组件页单行卡片：左侧图标、标题与说明，右侧控件容器。
fn component_row(
    ui: &mut Ui,
    theme: &Theme,
    glyph: &str,
    title: &str,
    description: &str,
    add: impl FnOnce(&mut Ui),
) {
    row_card(ui, theme, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            glyph_chip(ui, theme, glyph);
            ui.add_space(2.0);
            ui.vertical(|ui| {
                ui.label(egui::RichText::new(title).size(12.0).color(theme.text));
                ui.label(
                    egui::RichText::new(description)
                        .size(10.0)
                        .color(theme.secondary),
                );
            });
            ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
                add(ui);
            });
        });
    });
    ui.add_space(3.0);
}

fn row_card<R>(ui: &mut Ui, theme: &Theme, add: impl FnOnce(&mut Ui) -> R) -> R {
    Frame::none()
        .fill(theme.card_bg)
        .stroke(Stroke::new(1.0, theme.card_border))
        .rounding(Rounding::same(10.0))
        .inner_margin(Margin::symmetric(12.0, 10.0))
        .show(ui, add)
        .inner
}

fn glyph_chip(ui: &mut Ui, theme: &Theme, glyph: &str) {
    let (rect, _) = ui.allocate_exact_size(vec2(26.0, 26.0), Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(rect, Rounding::same(7.0), alpha(theme.accent, 26));
    painter.text(
        rect.center(),
        Align2::CENTER_CENTER,
        glyph,
        FontId::proportional(11.0),
        theme.accent_soft,
    );
}

fn rail_item(
    ui: &mut Ui,
    theme: &Theme,
    glyph: &str,
    title: &str,
    selected: bool,
) -> Response {
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 34.0), Sense::click());
    let painter = ui.painter();
    if selected {
        painter.rect_filled(rect, Rounding::same(8.0), theme.sidebar_active_bg);
        painter.rect_filled(
            Rect::from_min_size(rect.min + vec2(0.0, 8.0), vec2(3.0, 18.0)),
            Rounding::same(1.5),
            theme.accent,
        );
    } else if response.hovered() {
        painter.rect_filled(rect, Rounding::same(8.0), theme.hover_bg);
    }
    let chip = Rect::from_min_size(
        pos2(rect.left() + 10.0, rect.center().y - 11.0),
        vec2(22.0, 22.0),
    );
    painter.rect_filled(
        chip,
        Rounding::same(6.0),
        alpha(
            if selected {
                theme.accent
            } else {
                theme.secondary
            },
            30,
        ),
    );
    painter.text(
        chip.center(),
        Align2::CENTER_CENTER,
        glyph,
        FontId::proportional(11.0),
        if selected {
            theme.accent
        } else {
            theme.secondary
        },
    );
    painter.text(
        pos2(chip.right() + 9.0, rect.center().y),
        Align2::LEFT_CENTER,
        title,
        FontId::proportional(12.0),
        if selected { theme.accent } else { theme.text },
    );
    response
}
