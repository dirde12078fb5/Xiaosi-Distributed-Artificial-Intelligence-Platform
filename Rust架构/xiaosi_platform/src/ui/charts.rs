// SPDX-License-Identifier: MIT
// Copyright (c) 2026 小思分布式人工智能平台
use crate::theme::Theme;
use crate::ui::widgets::alpha;
use egui::{
    epaint::{Vertex, WHITE_UV},
    pos2, vec2, Align2, Color32, FontId, Mesh, Response, Rounding, Sense, Shape, Stroke, Ui,
};
use std::collections::VecDeque;

/// 30fps 连续滚动波形：柔和同色渐变填充 + 折线，量程自动按 max 归一。
pub fn waveform(
    ui: &mut Ui,
    theme: &Theme,
    data: &VecDeque<f32>,
    max: f32,
    color: Color32,
    height: f32,
) -> Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(rect, Rounding::same(10.0), theme.chart_bg);

    let inner = rect.shrink2(vec2(10.0, 8.0));
    // 网格线
    for i in 0..3 {
        let y = inner.top() + inner.height() * i as f32 / 2.0;
        painter.line_segment(
            [pos2(inner.left(), y), pos2(inner.right(), y)],
            Stroke::new(1.0, alpha(theme.border, 90)),
        );
    }
    if data.len() < 2 {
        return resp;
    }

    let max = max.max(0.001);
    let n = data.len().max(2);
    let step = inner.width() / (n - 1) as f32;
    let points: Vec<egui::Pos2> = data
        .iter()
        .enumerate()
        .map(|(i, value)| {
            let v = (value / max).clamp(0.0, 1.0);
            pos2(
                inner.left() + step * i as f32,
                inner.bottom() - inner.height() * v,
            )
        })
        .collect();

    // 渐变填充：顶部 18% 不透明度，底部完全透明
    let mut mesh = Mesh::default();
    for i in 0..points.len() - 1 {
        let (p0, p1) = (points[i], points[i + 1]);
        let base = mesh.vertices.len() as u32;
        mesh.vertices.push(Vertex {
            pos: pos2(p0.x, inner.bottom()),
            uv: WHITE_UV,
            color: alpha(color, 0),
        });
        mesh.vertices.push(Vertex {
            pos: p0,
            uv: WHITE_UV,
            color: alpha(color, 46),
        });
        mesh.vertices.push(Vertex {
            pos: p1,
            uv: WHITE_UV,
            color: alpha(color, 46),
        });
        mesh.vertices.push(Vertex {
            pos: pos2(p1.x, inner.bottom()),
            uv: WHITE_UV,
            color: alpha(color, 0),
        });
        mesh.indices
            .extend([base, base + 1, base + 2, base, base + 2, base + 3]);
    }
    painter.add(Shape::mesh(mesh));
    painter.add(Shape::line(points, Stroke::new(1.6, color)));
    resp
}

/// 汽车中控风格圆环仪表：270° 弧段，65% 变黄、85% 变红。
pub fn ring(
    ui: &mut Ui,
    theme: &Theme,
    value: f32,
    label: &str,
    color: Color32,
    diameter: f32,
) {
    let (rect, _) = ui.allocate_exact_size(vec2(diameter, diameter), Sense::hover());
    let center = rect.center();
    let radius = diameter / 2.0 - 9.0;
    let painter = ui.painter();
    painter.circle_stroke(
        center,
        radius,
        Stroke::new(8.0, alpha(theme.border, 110)),
    );

    let v = (value / 100.0).clamp(0.0, 1.0);
    let color = if value >= 85.0 {
        theme.error
    } else if value >= 65.0 {
        theme.warning
    } else {
        color
    };
    let start = 0.75 * std::f32::consts::PI;
    let sweep = 1.5 * std::f32::consts::PI * v;
    let segments = 64.max((v * 64.0) as usize);
    let mut prev = pos2(
        center.x + start.cos() * radius,
        center.y + start.sin() * radius,
    );
    for i in 1..=segments {
        let angle = start + sweep * i as f32 / segments as f32;
        let point = pos2(
            center.x + angle.cos() * radius,
            center.y + angle.sin() * radius,
        );
        painter.line_segment([prev, point], Stroke::new(8.0, color));
        prev = point;
    }
    painter.circle_filled(prev, 4.0, color);

    painter.text(
        center - vec2(0.0, 6.0),
        Align2::CENTER_CENTER,
        format!("{:.0}%", value),
        FontId::proportional(22.0),
        theme.text,
    );
    painter.text(
        center + vec2(0.0, 16.0),
        Align2::CENTER_CENTER,
        label,
        FontId::proportional(10.5),
        theme.secondary,
    );
}
