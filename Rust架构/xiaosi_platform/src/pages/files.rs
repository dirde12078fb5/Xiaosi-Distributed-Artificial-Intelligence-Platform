// SPDX-License-Identifier: MIT
// Copyright (c) 2026 小思分布式人工智能平台
use crate::app::XiaosiApp;
use crate::file_manager::{self, Clipboard, Dialog, DialogKind};
use crate::ui::widgets::{self, card};
use egui::{pos2, vec2, Align2, Color32, FontId, Margin, Rounding, Sense, Ui};
use std::path::{Path, PathBuf};

impl XiaosiApp {
    pub(crate) fn page_files(&mut self, ui: &mut Ui) {
        let theme = self.theme.clone();
        widgets::page_header(ui, &theme, "文件管理", "浏览、搜索与传输本地文件");

        // 面包屑导航
        ui.label(
            egui::RichText::new(breadcrumb(&self.files.path))
                .size(10.0)
                .color(theme.secondary),
        );
        ui.add_space(2.0);

        // 路径栏 + 搜索
        card(ui, &theme, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                let total = ui.available_width();
                let fixed = 66.0 + 86.0 + 66.0 + 130.0 + 46.0 + 8.0 * 5.0;
                let path_width = (total - fixed).max(160.0);
                let path_resp = ui.add_sized(
                    [path_width, 28.0],
                    egui::TextEdit::singleline(&mut self.files.path),
                );
                let enter =
                    path_resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                if widgets::pill_button(ui, &theme, "打开", true, Some(66.0)).clicked() || enter {
                    self.fm_open_path();
                }
                if widgets::pill_button(ui, &theme, "上级目录", false, Some(86.0)).clicked() {
                    self.files.go_up();
                }
                if widgets::pill_button(ui, &theme, "刷新", false, Some(66.0)).clicked() {
                    self.files.refresh();
                }
                ui.label(
                    egui::RichText::new("搜索")
                        .size(10.5)
                        .color(theme.secondary),
                );
                let search_resp = ui.add_sized(
                    [130.0, 28.0],
                    egui::TextEdit::singleline(&mut self.files.search)
                        .hint_text("文件名关键字"),
                );
                if search_resp.changed() {
                    self.files.refresh();
                }
            });
        });

        ui.add_space(8.0);

        // 文件列表
        let entries = self.files.entries.clone();
        let selected = self.files.selected;
        card(ui, &theme, |ui| {
            ui.set_width(ui.available_width());
            let total = ui.available_width();
            let widths = [(total - 340.0).max(220.0), 100.0, 80.0, 160.0];
            let headers = ["名称", "大小", "类型", "修改时间"];

            let (header, _) = ui.allocate_exact_size(vec2(total, 26.0), Sense::hover());
            let painter = ui.painter();
            painter.rect_filled(header, Rounding::same(6.0), theme.table_header_bg);
            let mut x = header.left() + 12.0;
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
                .id_salt("files_table")
                .max_height(520.0)
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    if entries.is_empty() {
                        ui.add_space(8.0);
                        ui.label(
                            egui::RichText::new("此目录下没有匹配的文件")
                                .size(10.5)
                                .color(theme.secondary),
                        );
                        return;
                    }
                    let name_chars = ((widths[0] - 40.0) / 11.5).max(8.0) as usize;
                    for (index, entry) in entries.iter().enumerate() {
                        let (rect, response) = ui.allocate_exact_size(
                            vec2(ui.available_width(), 26.0),
                            Sense::click(),
                        );
                        let painter = ui.painter();
                        if selected == Some(index) {
                            painter.rect_filled(rect, Rounding::ZERO, theme.accent_light);
                        } else if index % 2 == 1 {
                            painter.rect_filled(rect, Rounding::ZERO, theme.hover_bg);
                        }
                        let icon_color = Color32::from_rgb(
                            entry.color[0],
                            entry.color[1],
                            entry.color[2],
                        );
                        painter.text(
                            pos2(rect.left() + 18.0, rect.center().y),
                            Align2::CENTER_CENTER,
                            entry.icon,
                            FontId::proportional(11.0),
                            icon_color,
                        );
                        painter.text(
                            pos2(rect.left() + 34.0, rect.center().y),
                            Align2::LEFT_CENTER,
                            ellipsis(&entry.name, name_chars),
                            FontId::proportional(11.5),
                            theme.text,
                        );
                        let mut x = rect.left() + widths[0];
                        for (column, value) in
                            [&entry.size, &entry.ftype, &entry.mtime].iter().enumerate()
                        {
                            painter.text(
                                pos2(x, rect.center().y),
                                Align2::LEFT_CENTER,
                                value.as_str(),
                                FontId::proportional(10.5),
                                if column == 0 {
                                    theme.secondary
                                } else {
                                    theme.text
                                },
                            );
                            x += widths[column + 1];
                        }
                        if response.clicked() {
                            self.files.selected = Some(index);
                        }
                        if response.double_clicked() {
                            self.files.selected = Some(index);
                            self.fm_open_selected();
                        }
                        if response.secondary_clicked() {
                            self.files.selected = Some(index);
                        }
                        response.context_menu(|ui| {
                            ui.set_min_width(150.0);
                            if ui.button("打开").clicked() {
                                self.fm_open_selected();
                                ui.close_menu();
                            }
                            if ui.button("复制").clicked() {
                                self.fm_copy();
                                ui.close_menu();
                            }
                            if ui.button("剪切").clicked() {
                                self.fm_cut();
                                ui.close_menu();
                            }
                            if ui.button("粘贴").clicked() {
                                self.fm_paste();
                                ui.close_menu();
                            }
                            ui.separator();
                            if ui.button("重命名").clicked() {
                                self.fm_rename_dialog();
                                ui.close_menu();
                            }
                            if ui.button("删除").clicked() {
                                self.fm_delete();
                                ui.close_menu();
                            }
                        });
                    }
                });
        });

        ui.add_space(8.0);

        // 操作栏
        card(ui, &theme, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                if widgets::pill_button(ui, &theme, "新建文件夹", false, Some(104.0)).clicked() {
                    self.fm_new_folder_dialog();
                }
                if widgets::pill_button(ui, &theme, "删除", false, Some(76.0)).clicked() {
                    self.fm_delete();
                }
                if widgets::pill_button(ui, &theme, "复制", false, Some(76.0)).clicked() {
                    self.fm_copy();
                }
                if widgets::pill_button(ui, &theme, "剪切", false, Some(76.0)).clicked() {
                    self.fm_cut();
                }
                if widgets::pill_button(ui, &theme, "粘贴", false, Some(76.0)).clicked() {
                    self.fm_paste();
                }
                if widgets::pill_button(ui, &theme, "重命名", false, Some(86.0)).clicked() {
                    self.fm_rename_dialog();
                }
            });
        });

        ui.add_space(4.0);
        ui.label(
            egui::RichText::new(&self.files.clipboard_label)
                .size(9.5)
                .monospace()
                .color(theme.secondary),
        );

        self.files_dialog(ui.ctx());
    }

    fn fm_open_path(&mut self) {
        let target = PathBuf::from(self.files.path.trim());
        if target.is_dir() {
            self.files.navigate(target);
        } else {
            self.toast("目录不存在，请输入有效路径");
        }
    }

    fn fm_selected_path(&self) -> Option<(String, PathBuf)> {
        let index = self.files.selected?;
        let entry = self.files.entries.get(index)?;
        Some((
            entry.name.clone(),
            PathBuf::from(&self.files.path).join(&entry.name),
        ))
    }

    fn fm_open_selected(&mut self) {
        let Some((_, path)) = self.fm_selected_path() else {
            return;
        };
        if path.is_dir() {
            self.files.navigate(path);
        } else if let Err(message) = file_manager::open_path(&path) {
            self.toast(message);
        }
    }

    fn fm_copy(&mut self) {
        let Some((name, path)) = self.fm_selected_path() else {
            self.toast("请先选择一个文件");
            return;
        };
        self.files.clipboard = Some(Clipboard { cut: false, path });
        self.files.clipboard_label = format!("剪贴板: 复制 - {}", name);
        self.toast(format!("已复制：{}", name));
    }

    fn fm_cut(&mut self) {
        let Some((name, path)) = self.fm_selected_path() else {
            self.toast("请先选择一个文件");
            return;
        };
        self.files.clipboard = Some(Clipboard { cut: true, path });
        self.files.clipboard_label = format!("剪贴板: 剪切 - {}", name);
        self.toast(format!("已剪切：{}", name));
    }

    fn fm_paste(&mut self) {
        let Some(clip) = self.files.clipboard.clone() else {
            self.toast("剪贴板为空");
            return;
        };
        let name = clip
            .path
            .file_name()
            .map(|value| value.to_string_lossy().into_owned())
            .unwrap_or_default();
        if name.is_empty() {
            return;
        }
        let destination = PathBuf::from(&self.files.path).join(&name);
        if destination.exists() {
            self.files.dialog = Some(Dialog {
                kind: DialogKind::PasteOverwrite,
                input: String::new(),
                target: Some(clip.path),
                name,
                focus_pending: false,
            });
            return;
        }
        self.fm_apply_paste(clip, destination);
    }

    fn fm_apply_paste(&mut self, clip: Clipboard, destination: PathBuf) {
        let name = destination
            .file_name()
            .map(|value| value.to_string_lossy().into_owned())
            .unwrap_or_default();
        let result = if clip.cut {
            file_manager::move_path(&clip.path, &destination)
        } else {
            file_manager::copy_path(&clip.path, &destination)
        };
        match result {
            Ok(()) => {
                if clip.cut {
                    self.files.clipboard = None;
                    self.files.clipboard_label = "剪贴板: 空".to_owned();
                }
                self.files.refresh();
                self.toast(if clip.cut {
                    format!("已移动到：{}", name)
                } else {
                    format!("已复制到：{}", name)
                });
            }
            Err(message) => self.toast(message),
        }
    }

    fn fm_new_folder_dialog(&mut self) {
        self.files.dialog = Some(Dialog {
            kind: DialogKind::NewFolder,
            input: String::new(),
            target: None,
            name: String::new(),
            focus_pending: true,
        });
    }

    fn fm_rename_dialog(&mut self) {
        let Some((name, path)) = self.fm_selected_path() else {
            self.toast("请先选择一个文件");
            return;
        };
        self.files.dialog = Some(Dialog {
            kind: DialogKind::Rename,
            input: name.clone(),
            target: Some(path),
            name,
            focus_pending: true,
        });
    }

    fn fm_delete(&mut self) {
        let Some((name, path)) = self.fm_selected_path() else {
            self.toast("请先选择一个文件");
            return;
        };
        self.files.dialog = Some(Dialog {
            kind: DialogKind::Delete,
            input: String::new(),
            target: Some(path),
            name,
            focus_pending: false,
        });
    }

    fn files_dialog(&mut self, ctx: &egui::Context) {
        let Some(mut dialog) = self.files.dialog.take() else {
            return;
        };
        let theme = self.theme.clone();
        let title = match dialog.kind {
            DialogKind::NewFolder => "新建文件夹",
            DialogKind::Rename => "重命名",
            DialogKind::Delete | DialogKind::PasteOverwrite => "确认",
        };
        let mut open = true;
        let mut confirm = false;
        let mut cancel = false;
        egui::Window::new(title)
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .default_width(360.0)
            .anchor(Align2::CENTER_CENTER, vec2(0.0, 0.0))
            .frame(
                egui::Frame::window(&ctx.style())
                    .fill(theme.card_bg)
                    .rounding(Rounding::same(12.0))
                    .inner_margin(Margin::same(16.0)),
            )
            .show(ctx, |ui| {
                match dialog.kind {
                    DialogKind::NewFolder | DialogKind::Rename => {
                        let label = if dialog.kind == DialogKind::NewFolder {
                            "文件夹名称:"
                        } else {
                            "新名称:"
                        };
                        ui.label(
                            egui::RichText::new(label)
                                .size(11.5)
                                .color(theme.secondary),
                        );
                        ui.add_space(2.0);
                        let response = ui.add_sized(
                            [ui.available_width(), 28.0],
                            egui::TextEdit::singleline(&mut dialog.input),
                        );
                        if dialog.focus_pending {
                            response.request_focus();
                            dialog.focus_pending = false;
                        }
                        if response.lost_focus()
                            && ui.input(|i| i.key_pressed(egui::Key::Enter))
                        {
                            confirm = true;
                        }
                    }
                    DialogKind::Delete => {
                        ui.label(
                            egui::RichText::new(format!("确定删除 {}？", dialog.name))
                                .size(12.0)
                                .color(theme.text),
                        );
                        ui.label(
                            egui::RichText::new("文件夹会连同内部内容一起删除，此操作不可撤销。")
                                .size(10.0)
                                .color(theme.secondary),
                        );
                    }
                    DialogKind::PasteOverwrite => {
                        ui.label(
                            egui::RichText::new(format!("{} 已存在，是否覆盖？", dialog.name))
                                .size(12.0)
                                .color(theme.text),
                        );
                    }
                }
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    if widgets::pill_button(ui, &theme, "确定", true, Some(96.0)).clicked() {
                        confirm = true;
                    }
                    if widgets::pill_button(ui, &theme, "取消", false, Some(96.0)).clicked() {
                        cancel = true;
                    }
                });
            });
        if confirm {
            self.fm_confirm_dialog(dialog);
        } else if !cancel && open {
            self.files.dialog = Some(dialog);
        }
    }

    fn fm_confirm_dialog(&mut self, dialog: Dialog) {
        match dialog.kind {
            DialogKind::NewFolder => {
                let name = dialog.input.trim().to_owned();
                if name.is_empty() {
                    self.toast("文件夹名称不能为空");
                    return;
                }
                let target = PathBuf::from(&self.files.path).join(&name);
                match file_manager::create_dir(&target) {
                    Ok(()) => {
                        self.files.refresh();
                        self.toast(format!("已创建文件夹：{}", name));
                    }
                    Err(message) => self.toast(message),
                }
            }
            DialogKind::Rename => {
                let Some(from) = dialog.target else {
                    return;
                };
                let new_name = dialog.input.trim().to_owned();
                if new_name.is_empty() || new_name == dialog.name {
                    return;
                }
                let parent = from
                    .parent()
                    .map(Path::to_path_buf)
                    .unwrap_or_else(|| PathBuf::from(&self.files.path));
                match file_manager::rename_path(&from, &parent.join(&new_name)) {
                    Ok(()) => {
                        self.files.refresh();
                        self.toast(format!("已重命名为：{}", new_name));
                    }
                    Err(message) => self.toast(message),
                }
            }
            DialogKind::Delete => {
                let Some(target) = dialog.target else {
                    return;
                };
                match file_manager::delete_path(&target) {
                    Ok(()) => {
                        self.files.refresh();
                        self.toast(format!("已删除：{}", dialog.name));
                    }
                    Err(message) => self.toast(message),
                }
            }
            DialogKind::PasteOverwrite => {
                let Some(clip) = self.files.clipboard.clone() else {
                    return;
                };
                let destination = PathBuf::from(&self.files.path).join(&dialog.name);
                self.fm_apply_paste(clip, destination);
            }
        }
    }
}

fn breadcrumb(path: &str) -> String {
    path.replace('\\', "/")
        .split('/')
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join(" > ")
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
