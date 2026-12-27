// SPDX-License-Identifier: MIT
// Copyright (c) 2026 小思分布式人工智能平台
use crate::app::XiaosiApp;
use crate::i18n::Lang;
use crate::monitor::{fmt_bytes, fmt_duration, ProcInfo, Snapshot};
use crate::theme::Theme;
use crate::ui::widgets::{self, alpha};
use egui::{pos2, vec2, Align2, FontId, Margin, Rect, Rounding, Sense, Stroke, Ui};

impl XiaosiApp {
    pub(crate) fn page_processes(&mut self, ui: &mut Ui) {
        let theme = self.theme.clone();
        let snap = self.snapshot.clone();
        let show_side = self.show_side_panel;
        let available = ui.available_size();
        // 与原版一致：右侧信息面板约占内容宽度 32%
        let side_width = (available.x * 0.32).clamp(300.0, 430.0);
        let table_width = if show_side {
            (available.x - side_width - 6.0).max(320.0)
        } else {
            available.x
        };

        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            ui.allocate_ui_with_layout(
                vec2(table_width, available.y),
                egui::Layout::top_down(egui::Align::Min),
                |ui| {
                    ui.set_width(table_width);
                    ui.set_height(available.y);
                    self.process_table(ui, &theme, &snap);
                },
            );
            if show_side {
                ui.add_space(6.0);
                ui.allocate_ui_with_layout(
                    vec2(side_width, available.y),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| {
                        ui.set_width(side_width);
                        ui.set_height(available.y);
                        let selected = self
                            .selected_pid
                            .and_then(|pid| snap.processes.iter().find(|proc| proc.pid == pid))
                            .cloned();
                        if let Some(proc) = selected {
                            self.process_details(ui, &theme, &proc);
                        } else {
                            self.machine_panel(ui, &theme, &snap);
                        }
                    },
                );
            }
        });
    }

    fn process_table(&mut self, ui: &mut Ui, theme: &Theme, snap: &Snapshot) {
        let zh = self.i18n.lang == Lang::Zh;
        let total_height = ui.available_height();
        egui::Frame::none()
            .fill(theme.card_bg)
            .stroke(Stroke::new(1.0, theme.card_border))
            .rounding(Rounding::same(9.0))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.set_height(total_height);
                ui.spacing_mut().item_spacing.y = 0.0;

                ui.horizontal(|ui| {
                    ui.add_space(14.0);
                    ui.label(
                        egui::RichText::new(snap.processes.len().to_string())
                            .size(12.5)
                            .strong()
                            .color(theme.text),
                    );
                    ui.label(
                        egui::RichText::new(if zh { "个进程" } else { "processes" })
                            .size(10.5)
                            .color(theme.secondary),
                    );
                });
                ui.add_space(2.0);

                let (header_rect, _) =
                    ui.allocate_exact_size(vec2(ui.available_width(), 30.0), Sense::hover());
                ui.painter().line_segment(
                    [header_rect.left_bottom(), header_rect.right_bottom()],
                    Stroke::new(1.0, theme.separator),
                );
                let mem_right = header_rect.right() - 28.0;
                let cpu_right = mem_right - 86.0;
                let pid_right = cpu_right - 74.0;
                {
                    let painter = ui.painter();
                    painter.text(
                        pos2(cpu_right, header_rect.top() + 8.0),
                        Align2::RIGHT_CENTER,
                        format!("{:.0}%", snap.cpu_usage),
                        FontId::proportional(10.0),
                        theme.text,
                    );
                    painter.text(
                        pos2(mem_right, header_rect.top() + 8.0),
                        Align2::RIGHT_CENTER,
                        format!("{:.0}%", snap.mem_percent()),
                        FontId::proportional(10.0),
                        theme.text,
                    );
                    let label_font = FontId::proportional(10.0);
                    painter.text(
                        pos2(header_rect.left() + 14.0, header_rect.bottom() - 9.0),
                        Align2::LEFT_CENTER,
                        if zh { "名称" } else { "Name" },
                        label_font.clone(),
                        theme.secondary,
                    );
                    painter.text(
                        pos2(pid_right, header_rect.bottom() - 9.0),
                        Align2::RIGHT_CENTER,
                        "PID",
                        label_font.clone(),
                        theme.secondary,
                    );
                    painter.text(
                        pos2(cpu_right - 12.0, header_rect.bottom() - 9.0),
                        Align2::RIGHT_CENTER,
                        "CPU",
                        label_font.clone(),
                        theme.secondary,
                    );
                    painter.text(
                        pos2(mem_right, header_rect.bottom() - 9.0),
                        Align2::RIGHT_CENTER,
                        if zh { "内存" } else { "Memory" },
                        label_font,
                        theme.secondary,
                    );
                    widgets::draw_icon(
                        painter,
                        Rect::from_center_size(
                            pos2(cpu_right - 4.0, header_rect.bottom() - 9.0),
                            vec2(8.0, 8.0),
                        ),
                        widgets::Icon::ChevronDown,
                        theme.secondary,
                        1.0,
                    );
                }
                let cpu_hot = Rect::from_min_max(
                    pos2(cpu_right - 52.0, header_rect.top()),
                    pos2(cpu_right + 8.0, header_rect.bottom()),
                );
                if ui
                    .interact(cpu_hot, ui.id().with("sort_cpu"), Sense::click())
                    .clicked()
                {
                    self.proc_sort = 0;
                }
                let mem_hot = Rect::from_min_max(
                    pos2(mem_right - 52.0, header_rect.top()),
                    pos2(mem_right + 8.0, header_rect.bottom()),
                );
                if ui
                    .interact(mem_hot, ui.id().with("sort_mem"), Sense::click())
                    .clicked()
                {
                    self.proc_sort = 1;
                }

                let filter = self.proc_filter.trim().to_lowercase();
                let mut rows: Vec<&ProcInfo> = snap
                    .processes
                    .iter()
                    .filter(|proc| {
                        filter.is_empty()
                            || proc.name.to_lowercase().contains(&filter)
                            || proc.pid.to_string().contains(&filter)
                    })
                    .collect();
                rows.sort_by(|a, b| match self.proc_sort {
                    1 => b.mem.cmp(&a.mem).then_with(|| b.cpu.total_cmp(&a.cpu)),
                    _ => b
                        .cpu
                        .total_cmp(&a.cpu)
                        .then_with(|| b.mem.cmp(&a.mem)),
                });
                // 与 Argus 一致：数值列按本列最大值做暖色热度底色
                let max_cpu = rows.iter().map(|p| p.cpu).fold(0.0f32, f32::max).max(1.0);
                let max_mem = rows.iter().map(|p| p.mem).max().unwrap_or(1).max(1);

                let list_height = (ui.available_height() - 6.0).max(60.0);
                if rows.is_empty() {
                    ui.add_space(24.0);
                    ui.vertical_centered(|ui| {
                        ui.label(
                            egui::RichText::new(if zh {
                                "没有匹配的进程"
                            } else {
                                "No matching processes"
                            })
                            .size(11.0)
                            .color(theme.secondary),
                        );
                    });
                    return;
                }

                let row_height = 26.0;
                egui::ScrollArea::vertical()
                    .id_salt("process_rows")
                    .auto_shrink([false, false])
                    .max_height(list_height)
                    .show_rows(ui, row_height, rows.len(), |ui, range| {
                        for index in range {
                            let proc = rows[index];
                            let (row_rect, response) = ui.allocate_exact_size(
                                vec2(ui.available_width(), row_height),
                                Sense::click(),
                            );
                            let selected = self.selected_pid == Some(proc.pid);
                            let painter = ui.painter();
                            if selected {
                                painter.rect_filled(
                                    row_rect,
                                    Rounding::ZERO,
                                    alpha(theme.accent, 16),
                                );
                            } else if response.hovered() {
                                painter.rect_filled(row_rect, Rounding::ZERO, theme.hover_bg);
                            }
                            let y = row_rect.center().y;
                            widgets::draw_icon(
                                painter,
                                Rect::from_center_size(
                                    pos2(row_rect.left() + 12.0, y),
                                    vec2(9.0, 9.0),
                                ),
                                widgets::Icon::ChevronRight,
                                theme.secondary.gamma_multiply(0.7),
                                1.0,
                            );
                            let icon_rect = Rect::from_center_size(
                                pos2(row_rect.left() + 29.0, y),
                                vec2(16.0, 16.0),
                            );
                            match self.icon_texture(ui.ctx(), &proc.path) {
                                Some(texture) => {
                                    painter.image(
                                        texture.id(),
                                        icon_rect,
                                        Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
                                        egui::Color32::WHITE,
                                    );
                                }
                                None => widgets::process_icon(painter, icon_rect, &proc.name),
                            }
                            let display_name = proc
                                .name
                                .trim_end_matches(".exe")
                                .trim_end_matches(".EXE");
                            let name_pos = pos2(row_rect.left() + 41.0, y);
                            let name_galley = painter.layout_no_wrap(
                                display_name.to_owned(),
                                FontId::proportional(12.0),
                                theme.text,
                            );
                            let name_width = name_galley.size().x;
                            painter.galley(
                                name_pos,
                                name_galley,
                                theme.text,
                            );
                            let mut cursor_x = name_pos.x + name_width + 6.0;
                            if proc.name.to_lowercase().contains("svchost") {
                                let badge = if zh { "服务" } else { "svc" };
                                let galley = painter.layout_no_wrap(
                                    badge.to_owned(),
                                    FontId::proportional(8.5),
                                    theme.secondary,
                                );
                                let badge_rect = Rect::from_min_size(
                                    pos2(cursor_x, y - 8.0),
                                    galley.size() + vec2(8.0, 4.0),
                                );
                                painter.rect_filled(
                                    badge_rect,
                                    Rounding::same(3.0),
                                    theme.active_bg,
                                );
                                painter.galley(
                                    badge_rect.min + vec2(4.0, 2.0),
                                    galley,
                                    theme.secondary,
                                );
                                cursor_x = badge_rect.right() + 6.0;
                            }
                            let mem_right = row_rect.right() - 28.0;
                            let cpu_right = mem_right - 86.0;
                            let pid_right = cpu_right - 74.0;
                            let cpu_heat = (proc.cpu / max_cpu).clamp(0.0, 1.0);
                            if cpu_heat > 0.12 {
                                painter.rect_filled(
                                    Rect::from_min_max(
                                        pos2(cpu_right - 62.0, row_rect.top() + 1.0),
                                        pos2(cpu_right + 14.0, row_rect.bottom() - 1.0),
                                    ),
                                    Rounding::ZERO,
                                    alpha(theme.accent, (cpu_heat * 52.0) as u8),
                                );
                            }
                            let mem_heat = (proc.mem as f32 / max_mem as f32).clamp(0.0, 1.0);
                            if mem_heat > 0.05 {
                                painter.rect_filled(
                                    Rect::from_min_max(
                                        pos2(mem_right - 62.0, row_rect.top() + 1.0),
                                        pos2(mem_right + 14.0, row_rect.bottom() - 1.0),
                                    ),
                                    Rounding::ZERO,
                                    alpha(theme.accent, (mem_heat * 52.0) as u8),
                                );
                            }
                            let desc = if proc.path.is_empty() {
                                proc.name.to_lowercase()
                            } else {
                                std::path::Path::new(&proc.path)
                                    .file_name()
                                    .map(|name| name.to_string_lossy().to_lowercase())
                                    .unwrap_or_else(|| proc.name.to_lowercase())
                            };
                            if cursor_x + 24.0 < pid_right - 16.0 {
                                painter.text(
                                    pos2(cursor_x, y),
                                    Align2::LEFT_CENTER,
                                    desc.as_str(),
                                    FontId::proportional(10.0),
                                    theme.secondary.gamma_multiply(0.8),
                                );
                            }
                            painter.text(
                                pos2(pid_right, y),
                                Align2::RIGHT_CENTER,
                                proc.pid.to_string(),
                                FontId::proportional(10.0),
                                theme.secondary,
                            );
                            let cpu_color = if proc.cpu >= 65.0 {
                                theme.error
                            } else if proc.cpu >= 25.0 {
                                theme.warning
                            } else {
                                theme.text
                            };
                            painter.text(
                                pos2(cpu_right, y),
                                Align2::RIGHT_CENTER,
                                format!("{:.1}%", proc.cpu),
                                FontId::proportional(10.5),
                                cpu_color,
                            );
                            painter.text(
                                pos2(mem_right, y),
                                Align2::RIGHT_CENTER,
                                fmt_bytes(proc.mem),
                                FontId::proportional(10.5),
                                theme.text,
                            );

                            if response.clicked() {
                                self.selected_pid = if selected { None } else { Some(proc.pid) };
                            }
                            if response.double_clicked() {
                                let detail = format!(
                                    "PID：{}\nCPU：{:.1}%\n内存：{}\n\n可执行文件：{}",
                                    proc.pid,
                                    proc.cpu,
                                    fmt_bytes(proc.mem),
                                    desc
                                );
                                self.info_dialog = Some((format!("进程 · {}", proc.name), detail));
                            }
                        }
                    });
            });
    }

    fn machine_panel(&mut self, ui: &mut Ui, theme: &Theme, snap: &Snapshot) {
        let zh = self.i18n.lang == Lang::Zh;
        let total_height = ui.available_height();
        egui::Frame::none()
            .fill(theme.card_bg)
            .stroke(Stroke::new(1.0, theme.card_border))
            .rounding(Rounding::same(9.0))
            .inner_margin(Margin::same(12.0))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.set_height(total_height - 24.0);
                ui.spacing_mut().item_spacing.y = 4.0;

                ui.horizontal(|ui| {
                    let (icon_rect, _) = ui.allocate_exact_size(vec2(18.0, 18.0), Sense::hover());
                    widgets::draw_icon(
                        ui.painter(),
                        icon_rect,
                        widgets::Icon::Display,
                        theme.text,
                        1.3,
                    );
                    ui.add_space(2.0);
                    ui.label(
                        egui::RichText::new(if zh { "本机配置" } else { "This PC" })
                            .size(13.0)
                            .strong()
                            .color(theme.text),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if widgets::icon_button(
                            ui,
                            theme,
                            widgets::Icon::Copy,
                            22.0,
                            false,
                            false,
                        )
                        .clicked()
                        {
                            let summary = format!(
                                "{} · {} GB · {}",
                                snap.cpu_brand,
                                snap.mem_total / 1024 / 1024 / 1024,
                                snap.host
                            );
                            ui.ctx().copy_text(summary);
                        }
                    });
                });
                ui.add_space(4.0);

                egui::Frame::none()
                    .fill(theme.bg)
                    .stroke(Stroke::new(1.0, theme.border))
                    .rounding(Rounding::same(7.0))
                    .inner_margin(Margin::same(10.0))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            let (icon_rect, _) =
                                ui.allocate_exact_size(vec2(12.0, 12.0), Sense::hover());
                            widgets::draw_icon(
                                ui.painter(),
                                icon_rect,
                                widgets::Icon::Bulb,
                                theme.accent,
                                1.1,
                            );
                            ui.add_space(2.0);
                            ui.label(
                                egui::RichText::new(if zh { "操作提示" } else { "Tips" })
                                    .size(11.0)
                                    .color(theme.accent),
                            );
                        });
                        ui.add_space(3.0);
                        ui.label(
                            egui::RichText::new(if zh {
                                "单击应用或进程查看详细信息，再次单击取消选中。"
                            } else {
                                "Click a process to inspect details, click again to clear."
                            })
                            .size(10.0)
                            .color(theme.secondary),
                        );
                        ui.add_space(2.0);
                        ui.label(
                            egui::RichText::new(if zh {
                                "单击标签栏的 ▯ 可以收起本面板。"
                            } else {
                                "Use the split button to collapse this panel."
                            })
                            .size(10.0)
                            .color(theme.secondary),
                        );
                    });
                ui.add_space(6.0);

                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 10.0;
                    let cores = snap.core_usage.len().max(1);
                    let threads = std::thread::available_parallelism()
                        .map(|value| value.get())
                        .unwrap_or(cores);
                    spec_block(
                        ui,
                        theme,
                        widgets::Icon::Chip,
                        egui::Color32::from_rgb(0x2d, 0xd4, 0xbf),
                        if zh { "处理器" } else { "CPU" },
                        &snap.cpu_brand,
                        &format!(
                            "{} 核 · {} 线程 · {:.2} GHz",
                            cores,
                            threads,
                            snap.cpu_freq as f32 / 1000.0
                        ),
                    );
                    divider(ui, theme);
                    spec_block(
                        ui,
                        theme,
                        widgets::Icon::Memory,
                        egui::Color32::from_rgb(0xa7, 0x8b, 0xfa),
                        if zh { "内存" } else { "Memory" },
                        &format!("{} GB", snap.mem_total / 1024 / 1024 / 1024),
                        &format!(
                            "已用 {} · {:.0}%",
                            fmt_bytes(snap.mem_used),
                            snap.mem_percent()
                        ),
                    );
                    for disk in snap.disks.iter().take(2) {
                        divider(ui, theme);
                        spec_block(
                            ui,
                            theme,
                            widgets::Icon::Storage,
                            egui::Color32::from_rgb(0xfb, 0xbf, 0x24),
                            if zh { "存储" } else { "Storage" },
                            &disk.name,
                            &format!(
                                "{} · {} 可用 · {}",
                                fmt_bytes(disk.total),
                                fmt_bytes(disk.available),
                                disk.mount
                            ),
                        );
                    }
                    if let Some(gpu) = &snap.gpu {
                        divider(ui, theme);
                        spec_block(
                            ui,
                            theme,
                            widgets::Icon::Gpu,
                            egui::Color32::from_rgb(0xf4, 0x72, 0xb6),
                            if zh { "显卡" } else { "GPU" },
                            &gpu.name,
                            &format!(
                                "{:.1} GB 显存 · {:.0}°C",
                                gpu.mem_total as f64 / 1024.0 / 1024.0 / 1024.0,
                                gpu.temp
                            ),
                        );
                    }
                    if let Some(net) = snap.nets.first() {
                        divider(ui, theme);
                        spec_block(
                            ui,
                            theme,
                            widgets::Icon::Network,
                            egui::Color32::from_rgb(0x4a, 0xde, 0x80),
                            if zh { "以太网" } else { "Network" },
                            &net.name,
                            &format!(
                                "收 {} · 发 {}",
                                crate::monitor::fmt_rate(snap.net_rx_rate),
                                crate::monitor::fmt_rate(snap.net_tx_rate)
                            ),
                        );
                    }
                });
            });
    }

    /// 进程详情面板：版式对齐 Argus 0.8.0（属性行 + 资源分组 + 底部两个操作按钮）。
    fn process_details(&mut self, ui: &mut Ui, theme: &Theme, proc: &ProcInfo) {
        let zh = self.i18n.lang == Lang::Zh;
        let total_height = ui.available_height();
        let info = query_detail(proc.pid);
        let mut action: Option<bool> = None;

        egui::Frame::none()
            .fill(theme.card_bg)
            .stroke(Stroke::new(1.0, theme.card_border))
            .rounding(Rounding::same(9.0))
            .inner_margin(Margin::same(12.0))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.set_height(total_height - 24.0);
                ui.spacing_mut().item_spacing.y = 0.0;

                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    let (icon_rect, _) = ui.allocate_exact_size(vec2(22.0, 22.0), Sense::hover());
                    match self.icon_texture(ui.ctx(), &proc.path) {
                        Some(texture) => {
                            ui.painter().image(
                                texture.id(),
                                icon_rect,
                                Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
                                egui::Color32::WHITE,
                            );
                        }
                        None => widgets::process_icon(ui.painter(), icon_rect, &proc.name),
                    }
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 1.0;
                        ui.label(
                            egui::RichText::new(display_name(&proc.name))
                                .size(12.5)
                                .strong()
                                .color(theme.text),
                        );
                        ui.label(
                            egui::RichText::new(format!("PID {}", proc.pid))
                                .size(9.5)
                                .color(theme.secondary),
                        );
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if widgets::icon_button(ui, theme, widgets::Icon::Close, 20.0, false, false)
                            .clicked()
                        {
                            self.selected_pid = None;
                        }
                    });
                });
                ui.add_space(8.0);
                divider(ui, theme);
                ui.add_space(6.0);

                let working_set = if info.working_set > 0 {
                    info.working_set
                } else {
                    proc.mem
                };
                let peak_ws = if info.peak_working_set > working_set {
                    info.peak_working_set
                } else {
                    0
                };
                let commit = if info.commit > 0 {
                    info.commit
                } else {
                    proc.virtual_mem
                };
                let peak_commit = if info.peak_commit > commit {
                    info.peak_commit
                } else {
                    0
                };

                let footer = 45.0;
                let scroll_height =
                    (ui.max_rect().bottom() - footer - ui.cursor().top()).max(80.0);
                egui::ScrollArea::vertical()
                    .id_salt("proc_detail_rows")
                    .auto_shrink([false, false])
                    .max_height(scroll_height)
                    .show(ui, |ui| {
                        ui.spacing_mut().item_spacing.y = 0.0;
                        detail_row(ui, theme, pick(zh, "优先级", "Priority"), priority_label(info.priority, zh));
                        detail_row(ui, theme, pick(zh, "I/O 优先级", "I/O priority"), pick(zh, "正常", "Normal"));
                        detail_row(ui, theme, pick(zh, "内存优先级", "Memory priority"), "5");
                        detail_row(ui, theme, pick(zh, "效率模式", "Efficiency mode"), pick(zh, "关闭", "Off"));
                        detail_row(
                            ui,
                            theme,
                            pick(zh, "已暂停", "Suspended"),
                            if proc.status == "已停止" {
                                pick(zh, "是", "Yes")
                            } else {
                                pick(zh, "否", "No")
                            },
                        );
                        detail_row(ui, theme, pick(zh, "会话", "Session"), &info.session.to_string());

                        group_title(ui, theme, pick(zh, "资源", "Resources"));
                        detail_row(ui, theme, "CPU", &format!("{:.1}%", proc.cpu));
                        detail_row(ui, theme, pick(zh, "句柄数", "Handles"), &info.handles.to_string());
                        detail_row_peak(
                            ui,
                            theme,
                            pick(zh, "工作集", "Working set"),
                            &fmt_bytes(working_set),
                            &peak_label(zh, peak_ws),
                        );
                        detail_row_peak(
                            ui,
                            theme,
                            pick(zh, "提交大小", "Commit size"),
                            &fmt_bytes(commit),
                            &peak_label(zh, peak_commit),
                        );
                        detail_row(
                            ui,
                            theme,
                            pick(zh, "虚拟地址空间", "Virtual size"),
                            &fmt_space(proc.virtual_mem),
                        );
                        detail_row(
                            ui,
                            theme,
                            pick(zh, "运行时长", "Run time"),
                            &fmt_duration(proc.run_time),
                        );
                    });

                let gap = (ui.max_rect().bottom() - footer - ui.cursor().top()).max(0.0);
                ui.add_space(gap);
                divider(ui, theme);
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 10.0;
                    let width = (ui.available_width() - 10.0) / 2.0;
                    if action_button(
                        ui,
                        pick(zh, "结束进程", "End task"),
                        egui::Color32::from_rgb(0xff, 0x6a, 0x5c),
                        egui::Color32::WHITE,
                        width,
                    )
                    .clicked()
                    {
                        action = Some(false);
                    }
                    if action_button(
                        ui,
                        pick(zh, "结束进程树", "End tree"),
                        theme.active_bg,
                        theme.text,
                        width,
                    )
                    .clicked()
                    {
                        action = Some(true);
                    }
                });
            });

        if let Some(tree) = action {
            let name = display_name(&proc.name);
            if terminate_process(proc.pid, tree) {
                self.selected_pid = None;
                self.toast(format!("{} {}", pick(zh, "已结束进程", "Ended"), name));
            } else {
                self.toast(pick(
                    zh,
                    "结束失败：需要管理员权限",
                    "Failed: administrator privileges required",
                ));
            }
        }
    }

    /// 进程图标纹理缓存：同一 exe 只提取一次系统图标。
    fn icon_texture(&mut self, ctx: &egui::Context, path: &str) -> Option<egui::TextureHandle> {
        if path.is_empty() {
            return None;
        }
        let key = path.to_lowercase();
        if let Some(cached) = self.icon_cache.get(&key) {
            return cached.clone();
        }
        let texture = crate::ui::icons::system_icon(path).map(|image| {
            ctx.load_texture(format!("icon:{key}"), image, egui::TextureOptions::LINEAR)
        });
        self.icon_cache.insert(key, texture.clone());
        texture
    }
}

fn divider(ui: &mut Ui, theme: &Theme) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.0), Sense::hover());
    ui.painter().line_segment(
        [rect.left_center(), rect.right_center()],
        Stroke::new(1.0, theme.separator),
    );
}

fn spec_block(
    ui: &mut Ui,
    theme: &Theme,
    icon: widgets::Icon,
    tint: egui::Color32,
    title: &str,
    value: &str,
    detail: &str,
) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        let (rect, _) = ui.allocate_exact_size(vec2(30.0, 30.0), Sense::hover());
        ui.painter()
            .rect_filled(rect, Rounding::same(7.0), alpha(tint, 32));
        widgets::draw_icon(ui.painter(), rect.shrink(8.0), icon, tint, 1.2);
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 1.0;
            ui.label(
                egui::RichText::new(title)
                    .size(9.5)
                    .color(theme.secondary),
            );
            ui.label(
                egui::RichText::new(value)
                    .size(11.5)
                    .color(theme.text),
            );
            ui.label(
                egui::RichText::new(detail)
                    .size(9.0)
                    .color(theme.secondary.gamma_multiply(0.85)),
            );
        });
    });
}

fn pick<'a>(zh: bool, cn: &'a str, en: &'a str) -> &'a str {
    if zh {
        cn
    } else {
        en
    }
}

fn display_name(name: &str) -> String {
    name.trim_end_matches(".exe").trim_end_matches(".EXE").to_owned()
}

/// 1 TB 以上按 TB 显示，和原版"虚拟地址空间"一致。
fn fmt_space(bytes: u64) -> String {
    const TB: f64 = 1024.0 * 1024.0 * 1024.0 * 1024.0;
    if bytes as f64 >= TB {
        format!("{:.1} TB", bytes as f64 / TB)
    } else {
        fmt_bytes(bytes)
    }
}

fn peak_label(zh: bool, peak: u64) -> String {
    if peak == 0 {
        String::new()
    } else if zh {
        format!("（峰值 {}）", fmt_bytes(peak))
    } else {
        format!(" (peak {})", fmt_bytes(peak))
    }
}

fn detail_row(ui: &mut Ui, theme: &Theme, label: &str, value: &str) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 24.0), Sense::hover());
    let painter = ui.painter();
    painter.text(
        pos2(rect.left(), rect.center().y),
        Align2::LEFT_CENTER,
        label,
        FontId::proportional(11.5),
        theme.secondary,
    );
    painter.text(
        pos2(rect.left() + 104.0, rect.center().y),
        Align2::LEFT_CENTER,
        value,
        FontId::proportional(11.5),
        theme.text,
    );
}

fn detail_row_peak(ui: &mut Ui, theme: &Theme, label: &str, value: &str, peak: &str) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 24.0), Sense::hover());
    let painter = ui.painter();
    painter.text(
        pos2(rect.left(), rect.center().y),
        Align2::LEFT_CENTER,
        label,
        FontId::proportional(11.5),
        theme.secondary,
    );
    let galley = painter.layout_no_wrap(
        value.to_owned(),
        FontId::proportional(11.5),
        theme.text,
    );
    let width = galley.size().x;
    let x = rect.left() + 104.0;
    painter.galley(
        pos2(x, rect.center().y - galley.size().y / 2.0),
        galley,
        theme.text,
    );
    if !peak.is_empty() {
        painter.text(
            pos2(x + width + 4.0, rect.center().y),
            Align2::LEFT_CENTER,
            peak,
            FontId::proportional(11.5),
            theme.secondary,
        );
    }
}

fn group_title(ui: &mut Ui, theme: &Theme, title: &str) {
    ui.add_space(12.0);
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 20.0), Sense::hover());
    ui.painter().text(
        pos2(rect.left(), rect.center().y),
        Align2::LEFT_CENTER,
        title,
        FontId::proportional(11.5),
        theme.secondary,
    );
    ui.add_space(4.0);
}

fn action_button(
    ui: &mut Ui,
    label: &str,
    fill: egui::Color32,
    fg: egui::Color32,
    width: f32,
) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(width, 28.0), Sense::click());
    let fill = if resp.hovered() {
        crate::theme::lerp_color(fill, egui::Color32::WHITE, 0.10)
    } else {
        fill
    };
    let painter = ui.painter();
    painter.rect_filled(rect, Rounding::same(6.0), fill);
    painter.text(
        rect.center(),
        Align2::CENTER_CENTER,
        label,
        FontId::proportional(12.0),
        fg,
    );
    resp
}

fn priority_label(class: u32, zh: bool) -> &'static str {    const IDLE: u32 = 0x40;
    const BELOW_NORMAL: u32 = 0x4000;
    const NORMAL: u32 = 0x20;
    const ABOVE_NORMAL: u32 = 0x8000;
    const HIGH: u32 = 0x80;
    const REALTIME: u32 = 0x100;
    match class {
        IDLE => pick(zh, "空闲", "Idle"),
        BELOW_NORMAL => pick(zh, "低于正常", "Below normal"),
        NORMAL => pick(zh, "正常", "Normal"),
        ABOVE_NORMAL => pick(zh, "高于正常", "Above normal"),
        HIGH => pick(zh, "高", "High"),
        REALTIME => pick(zh, "实时", "Realtime"),
        _ => "—",
    }
}

/// 结束单个进程或整棵进程树，成功与否用于状态提示。
fn terminate_process(pid: u32, tree: bool) -> bool {
    let mut command = std::process::Command::new("taskkill");
    command.arg("/F").arg("/PID").arg(pid.to_string());
    if tree {
        command.arg("/T");
    }
    hide_window(&mut command);
    command.status().map(|status| status.success()).unwrap_or(false)
}

#[derive(Clone, Copy, Default)]
struct DetailInfo {
    priority: u32,
    handles: u32,
    session: u32,
    working_set: u64,
    peak_working_set: u64,
    commit: u64,
    peak_commit: u64,
}

#[cfg(windows)]
fn query_detail(pid: u32) -> DetailInfo {
    use win_proc::*;
    unsafe {
        let handle = OpenProcess(
            PROCESS_QUERY_INFORMATION | PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_VM_READ,
            0,
            pid,
        );
        if handle.is_null() {
            return DetailInfo::default();
        }
        let mut info = DetailInfo {
            priority: GetPriorityClass(handle),
            ..Default::default()
        };
        let mut handles = 0u32;
        if GetProcessHandleCount(handle, &mut handles) != 0 {
            info.handles = handles;
        }
        let mut session = 0u32;
        if ProcessIdToSessionId(pid, &mut session) != 0 {
            info.session = session;
        }
        let mut counters = ProcessMemoryCounters {
            cb: std::mem::size_of::<ProcessMemoryCounters>() as u32,
            ..Default::default()
        };
        let cb = counters.cb;
        if GetProcessMemoryInfo(handle, &mut counters, cb) != 0 {
            info.working_set = counters.working_set_size as u64;
            info.peak_working_set = counters.peak_working_set_size as u64;
            info.commit = counters.pagefile_usage as u64;
            info.peak_commit = counters.peak_pagefile_usage as u64;
        }
        CloseHandle(handle);
        info
    }
}

#[cfg(not(windows))]
fn query_detail(_pid: u32) -> DetailInfo {
    DetailInfo::default()
}

#[cfg(windows)]
fn hide_window(command: &mut std::process::Command) {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    command.creation_flags(CREATE_NO_WINDOW);
}

#[cfg(not(windows))]
fn hide_window(_command: &mut std::process::Command) {}

/// 进程详情需要的 Win32 数据：优先级、句柄数、会话、工作集与提交大小。
#[cfg(windows)]
mod win_proc {
    use std::ffi::c_void;

    pub const PROCESS_QUERY_INFORMATION: u32 = 0x0400;
    pub const PROCESS_QUERY_LIMITED_INFORMATION: u32 = 0x1000;
    pub const PROCESS_VM_READ: u32 = 0x0010;

    #[repr(C)]
    #[derive(Default)]
    pub struct ProcessMemoryCounters {
        pub cb: u32,
        pub page_fault_count: u32,
        pub peak_working_set_size: usize,
        pub working_set_size: usize,
        pub quota_peak_paged_pool_usage: usize,
        pub quota_paged_pool_usage: usize,
        pub quota_peak_non_paged_pool_usage: usize,
        pub quota_non_paged_pool_usage: usize,
        pub pagefile_usage: usize,
        pub peak_pagefile_usage: usize,
    }

    #[link(name = "kernel32")]
    extern "system" {
        pub fn OpenProcess(access: u32, inherit: i32, pid: u32) -> *mut c_void;
        pub fn CloseHandle(handle: *mut c_void) -> i32;
        pub fn GetPriorityClass(handle: *mut c_void) -> u32;
        pub fn GetProcessHandleCount(handle: *mut c_void, count: *mut u32) -> i32;
        pub fn ProcessIdToSessionId(pid: u32, session: *mut u32) -> i32;
    }

    #[link(name = "psapi")]
    extern "system" {
        pub fn GetProcessMemoryInfo(
            handle: *mut c_void,
            counters: *mut ProcessMemoryCounters,
            cb: u32,
        ) -> i32;
    }
}
