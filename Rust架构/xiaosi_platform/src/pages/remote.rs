// SPDX-License-Identifier: MIT
// Copyright (c) 2026 小思分布式人工智能平台
use crate::app::XiaosiApp;
use crate::remote;
use crate::ui::widgets::{self, card};
use egui::{pos2, vec2, Align2, FontId, Rounding, Sense, Ui};

impl XiaosiApp {
    pub(crate) fn page_remote(&mut self, ui: &mut Ui) {
        let theme = self.theme.clone();
        widgets::page_header(ui, &theme, "远程连接", "SSH / 远程服务器统一管理");

        // ===== 服务器列表 =====
        let servers = self.remote.servers.clone();
        let selected = self.remote.selected;
        card(ui, &theme, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new("服务器列表")
                        .size(13.0)
                        .strong()
                        .color(theme.text),
                );
                ui.label(
                    egui::RichText::new(format!("{} 台", servers.len()))
                        .size(10.5)
                        .color(theme.secondary),
                );
                if self.remote.checking {
                    ui.label(
                        egui::RichText::new("检查中…")
                            .size(10.5)
                            .color(theme.warning),
                    );
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if widgets::pill_button(ui, &theme, "检查状态", false, Some(88.0)).clicked() {
                        self.check_remote_status();
                    }
                    if widgets::pill_button(ui, &theme, "删除选中", false, Some(88.0)).clicked() {
                        self.delete_remote_server();
                    }
                    if widgets::pill_button(ui, &theme, "打开终端", false, Some(88.0)).clicked() {
                        self.open_remote_terminal();
                    }
                    if widgets::pill_button(ui, &theme, "系统指标", false, Some(88.0)).clicked() {
                        self.remote_metrics();
                    }
                });
            });
            ui.add_space(6.0);

            let (header, _) = ui.allocate_exact_size(vec2(ui.available_width(), 26.0), Sense::hover());
            let painter = ui.painter();
            painter.rect_filled(header, Rounding::same(6.0), theme.table_header_bg);
            let widths = [170.0, 220.0, 70.0, 150.0, 120.0];
            let headers = ["名称", "地址", "端口", "状态", "最后检查"];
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
                .id_salt("remote_table")
                .max_height(300.0)
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    if servers.is_empty() {
                        ui.add_space(8.0);
                        ui.label(
                            egui::RichText::new("还没有服务器，先在下方添加一台。")
                                .size(10.5)
                                .color(theme.secondary),
                        );
                        return;
                    }
                    for (index, server) in servers.iter().enumerate() {
                        let (rect, response) =
                            ui.allocate_exact_size(vec2(ui.available_width(), 24.0), Sense::click());
                        let is_selected = selected == Some(index);
                        let painter = ui.painter();
                        if is_selected {
                            painter.rect_filled(rect, Rounding::ZERO, theme.accent_light);
                        } else if index % 2 == 1 {
                            painter.rect_filled(rect, Rounding::ZERO, theme.hover_bg);
                        }
                        let values = [
                            server.name.clone(),
                            server.host.clone(),
                            server.port.to_string(),
                            if server.status.is_empty() {
                                "未检查".to_owned()
                            } else {
                                server.status.clone()
                            },
                            if server.last_check.is_empty() {
                                "—".to_owned()
                            } else {
                                server.last_check.clone()
                            },
                        ];
                        let mut x = rect.left() + 12.0;
                        for (column, value) in values.iter().enumerate() {
                            let color = match column {
                                3 if value.contains("在线") => theme.success,
                                3 if value.contains("离线") => theme.error,
                                3 => theme.secondary,
                                _ => theme.text,
                            };
                            painter.text(
                                pos2(x, rect.center().y),
                                Align2::LEFT_CENTER,
                                value.as_str(),
                                FontId::proportional(11.0),
                                color,
                            );
                            x += widths[column];
                        }
                        if response.clicked() {
                            self.remote.selected = Some(index);
                        }
                    }
                });
        });

        ui.add_space(8.0);

        // ===== 添加服务器 =====
        card(ui, &theme, |ui| {
            ui.set_width(ui.available_width());
            ui.label(
                egui::RichText::new("添加服务器")
                    .size(13.0)
                    .strong()
                    .color(theme.text),
            );
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                for (label, value) in [
                    ("名称", &mut self.remote.form_name),
                    ("主机地址", &mut self.remote.form_host),
                    ("用户名", &mut self.remote.form_user),
                ] {
                    ui.label(
                        egui::RichText::new(label)
                            .size(10.5)
                            .color(theme.secondary),
                    );
                    ui.add_sized([150.0, 28.0], egui::TextEdit::singleline(value));
                }
                ui.label(
                    egui::RichText::new("端口")
                        .size(10.5)
                        .color(theme.secondary),
                );
                ui.add_sized(
                    [70.0, 28.0],
                    egui::TextEdit::singleline(&mut self.remote.form_port),
                );
                ui.label(
                    egui::RichText::new("密码")
                        .size(10.5)
                        .color(theme.secondary),
                );
                ui.add_sized(
                    [140.0, 28.0],
                    egui::TextEdit::singleline(&mut self.remote.form_password).password(true),
                );
                if widgets::pill_button(ui, &theme, "添加服务器", true, Some(100.0)).clicked() {
                    self.add_remote_server();
                }
            });
            ui.add_space(2.0);
            ui.label(
                egui::RichText::new(
                    "密码认证需要本机安装 plink.exe（PuTTY）；未安装时使用 SSH 密钥认证，可先点“打开终端”手动登录一次。",
                )
                .size(10.0)
                .color(theme.secondary),
            );
        });

        ui.add_space(8.0);

        // ===== 命令执行 =====
        card(ui, &theme, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new("命令执行")
                        .size(13.0)
                        .strong()
                        .color(theme.text),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if widgets::pill_button(ui, &theme, "清空输出", false, Some(90.0)).clicked() {
                        self.remote.output.clear();
                    }
                });
            });
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.add_sized(
                    [(ui.available_width() - 230.0).max(200.0), 28.0],
                    egui::TextEdit::singleline(&mut self.remote.command)
                        .hint_text("输入要执行的命令，例如 uptime"),
                );
                if widgets::pill_button(ui, &theme, "执行选中", true, Some(100.0)).clicked() {
                    self.exec_remote_selected();
                }
                if widgets::pill_button(ui, &theme, "全部批量", false, Some(100.0)).clicked() {
                    self.exec_remote_all();
                }
            });
            ui.add_space(6.0);
            egui::ScrollArea::vertical()
                .id_salt("remote_output")
                .max_height(240.0)
                .auto_shrink([false, false])
                .stick_to_bottom(true)
                .show(ui, |ui| {
                    if self.remote.output.is_empty() {
                        ui.label(
                            egui::RichText::new("命令输出将显示在这里")
                                .size(10.5)
                                .color(theme.secondary),
                        );
                    }
                    for line in &self.remote.output {
                        ui.label(
                            egui::RichText::new(line)
                                .size(10.0)
                                .monospace()
                                .color(theme.text),
                        );
                    }
                });
        });
    }

    fn add_remote_server(&mut self) {
        let name = self.remote.form_name.trim().to_owned();
        let host = self.remote.form_host.trim().to_owned();
        if name.is_empty() || host.is_empty() {
            self.toast("名称和主机地址不能为空");
            return;
        }
        let port = match self.remote.form_port.trim() {
            "" => 22,
            value => match value.parse::<u16>() {
                Ok(port) if port > 0 => port,
                _ => {
                    self.toast("端口必须是 1-65535 之间的整数");
                    return;
                }
            },
        };
        let username = {
            let value = self.remote.form_user.trim();
            if value.is_empty() {
                "root".to_owned()
            } else {
                value.to_owned()
            }
        };
        self.remote.servers.push(remote::RemoteServer {
            name: name.clone(),
            host,
            port,
            username,
            password: self.remote.form_password.clone(),
            status: String::new(),
            last_check: String::new(),
        });
        remote::save_servers(&self.remote.servers);
        self.remote.form_name.clear();
        self.remote.form_host.clear();
        self.remote.form_port.clear();
        self.remote.form_user.clear();
        self.remote.form_password.clear();
        self.toast(format!("已添加服务器：{}", name));
    }

    fn selected_remote_server(&mut self) -> Option<remote::RemoteServer> {
        let Some(index) = self.remote.selected else {
            self.toast("请先选择一台服务器");
            return None;
        };
        self.remote.servers.get(index).cloned()
    }

    fn check_remote_status(&mut self) {
        if self.remote.checking || self.remote.servers.is_empty() {
            return;
        }
        self.remote.checking = true;
        remote::check_servers(self.worker_tx.clone(), self.remote.servers.clone());
    }

    fn delete_remote_server(&mut self) {
        let Some(index) = self.remote.selected else {
            self.toast("请先选择一台服务器");
            return;
        };
        if index >= self.remote.servers.len() {
            return;
        }
        let removed = self.remote.servers.remove(index);
        self.remote.selected = None;
        remote::save_servers(&self.remote.servers);
        self.toast(format!("已删除服务器：{}", removed.name));
    }

    fn open_remote_terminal(&mut self) {
        let Some(server) = self.selected_remote_server() else {
            return;
        };
        match remote::open_terminal(&server) {
            Ok(()) => self.toast(format!("正在打开 {} 的 SSH 终端", server.name)),
            Err(message) => self.toast(message),
        }
    }

    fn remote_metrics(&mut self) {
        let Some(server) = self.selected_remote_server() else {
            return;
        };
        self.remote
            .output
            .push(format!(">>> [{}] 获取系统指标…", server.name));
        remote::metrics(self.worker_tx.clone(), server);
    }

    fn exec_remote_selected(&mut self) {
        let Some(server) = self.selected_remote_server() else {
            return;
        };
        let command = self.remote.command.trim().to_owned();
        if command.is_empty() {
            self.toast("请输入要执行的命令");
            return;
        }
        remote::execute_command(self.worker_tx.clone(), server.clone(), command, server.name);
    }

    fn exec_remote_all(&mut self) {
        let command = self.remote.command.trim().to_owned();
        if command.is_empty() {
            self.toast("请输入要执行的命令");
            return;
        }
        if self.remote.servers.is_empty() {
            self.toast("没有可执行的服务器");
            return;
        }
        for server in self.remote.servers.clone() {
            remote::execute_command(
                self.worker_tx.clone(),
                server.clone(),
                command.clone(),
                server.name,
            );
        }
    }
}
