// SPDX-License-Identifier: MIT
// Copyright (c) 2026 小思分布式人工智能平台
use crate::app::XiaosiApp;
use crate::nas;
use crate::ui::widgets::{self, card};
use egui::{pos2, vec2, Align2, FontId, Rounding, Sense, Ui};
use std::collections::HashMap;
use std::path::PathBuf;

impl XiaosiApp {
    pub(crate) fn page_nas(&mut self, ui: &mut Ui) {
        let theme = self.theme.clone();
        widgets::page_header(
            ui,
            &theme,
            "NAS服务",
            "HTTP 文件共享 · 四档权限 · 实时访问记录",
        );

        // ===== 服务设置 =====
        card(ui, &theme, |ui| {
            ui.set_width(ui.available_width());
            let running = self.nas.running.is_some();
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new("NAS 服务")
                        .size(13.0)
                        .strong()
                        .color(theme.text),
                );
                ui.label(
                    egui::RichText::new(if running { "● 运行中" } else { "● 已停止" })
                        .size(10.5)
                        .color(if running { theme.success } else { theme.secondary }),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if running {
                        if widgets::pill_button(ui, &theme, "停止服务", false, Some(96.0)).clicked()
                        {
                            self.stop_nas();
                        }
                    } else if widgets::pill_button(ui, &theme, "启动服务", true, Some(96.0)).clicked()
                    {
                        self.start_nas();
                    }
                });
            });
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new("绑定 IP")
                        .size(10.5)
                        .color(theme.secondary),
                );
                let current = self.nas.bind_ip.clone();
                egui::ComboBox::from_id_salt("nas_bind_ip")
                    .selected_text(if current.is_empty() {
                        "0.0.0.0".to_owned()
                    } else {
                        current.clone()
                    })
                    .width(140.0)
                    .show_ui(ui, |ui| {
                        if ui.selectable_label(current == "0.0.0.0", "0.0.0.0").clicked() {
                            self.nas.bind_ip = "0.0.0.0".to_owned();
                        }
                        for ip in self.netpro.local_ips.clone() {
                            if ui.selectable_label(current == ip, &ip).clicked() {
                                self.nas.bind_ip = ip.clone();
                            }
                        }
                    });
                ui.label(
                    egui::RichText::new("端口")
                        .size(10.5)
                        .color(theme.secondary),
                );
                ui.add_sized([70.0, 28.0], egui::TextEdit::singleline(&mut self.nas.port));
                ui.label(
                    egui::RichText::new("共享目录")
                        .size(10.5)
                        .color(theme.secondary),
                );
                ui.add_sized(
                    [360.0, 28.0],
                    egui::TextEdit::singleline(&mut self.nas.share_dir)
                        .hint_text("NAS 共享根目录"),
                );
            });
            if let Some(server) = &self.nas.running {
                ui.add_space(2.0);
                ui.label(
                    egui::RichText::new(format!("访问地址：{}", server.addr))
                        .size(10.5)
                        .color(theme.accent_soft),
                );
            }
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                let https_running = self.nas.https_running.is_some();
                ui.label(
                    egui::RichText::new("HTTPS 服务")
                        .size(11.0)
                        .color(theme.text),
                );
                ui.label(
                    egui::RichText::new(if https_running { "● 运行中" } else { "● 已停止" })
                        .size(10.5)
                        .color(if https_running {
                            theme.success
                        } else {
                            theme.secondary
                        }),
                );
                ui.label(
                    egui::RichText::new("端口")
                        .size(10.5)
                        .color(theme.secondary),
                );
                ui.add_sized(
                    [70.0, 28.0],
                    egui::TextEdit::singleline(&mut self.nas.https_port),
                );
                if https_running {
                    if widgets::pill_button(ui, &theme, "停止 HTTPS", false, Some(96.0)).clicked() {
                        self.stop_nas_https();
                    }
                    if let Some(server) = &self.nas.https_running {
                        ui.label(
                            egui::RichText::new(format!("地址：{}", server.addr))
                                .size(10.5)
                                .color(theme.accent_soft),
                        );
                    }
                } else if widgets::pill_button(ui, &theme, "启动 HTTPS", true, Some(96.0)).clicked() {
                    self.start_nas_https();
                }
            });
            ui.add_space(2.0);
            ui.horizontal(|ui| {
                let ftp_running = self.nas.ftp_running.is_some();
                ui.label(
                    egui::RichText::new("FTP 服务")
                        .size(11.0)
                        .color(theme.text),
                );
                ui.label(
                    egui::RichText::new(if ftp_running { "● 运行中" } else { "● 已停止" })
                        .size(10.5)
                        .color(if ftp_running {
                            theme.success
                        } else {
                            theme.secondary
                        }),
                );
                ui.label(
                    egui::RichText::new("端口")
                        .size(10.5)
                        .color(theme.secondary),
                );
                ui.add_sized(
                    [70.0, 28.0],
                    egui::TextEdit::singleline(&mut self.nas.ftp_port),
                );
                if ftp_running {
                    if widgets::pill_button(ui, &theme, "停止 FTP", false, Some(96.0)).clicked() {
                        self.stop_nas_ftp();
                    }
                    if let Some(server) = &self.nas.ftp_running {
                        ui.label(
                            egui::RichText::new(format!("地址：{}", server.addr))
                                .size(10.5)
                                .color(theme.accent_soft),
                        );
                    }
                } else if widgets::pill_button(ui, &theme, "启动 FTP", true, Some(96.0)).clicked() {
                    self.start_nas_ftp();
                }
            });
            ui.add_space(2.0);
            ui.label(
                egui::RichText::new(
                    "默认账号 admin / admin；HTTPS 首次启动自动生成 10 年自签名证书；FTP 使用被动模式，按账号权限控制读写删。",
                )
                .size(10.0)
                .color(theme.secondary),
            );
        });

        ui.add_space(8.0);

        // ===== 账号管理 =====
        let accounts = self
            .nas
            .accounts
            .lock()
            .map(|guard| guard.clone())
            .unwrap_or_default();
        let selected = self.nas.selected_account;
        card(ui, &theme, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new("账号管理")
                        .size(13.0)
                        .strong()
                        .color(theme.text),
                );
                ui.label(
                    egui::RichText::new(format!("{} 个账号", accounts.len()))
                        .size(10.5)
                        .color(theme.secondary),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(
                        egui::RichText::new("密码仅在本机配置文件中保存")
                            .size(10.0)
                            .color(theme.secondary),
                    );
                });
            });
            ui.add_space(6.0);

            let (header, _) = ui.allocate_exact_size(vec2(ui.available_width(), 26.0), Sense::hover());
            let painter = ui.painter();
            painter.rect_filled(header, Rounding::same(6.0), theme.table_header_bg);
            let widths = [180.0, 100.0, 160.0];
            let headers = ["用户名", "权限", "密码"];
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
            for (index, account) in accounts.iter().enumerate() {
                let (rect, response) =
                    ui.allocate_exact_size(vec2(ui.available_width(), 24.0), Sense::click());
                let is_selected = selected == Some(index);
                let painter = ui.painter();
                if is_selected {
                    painter.rect_filled(rect, Rounding::ZERO, theme.accent_light);
                } else if index % 2 == 1 {
                    painter.rect_filled(rect, Rounding::ZERO, theme.hover_bg);
                }
                let permission = nas::permission_label(&account.permission).to_owned();
                let password = "********".to_owned();
                let values = [&account.username, &permission, &password];
                let mut x = rect.left() + 12.0;
                for (column, value) in values.iter().enumerate() {
                    painter.text(
                        pos2(x, rect.center().y),
                        Align2::LEFT_CENTER,
                        value.as_str(),
                        FontId::proportional(11.0),
                        if column == 1 { theme.accent_soft } else { theme.text },
                    );
                    x += widths[column];
                }
                if response.clicked() {
                    self.nas.selected_account = Some(index);
                    self.nas.new_user = account.username.clone();
                    self.nas.new_password = account.password.clone();
                    self.nas.new_permission = account.permission.clone();
                }
            }

            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new("用户名")
                        .size(10.5)
                        .color(theme.secondary),
                );
                ui.add_sized(
                    [140.0, 28.0],
                    egui::TextEdit::singleline(&mut self.nas.new_user).hint_text("用户名"),
                );
                ui.label(
                    egui::RichText::new("密码")
                        .size(10.5)
                        .color(theme.secondary),
                );
                ui.add_sized(
                    [140.0, 28.0],
                    egui::TextEdit::singleline(&mut self.nas.new_password)
                        .password(true)
                        .hint_text("密码"),
                );
                ui.label(
                    egui::RichText::new("权限")
                        .size(10.5)
                        .color(theme.secondary),
                );
                let permission = self.nas.new_permission.clone();
                egui::ComboBox::from_id_salt("nas_permission")
                    .selected_text(nas::permission_label(&permission))
                    .width(110.0)
                    .show_ui(ui, |ui| {
                        for value in ["rw", "ro", "wo", "vo"] {
                            if ui
                                .selectable_label(permission == value, nas::permission_label(value))
                                .clicked()
                            {
                                self.nas.new_permission = value.to_owned();
                            }
                        }
                    });
            });
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                if widgets::pill_button(ui, &theme, "添加账号", true, Some(96.0)).clicked() {
                    self.add_nas_account();
                }
                if widgets::pill_button(ui, &theme, "更新选中", false, Some(96.0)).clicked() {
                    self.update_nas_account();
                }
                if widgets::pill_button(ui, &theme, "删除选中", false, Some(96.0)).clicked() {
                    self.delete_nas_account();
                }
                ui.label(
                    egui::RichText::new("权限说明：读写可浏览/下载/上传/删除，只读仅浏览下载，只写仅上传，只查看仅显示文件名")
                        .size(10.0)
                        .color(theme.secondary),
                );
            });
        });

        ui.add_space(8.0);

        // ===== 访问记录 =====
        let mut map: HashMap<(String, String), (u32, String, String, String)> = HashMap::new();
        for event in &self.nas.records {
            let key = (event.ip.clone(), event.user.clone());
            let entry = map.entry(key).or_insert((
                0,
                event.time.clone(),
                event.time.clone(),
                String::new(),
            ));
            entry.0 += 1;
            entry.2 = event.time.clone();
            entry.3 = format!("{} {} → {}", event.method, event.path, event.status);
        }
        let mut rows: Vec<((String, String), (u32, String, String, String))> =
            map.into_iter().collect();
        rows.sort_by(|a, b| b.1.0.cmp(&a.1.0));

        card(ui, &theme, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new("访问记录")
                        .size(13.0)
                        .strong()
                        .color(theme.text),
                );
                ui.label(
                    egui::RichText::new(format!("{} 个来源", rows.len()))
                        .size(10.5)
                        .color(theme.secondary),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if widgets::pill_button(ui, &theme, "清空记录", false, Some(90.0)).clicked() {
                        self.nas.records.clear();
                    }
                });
            });
            ui.add_space(6.0);
            let (header, _) = ui.allocate_exact_size(vec2(ui.available_width(), 26.0), Sense::hover());
            let painter = ui.painter();
            painter.rect_filled(header, Rounding::same(6.0), theme.table_header_bg);
            let widths = [150.0, 110.0, 80.0, 90.0, 90.0];
            let headers = ["IP 地址", "用户", "请求数", "首次登录", "最后活动"];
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
            egui::ScrollArea::vertical()
                .id_salt("nas_access_table")
                .max_height(240.0)
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    if rows.is_empty() {
                        ui.add_space(6.0);
                        ui.label(
                            egui::RichText::new("暂无访问记录")
                                .size(10.5)
                                .color(theme.secondary),
                        );
                        return;
                    }
                    for (index, ((ip, user), (count, first, last, action))) in
                        rows.iter().enumerate()
                    {
                        let (rect, _) = ui
                            .allocate_exact_size(vec2(ui.available_width(), 24.0), Sense::hover());
                        let painter = ui.painter();
                        if index % 2 == 1 {
                            painter.rect_filled(rect, Rounding::ZERO, theme.hover_bg);
                        }
                        let values = [
                            ip.clone(),
                            user.clone(),
                            count.to_string(),
                            first.clone(),
                            last.clone(),
                        ];
                        let mut x = rect.left() + 12.0;
                        for (column, value) in values.iter().enumerate() {
                            painter.text(
                                pos2(x, rect.center().y),
                                Align2::LEFT_CENTER,
                                value.as_str(),
                                FontId::proportional(10.5),
                                if column == 1 { theme.accent_soft } else { theme.text },
                            );
                            x += widths[column];
                        }
                        painter.text(
                            pos2(x, rect.center().y),
                            Align2::LEFT_CENTER,
                            action.as_str(),
                            FontId::proportional(10.0),
                            theme.secondary,
                        );
                    }
                });
        });
    }

    pub(crate) fn start_nas(&mut self) {
        if self.nas.running.is_some() {
            return;
        }
        let port = match self.nas.port.trim().parse::<u16>() {
            Ok(port) if port > 0 => port,
            _ => {
                self.toast("端口号无效");
                return;
            }
        };
        let ip = if self.nas.bind_ip.trim().is_empty() {
            "0.0.0.0".to_owned()
        } else {
            self.nas.bind_ip.clone()
        };
        let root = PathBuf::from(self.nas.share_dir.trim());
        if !root.is_dir() {
            let message = format!("共享目录不存在：{}", root.display());
            self.toast(message);
            return;
        }
        match nas::start_http(
            self.worker_tx.clone(),
            ip,
            port,
            root,
            self.nas.accounts.clone(),
        ) {
            Ok(server) => {
                self.toast(format!("NAS 服务已启动：{}", server.addr));
                self.nas.running = Some(server);
            }
            Err(message) => self.toast(message),
        }
    }

    pub(crate) fn stop_nas(&mut self) {
        if let Some(server) = self.nas.running.take() {
            server.stop();
            self.toast(format!("正在停止 NAS 服务：{}", server.addr));
        }
    }

    pub(crate) fn start_nas_https(&mut self) {
        if self.nas.https_running.is_some() {
            return;
        }
        let port = match self.nas.https_port.trim().parse::<u16>() {
            Ok(port) if port > 0 => port,
            _ => {
                self.toast("HTTPS 端口号无效");
                return;
            }
        };
        let ip = if self.nas.bind_ip.trim().is_empty() {
            "0.0.0.0".to_owned()
        } else {
            self.nas.bind_ip.clone()
        };
        let root = PathBuf::from(self.nas.share_dir.trim());
        if !root.is_dir() {
            self.toast(format!("共享目录不存在：{}", root.display()));
            return;
        }
        let lan_ip = if ip == "0.0.0.0" {
            self.netpro.local_ips.first().cloned().unwrap_or_default()
        } else {
            ip.clone()
        };
        match nas::start_https(
            self.worker_tx.clone(),
            ip,
            port,
            root,
            self.nas.accounts.clone(),
            lan_ip,
        ) {
            Ok(server) => {
                self.toast(format!("NAS HTTPS 服务已启动：{}", server.addr));
                self.nas.https_running = Some(server);
            }
            Err(message) => self.toast(message),
        }
    }

    pub(crate) fn stop_nas_https(&mut self) {
        if let Some(server) = self.nas.https_running.take() {
            server.stop();
            self.toast(format!("正在停止 NAS HTTPS 服务：{}", server.addr));
        }
    }

    pub(crate) fn start_nas_ftp(&mut self) {
        if self.nas.ftp_running.is_some() {
            return;
        }
        let port = match self.nas.ftp_port.trim().parse::<u16>() {
            Ok(port) if port > 0 => port,
            _ => {
                self.toast("FTP 端口号无效");
                return;
            }
        };
        let ip = if self.nas.bind_ip.trim().is_empty() {
            "0.0.0.0".to_owned()
        } else {
            self.nas.bind_ip.clone()
        };
        let root = PathBuf::from(self.nas.share_dir.trim());
        if !root.is_dir() {
            self.toast(format!("共享目录不存在：{}", root.display()));
            return;
        }
        match crate::ftp::start_ftp(
            self.worker_tx.clone(),
            ip,
            port,
            root,
            self.nas.accounts.clone(),
        ) {
            Ok(server) => {
                self.toast(format!("NAS FTP 服务已启动：{}", server.addr));
                self.nas.ftp_running = Some(server);
            }
            Err(message) => self.toast(message),
        }
    }

    pub(crate) fn stop_nas_ftp(&mut self) {
        if let Some(server) = self.nas.ftp_running.take() {
            server.stop();
            self.toast(format!("正在停止 NAS FTP 服务：{}", server.addr));
        }
    }

    fn add_nas_account(&mut self) {
        let username = self.nas.new_user.trim().to_owned();
        let password = self.nas.new_password.clone();
        if username.is_empty() || password.is_empty() {
            self.toast("用户名和密码不能为空");
            return;
        }
        let duplicate = match self.nas.accounts.lock() {
            Ok(accounts) => accounts
                .iter()
                .any(|account| account.username == username),
            Err(_) => false,
        };
        if duplicate {
            self.toast("用户名已存在");
            return;
        }
        let permission = self.nas.new_permission.clone();
        if let Ok(mut accounts) = self.nas.accounts.lock() {
            accounts.push(nas::NasAccount {
                username: username.clone(),
                password,
                permission,
            });
            nas::save_accounts(&accounts);
        }
        self.nas.new_user.clear();
        self.nas.new_password.clear();
        self.toast(format!("已添加账号：{}", username));
    }

    fn update_nas_account(&mut self) {
        let Some(index) = self.nas.selected_account else {
            self.toast("请先选择一个账号");
            return;
        };
        let password = self.nas.new_password.clone();
        let permission = self.nas.new_permission.clone();
        if password.is_empty() {
            self.toast("密码不能为空");
            return;
        }
        let mut updated = false;
        if let Ok(mut accounts) = self.nas.accounts.lock() {
            if let Some(account) = accounts.get_mut(index) {
                account.password = password;
                account.permission = permission;
                nas::save_accounts(&accounts);
                updated = true;
            }
        }
        if updated {
            self.toast("账号已更新");
        }
    }

    fn delete_nas_account(&mut self) {
        let Some(index) = self.nas.selected_account else {
            self.toast("请先选择一个账号");
            return;
        };
        let mut removed = None;
        let mut too_few = false;
        if let Ok(mut accounts) = self.nas.accounts.lock() {
            if accounts.len() <= 1 {
                too_few = true;
            } else if index < accounts.len() {
                removed = Some(accounts.remove(index).username);
                nas::save_accounts(&accounts);
            }
        }
        if too_few {
            self.toast("至少保留一个有效账号");
            return;
        }
        self.nas.selected_account = None;
        if let Some(username) = removed {
            self.toast(format!("已删除账号：{}", username));
        }
    }
}
