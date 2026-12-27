// SPDX-License-Identifier: MIT
// Copyright (c) 2026 小思分布式人工智能平台
use crate::theme::{lerp_color, Theme};
use egui::{
    pos2, vec2, Align2, Color32, FontId, Margin, Response, Rounding, Sense, Stroke, Ui, Widget,
};

/// 半透明色，用于图标底板、填充等。
pub fn alpha(color: Color32, a: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), a)
}

/// Argus 风格圆角卡片：纯色填充 + 1px 细描边，无阴影。
pub fn card<R>(ui: &mut Ui, theme: &Theme, add: impl FnOnce(&mut Ui) -> R) -> R {
    egui::Frame::none()
        .fill(theme.card_bg)
        .stroke(Stroke::new(1.0, theme.card_border))
        .rounding(Rounding::same(10.0))
        .inner_margin(Margin::symmetric(16.0, 14.0))
        .show(ui, add)
        .inner
}

/// 页面标题 + 说明（紧凑版，页面顶部不再使用大标题）。
pub fn page_header(ui: &mut Ui, theme: &Theme, title: &str, subtitle: &str) {
    ui.add_space(2.0);
    ui.label(
        egui::RichText::new(title)
            .size(13.0)
            .strong()
            .color(theme.text),
    );
    ui.label(
        egui::RichText::new(subtitle)
            .size(10.0)
            .color(theme.secondary),
    );
    ui.add_space(6.0);
}

/// 小号状态标签。
pub fn chip(ui: &mut Ui, color: Color32, text: &str) -> Response {
    let galley = ui
        .painter()
        .layout_no_wrap(text.to_owned(), FontId::proportional(11.0), color);
    let pad = vec2(8.0, 3.0);
    let size = galley.size() + pad * 2.0;
    let (rect, resp) = ui.allocate_exact_size(size, Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(rect, Rounding::same(9.0), alpha(color, 30));
    painter.galley(rect.min + pad, galley, color);
    resp
}

/// Argus 风格实心圆角按钮：圆角 6px、高度 35px，悬停提亮一档。
pub fn pill_button(
    ui: &mut Ui,
    theme: &Theme,
    text: &str,
    primary: bool,
    width: Option<f32>,
) -> Response {
    let width = width.unwrap_or_else(|| ui.available_width());
    let (rect, resp) = ui.allocate_exact_size(vec2(width, 35.0), Sense::click());
    let fill = if primary {
        if resp.hovered() {
            theme.button_hover
        } else {
            theme.accent
        }
    } else if resp.hovered() {
        theme.hover_bg
    } else {
        theme.input_bg
    };
    let painter = ui.painter();
    painter.rect_filled(rect, Rounding::same(6.0), fill);
    if !primary {
        painter.rect_stroke(rect, Rounding::same(6.0), Stroke::new(1.0, theme.border));
    }
    painter.text(
        rect.center(),
        Align2::CENTER_CENTER,
        text,
        FontId::proportional(13.0),
        if primary { theme.accent_fg } else { theme.text },
    );
    resp
}

/// 小号胶囊按钮（主题变体、语言切换等）。
pub fn pill_small(ui: &mut Ui, theme: &Theme, text: &str, selected: bool) -> Response {
    let galley = ui
        .painter()
        .layout_no_wrap(text.to_owned(), FontId::proportional(12.0), theme.text);
    let pad = vec2(12.0, 6.0);
    let (rect, resp) = ui.allocate_exact_size(galley.size() + pad * 2.0, Sense::click());
    let fill = if selected {
        theme.accent_light
    } else if resp.hovered() {
        theme.hover_bg
    } else {
        theme.input_bg
    };
    let painter = ui.painter();
    painter.rect_filled(rect, Rounding::same(6.0), fill);
    painter.rect_stroke(
        rect,
        Rounding::same(6.0),
        Stroke::new(1.0, if selected { theme.accent } else { theme.border }),
    );
    painter.galley(
        rect.min + pad,
        galley,
        if selected { theme.accent_soft } else { theme.text },
    );
    resp
}

/// Windows 11 / Argus 同款开关：56×30 轨道、23px 白色圆点、200ms 缓动。
pub struct ToggleSwitch<'a> {
    pub on: &'a mut bool,
}

impl Widget for ToggleSwitch<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let (rect, mut resp) = ui.allocate_exact_size(vec2(56.0, 30.0), Sense::click());
        if resp.clicked() {
            *self.on = !*self.on;
            resp.mark_changed();
        }
        let t = ui.ctx().animate_bool_with_time(resp.id, *self.on, 0.2);
        let track = lerp_color(
            Color32::from_rgb(0x30, 0x33, 0x3C),
            Color32::from_rgb(0x17, 0x8A, 0xFD),
            t,
        );
        let painter = ui.painter();
        painter.rect_filled(
            rect.translate(vec2(0.0, 2.0)),
            Rounding::same(15.0),
            Color32::from_rgba_unmultiplied(0, 0, 0, 36),
        );
        painter.rect_filled(rect, Rounding::same(15.0), track);
        let knob_r = 11.5;
        let left = rect.left() + 3.5 + knob_r;
        let right = rect.right() - 3.5 - knob_r;
        let x = left + (right - left) * t;
        painter.circle_filled(pos2(x, rect.center().y), knob_r, Color32::WHITE);
        resp
    }
}

/// 设置行：左侧标题（可选说明），右侧任意控件。
pub fn setting_row(
    ui: &mut Ui,
    theme: &Theme,
    title: &str,
    desc: Option<&str>,
    add: impl FnOnce(&mut Ui),
) {
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.label(
                egui::RichText::new(title)
                    .size(13.0)
                    .color(theme.text),
            );
            if let Some(desc) = desc {
                ui.label(
                    egui::RichText::new(desc)
                        .size(10.5)
                        .color(theme.secondary),
                );
            }
        });
        ui.with_layout(
            egui::Layout::right_to_left(egui::Align::Center),
            |ui| {
                add(ui);
            },
        );
    });
}

/// 键值行，用于硬件规格与详情。
pub fn kv_row(ui: &mut Ui, theme: &Theme, key: &str, value: &str) {
    ui.horizontal(|ui| {
        ui.label(egui::RichText::new(key).size(12.0).color(theme.secondary));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(egui::RichText::new(value).size(12.5).color(theme.text));
        });
    });
}

/// 自绘汉堡按钮（折叠/展开侧边栏）。
pub fn hamburger(ui: &mut Ui, theme: &Theme) -> Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(30.0, 30.0), Sense::click());
    if resp.hovered() {
        ui.painter()
            .rect_filled(rect, Rounding::same(6.0), theme.hover_bg);
    }
    let painter = ui.painter();
    let cx = rect.center().x;
    let cy = rect.center().y;
    for offset in [-5.0f32, 0.0, 5.0] {
        painter.line_segment(
            [pos2(cx - 8.0, cy + offset), pos2(cx + 8.0, cy + offset)],
            Stroke::new(1.6, theme.secondary),
        );
    }
    resp
}

/// 左侧导航项：圆角胶囊选中 + 图标色块，折叠时只显示图标。
pub fn nav_item(
    ui: &mut Ui,
    theme: &Theme,
    label: &str,
    glyph: &str,
    color: Color32,
    selected: bool,
    collapsed: bool,
) -> Response {
    let height = 36.0;
    let width = ui.available_width();
    let (rect, resp) = ui.allocate_exact_size(vec2(width, height), Sense::click());
    let painter = ui.painter();
    if selected {
        painter.rect_filled(rect, Rounding::same(8.0), theme.sidebar_active_bg);
    } else if resp.hovered() {
        painter.rect_filled(rect, Rounding::same(8.0), theme.hover_bg);
    }

    let chip_size = 22.0;
    let chip_x = if collapsed {
        rect.center().x - chip_size / 2.0
    } else {
        rect.left() + 10.0
    };
    let chip_rect = egui::Rect::from_min_size(
        pos2(chip_x, rect.center().y - chip_size / 2.0),
        vec2(chip_size, chip_size),
    );
    painter.rect_filled(chip_rect, Rounding::same(6.0), alpha(color, 38));
    painter.text(
        chip_rect.center(),
        Align2::CENTER_CENTER,
        glyph,
        FontId::proportional(11.0),
        color,
    );
    if !collapsed {
        painter.text(
            pos2(chip_rect.right() + 9.0, rect.center().y),
            Align2::LEFT_CENTER,
            label,
            FontId::proportional(12.5),
            if selected { theme.text } else { theme.secondary },
        );
    }
    resp
}

/* ------------------------- Argus 0.8.0 风格控件 ------------------------- */

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Icon {
    Download,
    Minimize,
    Maximize,
    Restore,
    Close,
    Grid,
    List,
    Hide,
    Split,
    Refresh,
    More,
    Display,
    Copy,
    Bulb,
    Power,
    Search,
    ChevronDown,
    ChevronRight,
    ChevronUp,
    Chip,
    Memory,
    Storage,
    Gpu,
    Network,
    Wifi,
}

/// 细线条矢量图标，尺寸由传入矩形决定。
pub fn draw_icon(painter: &egui::Painter, rect: egui::Rect, icon: Icon, color: Color32, width: f32) {
    use std::f32::consts::{FRAC_PI_2, PI, TAU};
    let stroke = Stroke::new(width, color);
    let c = rect.center();
    let (left, right, top, bottom) = (rect.left(), rect.right(), rect.top(), rect.bottom());
    let (w, h) = (rect.width(), rect.height());
    match icon {
        Icon::Minimize => {
            painter.line_segment([pos2(left, c.y), pos2(right, c.y)], stroke);
        }
        Icon::Maximize => {
            painter.rect_stroke(rect, Rounding::same(1.5), stroke);
        }
        Icon::Restore => {
            painter.rect_stroke(
                egui::Rect::from_min_max(pos2(left + w * 0.18, top), pos2(right, bottom - h * 0.18)),
                Rounding::same(1.5),
                stroke,
            );
            painter.rect_stroke(
                egui::Rect::from_min_max(pos2(left, top + h * 0.18), pos2(right - w * 0.18, bottom)),
                Rounding::same(1.5),
                stroke,
            );
        }
        Icon::Close => {
            painter.line_segment([pos2(left, top), pos2(right, bottom)], stroke);
            painter.line_segment([pos2(right, top), pos2(left, bottom)], stroke);
        }
        Icon::Download => {
            painter.line_segment([pos2(c.x, top), pos2(c.x, bottom - h * 0.26)], stroke);
            painter.line_segment([pos2(c.x - w * 0.22, bottom - h * 0.46), pos2(c.x, bottom - h * 0.22)], stroke);
            painter.line_segment([pos2(c.x + w * 0.22, bottom - h * 0.46), pos2(c.x, bottom - h * 0.22)], stroke);
            painter.line_segment([pos2(left, bottom), pos2(right, bottom)], stroke);
        }
        Icon::Search => {
            let radius = w * 0.32;
            let center = pos2(left + w * 0.42, top + h * 0.42);
            painter.circle_stroke(center, radius, stroke);
            painter.line_segment(
                [
                    pos2(center.x + radius * 0.72, center.y + radius * 0.72),
                    pos2(right, bottom),
                ],
                stroke,
            );
        }
        Icon::Grid => {
            let s = w * 0.34;
            let gap = w * 0.14;
            for (dx, dy) in [(-1.0f32, -1.0f32), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
                let min = pos2(
                    c.x + dx * (s + gap) / 2.0 - s / 2.0,
                    c.y + dy * (s + gap) / 2.0 - s / 2.0,
                );
                painter.rect_filled(
                    egui::Rect::from_min_size(min, vec2(s, s)),
                    Rounding::same(1.2),
                    color,
                );
            }
        }
        Icon::List => {
            for i in 0..3 {
                let y = top + h * (0.18 + 0.32 * i as f32);
                painter.rect_filled(
                    egui::Rect::from_min_size(pos2(left, y - 2.0), vec2(4.0, 4.0)),
                    Rounding::same(1.0),
                    color,
                );
                painter.line_segment([pos2(left + 7.0, y), pos2(right, y)], stroke);
            }
        }
        Icon::Hide => {
            let n = 12;
            let top_pts: Vec<egui::Pos2> = (0..=n)
                .map(|i| {
                    let t = i as f32 / n as f32;
                    pos2(left + w * t, c.y - h * 0.26 * (t * PI).sin())
                })
                .collect();
            let bottom_pts: Vec<egui::Pos2> = (0..=n)
                .map(|i| {
                    let t = i as f32 / n as f32;
                    pos2(left + w * t, c.y + h * 0.26 * (t * PI).sin())
                })
                .collect();
            painter.add(egui::Shape::line(top_pts, stroke));
            painter.add(egui::Shape::line(bottom_pts, stroke));
            painter.circle_filled(c, w * 0.075, color);
            painter.line_segment([pos2(left + w * 0.12, bottom), pos2(right - w * 0.12, top)], stroke);
        }
        Icon::Split => {
            painter.rect_stroke(rect, Rounding::same(2.0), stroke);
            painter.line_segment([pos2(c.x, top), pos2(c.x, bottom)], stroke);
            painter.rect_filled(
                egui::Rect::from_min_max(pos2(c.x + 1.5, top + 1.5), pos2(right - 1.5, bottom - 1.5)),
                Rounding::same(1.0),
                color,
            );
        }
        Icon::Refresh => {
            let radius = w * 0.35;
            let start = -FRAC_PI_2 + 0.55;
            let end = start + TAU * 0.78;
            let pts: Vec<egui::Pos2> = (0..=20)
                .map(|i| {
                    let a = start + (end - start) * i as f32 / 20.0;
                    pos2(c.x + radius * a.cos(), c.y + radius * a.sin())
                })
                .collect();
            painter.add(egui::Shape::line(pts, stroke));
            let tip = pos2(c.x + radius * end.cos(), c.y + radius * end.sin());
            painter.line_segment([tip, tip + vec2(-w * 0.05, -h * 0.16)], stroke);
            painter.line_segment([tip, tip + vec2(w * 0.16, -h * 0.02)], stroke);
        }
        Icon::More => {
            for dx in [-5.0f32, 0.0, 5.0] {
                painter.circle_filled(c + vec2(dx, 0.0), 1.5, color);
            }
        }
        Icon::Display => {
            let r = egui::Rect::from_min_max(pos2(left, top + h * 0.08), pos2(right, bottom - h * 0.26));
            painter.rect_stroke(r, Rounding::same(2.0), stroke);
            painter.line_segment([pos2(c.x, r.bottom()), pos2(c.x, bottom - h * 0.08)], stroke);
            painter.line_segment(
                [pos2(c.x - w * 0.2, bottom - h * 0.08), pos2(c.x + w * 0.2, bottom - h * 0.08)],
                stroke,
            );
        }
        Icon::Copy => {
            let r1 = egui::Rect::from_min_max(pos2(left + w * 0.24, top), pos2(right, bottom - h * 0.24));
            let r2 = egui::Rect::from_min_max(pos2(left, top + h * 0.24), pos2(right - w * 0.24, bottom));
            painter.rect_stroke(r1, Rounding::same(1.5), stroke);
            painter.rect_stroke(r2, Rounding::same(1.5), stroke);
        }
        Icon::Bulb => {
            painter.circle_stroke(pos2(c.x, c.y - h * 0.1), w * 0.22, stroke);
            painter.line_segment(
                [pos2(c.x, c.y + h * 0.12), pos2(c.x, bottom - h * 0.26)],
                stroke,
            );
            painter.line_segment(
                [pos2(c.x - w * 0.1, bottom - h * 0.14), pos2(c.x + w * 0.1, bottom - h * 0.14)],
                stroke,
            );
            painter.line_segment([pos2(c.x - w * 0.12, bottom), pos2(c.x + w * 0.12, bottom)], stroke);
        }
        Icon::Power => {
            let radius = w * 0.33;
            let start = -FRAC_PI_2 + 0.62;
            let end = start + TAU - 1.24;
            let pts: Vec<egui::Pos2> = (0..=20)
                .map(|i| {
                    let a = start + (end - start) * i as f32 / 20.0;
                    pos2(c.x + radius * a.cos(), c.y + radius * a.sin())
                })
                .collect();
            painter.add(egui::Shape::line(pts, stroke));
            painter.line_segment([pos2(c.x, top), pos2(c.x, c.y - h * 0.02)], stroke);
        }
        Icon::ChevronDown => {
            painter.line_segment([pos2(left + w * 0.18, top + h * 0.32), pos2(c.x, top + h * 0.62)], stroke);
            painter.line_segment([pos2(c.x, top + h * 0.62), pos2(right - w * 0.18, top + h * 0.32)], stroke);
        }
        Icon::ChevronUp => {
            painter.line_segment([pos2(left + w * 0.18, bottom - h * 0.32), pos2(c.x, bottom - h * 0.62)], stroke);
            painter.line_segment([pos2(c.x, bottom - h * 0.62), pos2(right - w * 0.18, bottom - h * 0.32)], stroke);
        }
        Icon::ChevronRight => {
            painter.line_segment([pos2(left + w * 0.34, top + h * 0.18), pos2(left + w * 0.62, c.y)], stroke);
            painter.line_segment([pos2(left + w * 0.62, c.y), pos2(left + w * 0.34, bottom - h * 0.18)], stroke);
        }
        Icon::Chip => {
            let body = rect.shrink(w * 0.2);
            painter.rect_stroke(body, Rounding::same(2.0), stroke);
            painter.rect_stroke(body.shrink(w * 0.14), Rounding::same(1.0), stroke);
            for i in 0..3 {
                let t = 0.28 + 0.22 * i as f32;
                painter.line_segment([pos2(left + w * t, top), pos2(left + w * t, top + h * 0.16)], stroke);
                painter.line_segment(
                    [pos2(left + w * t, bottom - h * 0.16), pos2(left + w * t, bottom)],
                    stroke,
                );
            }
        }
        Icon::Memory => {
            let body = egui::Rect::from_min_max(pos2(left, top + h * 0.22), pos2(right, bottom - h * 0.3));
            painter.rect_stroke(body, Rounding::same(1.5), stroke);
            for i in 0..4 {
                let x = left + w * (0.18 + 0.21 * i as f32);
                painter.line_segment([pos2(x, body.bottom()), pos2(x, bottom)], stroke);
            }
        }
        Icon::Storage => {
            let body = egui::Rect::from_min_max(pos2(left, top + h * 0.16), pos2(right, bottom - h * 0.1));
            painter.rect_stroke(body, Rounding::same(2.0), stroke);
            painter.add(egui::Shape::line(
                (0..=12)
                    .map(|i| {
                        let a = -PI * i as f32 / 12.0;
                        pos2(body.center().x + body.width() * 0.5 * a.cos(), body.top() + h * 0.07 * a.sin().abs())
                    })
                    .collect::<Vec<_>>(),
                stroke,
            ));
            painter.line_segment(
                [pos2(body.left() + w * 0.12, body.top() + h * 0.14), pos2(body.left() + w * 0.12, body.bottom() - h * 0.05)],
                stroke,
            );
        }
        Icon::Gpu => {
            let body = egui::Rect::from_min_max(pos2(left, top + h * 0.14), pos2(right, bottom - h * 0.24));
            painter.rect_stroke(body, Rounding::same(2.0), stroke);
            painter.circle_stroke(body.center(), body.height() * 0.3, stroke);
            painter.line_segment(
                [pos2(body.left() + w * 0.1, bottom - h * 0.08), pos2(body.right() - w * 0.1, bottom - h * 0.08)],
                stroke,
            );
        }
        Icon::Network => {
            let nodes = [
                pos2(left + w * 0.16, top + h * 0.24),
                pos2(left + w * 0.16, bottom - h * 0.16),
                pos2(right - w * 0.14, c.y),
            ];
            for node in nodes {
                painter.circle_filled(node, w * 0.09, color);
            }
            painter.line_segment([nodes[0], nodes[2]], stroke);
            painter.line_segment([nodes[1], nodes[2]], stroke);
        }
        Icon::Wifi => {
            for i in 0..3 {
                let radius = w * (0.18 + 0.16 * i as f32);
                let pts: Vec<egui::Pos2> = (0..=16)
                    .map(|k| {
                        let a = -PI * 0.78 + PI * 0.56 * k as f32 / 16.0;
                        pos2(c.x + radius * a.cos(), bottom - h * 0.18 + radius * a.sin())
                    })
                    .collect();
                painter.add(egui::Shape::line(pts, stroke));
            }
            painter.circle_filled(pos2(c.x, bottom - h * 0.14), w * 0.06, color);
        }
    }
}

/// 标题栏图标按钮：悬停浅底，危险按钮悬停变红。
pub fn icon_button(
    ui: &mut Ui,
    theme: &Theme,
    icon: Icon,
    size: f32,
    selected: bool,
    danger: bool,
) -> Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(size, size), Sense::click());
    let hovered = resp.hovered();
    let painter = ui.painter();
    if hovered || selected {
        let fill = if danger && hovered {
            Color32::from_rgb(0xc4, 0x2b, 0x1c)
        } else if selected {
            theme.active_bg
        } else {
            theme.hover_bg
        };
        painter.rect_filled(rect, Rounding::same(5.0), fill);
    }
    let color = if danger && hovered {
        Color32::WHITE
    } else if hovered || selected {
        theme.text
    } else {
        theme.secondary
    };
    draw_icon(painter, rect.shrink(size * 0.31), icon, color, 1.3);
    resp
}

/// Argus 点阵 logo（3×3）。
pub fn argus_logo(ui: &mut Ui, theme: &Theme, size: f32) -> Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(size, size), Sense::hover());
    let painter = ui.painter();
    let dot = size * 0.15;
    let gap = size * 0.13;
    let start = rect.center() - vec2(gap + dot / 2.0, gap + dot / 2.0);
    let lit = [
        (0, 0, Color32::from_rgb(0xe8, 0xe8, 0xec)),
        (1, 1, Color32::from_rgb(0xe8, 0xe8, 0xec)),
        (2, 1, Color32::from_rgb(0x22, 0xd3, 0xee)),
        (1, 2, Color32::from_rgb(0x60, 0xa5, 0xfa)),
    ];
    for row in 0..3 {
        for col in 0..3 {
            let color = lit
                .iter()
                .find(|(r, c, _)| *r == row && *c == col)
                .map(|(_, _, color)| *color)
                .unwrap_or(Color32::from_rgb(0x3a, 0x3a, 0x42));
            let center = start + vec2(col as f32 * (dot + gap), row as f32 * (dot + gap));
            painter.rect_filled(
                egui::Rect::from_center_size(center, vec2(dot, dot)),
                Rounding::same(1.0),
                color,
            );
        }
    }
    resp
}

/// 标题栏搜索框：左侧放大镜、右侧 Ctrl+F 快捷键胶囊。
pub fn search_field(ui: &mut Ui, theme: &Theme, text: &mut String, width: f32, hint: &str) -> Response {
    let (rect, _) = ui.allocate_exact_size(vec2(width, 26.0), Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(rect, Rounding::same(7.0), theme.input_bg);
    painter.rect_stroke(rect, Rounding::same(7.0), Stroke::new(1.0, theme.border));
    draw_icon(
        painter,
        egui::Rect::from_center_size(rect.left_center() + vec2(15.0, 0.0), vec2(13.0, 13.0)),
        Icon::Search,
        theme.secondary,
        1.2,
    );
    let hotkey = "Ctrl+F";
    let hotkey_galley = painter.layout_no_wrap(
        hotkey.to_owned(),
        FontId::proportional(9.5),
        theme.secondary,
    );
    let hotkey_rect = egui::Rect::from_center_size(
        rect.right_center() - vec2(8.0 + hotkey_galley.size().x / 2.0, 0.0),
        hotkey_galley.size() + vec2(10.0, 4.0),
    );
    painter.rect_stroke(hotkey_rect, Rounding::same(4.0), Stroke::new(1.0, theme.border));
    painter.galley(hotkey_rect.min + vec2(5.0, 2.0), hotkey_galley, theme.secondary);

    let text_rect = egui::Rect::from_min_max(
        rect.left_top() + vec2(27.0, 3.0),
        rect.right_bottom() - vec2(52.0, 3.0),
    );
    let response = ui.put(
        text_rect,
        egui::TextEdit::singleline(text)
            .hint_text(hint)
            .frame(false)
            .font(FontId::proportional(11.5))
            .margin(Margin::ZERO)
            .text_color(theme.text),
    );
    response
}

/// 顶部标签：选中白色文字 + 底部白色下划线（Argus 0.8.0 原样）。
pub fn top_tab(ui: &mut Ui, theme: &Theme, label: &str, selected: bool) -> Response {
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_owned(), FontId::proportional(11.0), theme.text);
    let pad = vec2(5.5, 7.0);
    let (rect, resp) = ui.allocate_exact_size(galley.size() + pad * 2.0, Sense::click());
    let painter = ui.painter();
    if resp.hovered() && !selected {
        painter.rect_filled(rect, Rounding::same(5.0), theme.hover_bg);
    }
    let color = if selected || resp.hovered() {
        theme.text
    } else {
        theme.secondary
    };
    painter.galley(rect.min + pad, galley, color);
    if selected {
        let width = (rect.width() - pad.x * 2.0).max(12.0);
        let x = rect.center().x - width / 2.0;
        let y = rect.bottom() - 1.5;
        painter.line_segment(
            [pos2(x, y), pos2(x + width, y)],
            Stroke::new(2.0, theme.text),
        );
    }
    resp
}

/// 顶部指标卡：色点标签、量程、大数字、细节、波形或进度线。
pub struct MetricSpec<'a> {
    pub label: &'a str,
    pub color: Color32,
    pub value: String,
    pub unit: String,
    pub detail: String,
    pub max_label: String,
    pub data: Vec<f32>,
    pub max_value: f32,
    pub wave: bool,
    pub fill: bool,
    pub progress: Option<f32>,
}

pub fn metric_card(ui: &mut Ui, theme: &Theme, spec: &MetricSpec) -> Response {
    let width = ui.available_width();
    let (rect, resp) = ui.allocate_exact_size(vec2(width, 126.0), Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(rect, Rounding::same(9.0), theme.card_bg);
    painter.rect_stroke(rect, Rounding::same(9.0), Stroke::new(1.0, theme.card_border));

    painter.circle_filled(rect.min + vec2(14.0, 20.0), 2.6, spec.color);
    painter.text(
        rect.min + vec2(21.0, 20.0),
        Align2::LEFT_CENTER,
        spec.label,
        FontId::proportional(10.5),
        theme.secondary,
    );
    painter.text(
        rect.min + vec2(width - 14.0, 20.0),
        Align2::RIGHT_CENTER,
        &spec.max_label,
        FontId::proportional(9.5),
        theme.secondary.gamma_multiply(0.8),
    );
    // 标签行下方的细分隔线（原版用卡片强调色淡染）
    painter.line_segment(
        [
            pos2(rect.min.x + 56.0, rect.min.y + 28.0),
            pos2(rect.max.x - 14.0, rect.min.y + 28.0),
        ],
        Stroke::new(1.0, alpha(spec.color, 26)),
    );

    let value_galley =
        painter.layout_no_wrap(spec.value.clone(), FontId::proportional(34.0), theme.text);
    let value_width = value_galley.size().x;
    let value_pos = rect.min + vec2(14.0, 36.0);
    painter.galley(value_pos, value_galley, theme.text);
    painter.text(
        value_pos + vec2(value_width + 4.0, 39.0),
        Align2::LEFT_BOTTOM,
        spec.unit.as_str(),
        FontId::proportional(13.0),
        theme.secondary,
    );

    if let Some(progress) = spec.progress {
        let y = rect.min.y + 112.0;
        let start = pos2(rect.min.x + 14.0, y);
        let end = pos2(rect.max.x - 14.0, y);
        painter.line_segment([start, end], Stroke::new(1.0, theme.border));
        let filled = pos2(start.x + (end.x - start.x) * progress.clamp(0.0, 1.0), y);
        painter.line_segment([start, filled], Stroke::new(1.4, spec.color));
    }

    if spec.wave && spec.data.len() >= 2 {
        let chart = egui::Rect::from_min_max(
            pos2(rect.min.x + 104.0, rect.min.y + 80.0),
            pos2(rect.max.x - 12.0, rect.max.y - 9.0),
        );
        let max = spec.max_value.max(0.001);
        let step = chart.width() / (spec.data.len() - 1) as f32;
        let points: Vec<egui::Pos2> = spec
            .data
            .iter()
            .enumerate()
            .map(|(index, value)| {
                let v = (value / max).clamp(0.0, 1.0);
                pos2(chart.left() + step * index as f32, chart.bottom() - chart.height() * v)
            })
            .collect();
        if spec.fill {
            // 用三角形带填充曲线下方区域，避免凹多边形三角化失真。
            let mut mesh = egui::Mesh::default();
            let color = alpha(spec.color, 3);
            for (index, point) in points.iter().enumerate() {
                mesh.colored_vertex(*point, color);
                mesh.colored_vertex(pos2(point.x, chart.bottom()), color);
                if index > 0 {
                    let slot = index as u32 * 2;
                    mesh.add_triangle(slot - 2, slot - 1, slot);
                    mesh.add_triangle(slot - 1, slot + 1, slot);
                }
            }
            painter.add(egui::Shape::Mesh(mesh));
        }
        painter.add(egui::Shape::line(points, Stroke::new(1.3, spec.color)));
    }

    // 细节文案最后绘制，保证不会被波形压住。
    painter.text(
        rect.min + vec2(14.0, 84.0),
        Align2::LEFT_TOP,
        &spec.detail,
        FontId::proportional(10.0),
        theme.secondary.gamma_multiply(0.9),
    );
    resp
}

/// 底部状态栏小胶囊（版本号、刷新间隔）。
pub fn status_chip(ui: &mut Ui, theme: &Theme, text: &str) -> Response {
    let galley = ui
        .painter()
        .layout_no_wrap(text.to_owned(), FontId::proportional(9.5), theme.secondary);
    let pad = vec2(7.0, 3.0);
    let (rect, resp) = ui.allocate_exact_size(galley.size() + pad * 2.0, Sense::click());
    let painter = ui.painter();
    painter.rect_filled(rect, Rounding::same(4.0), theme.input_bg);
    painter.rect_stroke(rect, Rounding::same(4.0), Stroke::new(1.0, theme.border));
    painter.galley(rect.min + pad, galley, theme.secondary);
    resp
}

/// 进程/服务图标：彩色圆角方块 + 名称首字。
pub fn process_icon(painter: &egui::Painter, rect: egui::Rect, name: &str) {
    const PALETTE: [Color32; 10] = [
        Color32::from_rgb(0x60, 0xa5, 0xfa),
        Color32::from_rgb(0x4a, 0xde, 0x80),
        Color32::from_rgb(0xf4, 0x72, 0xb6),
        Color32::from_rgb(0xfb, 0xbf, 0x24),
        Color32::from_rgb(0xa7, 0x8b, 0xfa),
        Color32::from_rgb(0x22, 0xd3, 0xee),
        Color32::from_rgb(0xfb, 0x92, 0x3c),
        Color32::from_rgb(0x2d, 0xd4, 0xbf),
        Color32::from_rgb(0xf8, 0x71, 0x71),
        Color32::from_rgb(0x38, 0xbd, 0xf8),
    ];
    let hash = name.bytes().fold(0u32, |acc, b| acc.wrapping_mul(31).wrapping_add(b as u32));
    let color = PALETTE[(hash as usize) % PALETTE.len()];
    painter.rect_filled(rect, Rounding::same(4.0), alpha(color, 46));
    let glyph = name.chars().next().unwrap_or('?').to_uppercase().to_string();
    painter.text(
        rect.center(),
        Align2::CENTER_CENTER,
        glyph,
        FontId::proportional(rect.height() * 0.62),
        color,
    );
}

/// 灰底小徽章（“运行中”“15”等）。
pub fn small_badge(ui: &mut Ui, theme: &Theme, text: &str) -> Response {
    let galley = ui
        .painter()
        .layout_no_wrap(text.to_owned(), FontId::proportional(9.5), theme.secondary);
    let pad = vec2(6.0, 2.0);
    let (rect, resp) = ui.allocate_exact_size(galley.size() + pad * 2.0, Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(rect, Rounding::same(4.0), theme.active_bg);
    painter.galley(rect.min + pad, galley, theme.secondary);
    resp
}
