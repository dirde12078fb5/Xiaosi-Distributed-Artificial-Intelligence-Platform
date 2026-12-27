// SPDX-License-Identifier: MIT
// Copyright (c) 2026 小思分布式人工智能平台
use crate::app::XiaosiApp;
use crate::netpro;
use crate::theme::Theme;
use crate::ui::widgets::{self, card};
use egui::Ui;
use std::path::PathBuf;

impl XiaosiApp {
    pub(crate) fn page_network_pro(&mut self, ui: &mut Ui) {
        let theme = self.theme.clone();
        widgets::page_header(ui, &theme, "网络 PRO", "网络服务与端口管理");

        // 首次进入自动获取公网 IP
        if self.netpro.public_ip.is_empty() && !self.netpro.public_ip_loading {
            self.netpro.public_ip_loading = true;
            netpro::fetch_public_ip(self.worker_tx.clone());
        }

        // ===== 网络信息 =====
        card(ui, &theme, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new("网络信息")
                        .size(13.0)
                        .strong()
                        .color(theme.text),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if widgets::pill_button(ui, &theme, "刷新", false, Some(72.0)).clicked() {
                        self.refresh_netpro();
                    }
                    if widgets::pill_button(ui, &theme, "打开目录", false, Some(88.0)).clicked() {
                        open_directory(&self.netpro.shared_dir);
                    }
                });
            });
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new("本地 IP")
                        .size(11.0)
                        .color(theme.secondary),
                );
                let text = if self.netpro.local_ips.is_empty() {
                    "N/A".to_owned()
                } else {
                    self.netpro.local_ips.join(" · ")
                };
                ui.label(egui::RichText::new(text).size(12.0).color(theme.accent_soft));
            });
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new("公网 IP")
                        .size(11.0)
                        .color(theme.secondary),
                );
                let text = if self.netpro.public_ip_loading {
                    "获取中…".to_owned()
                } else if self.netpro.public_ip.is_empty() {
                    "—".to_owned()
                } else {
                    self.netpro.public_ip.clone()
                };
                ui.label(egui::RichText::new(text).size(12.0).color(theme.accent_soft));
            });
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new("共享目录")
                        .size(11.0)
                        .color(theme.secondary),
                );
                ui.add_sized(
                    [520.0, 28.0],
                    egui::TextEdit::singleline(&mut self.netpro.shared_dir)
                        .hint_text("HTTP 服务的根目录"),
                );
            });
            ui.add_space(2.0);
            let active = self.netpro.active_services();
            ui.label(
                egui::RichText::new(if active.is_empty() {
                    "已开启服务：暂无".to_owned()
                } else {
                    format!("已开启服务：{}", active.join("  |  "))
                })
                .size(10.5)
                .color(theme.secondary),
            );
        });

        ui.add_space(8.0);

        // ===== 工具栏 =====
        ui.horizontal(|ui| {
            if widgets::pill_button(ui, &theme, "全部启动", true, Some(100.0)).clicked() {
                for kind in netpro::ServiceKind::ALL {
                    self.start_pro_service(true, kind);
                    self.start_pro_service(false, kind);
                }
            }
            if widgets::pill_button(ui, &theme, "全部停止", false, Some(100.0)).clicked() {
                for kind in netpro::ServiceKind::ALL {
                    self.stop_pro_service(true, kind);
                    self.stop_pro_service(false, kind);
                }
            }
            if widgets::pill_button(ui, &theme, "保存配置", false, Some(100.0)).clicked() {
                netpro::save_config(&self.netpro);
                self.netpro.log("网络 PRO 配置已保存");
            }
            if widgets::pill_button(ui, &theme, "加载配置", false, Some(100.0)).clicked() {
                if netpro::load_config(&mut self.netpro) {
                    self.netpro.log("网络 PRO 配置已加载");
                } else {
                    self.toast("没有可加载的配置文件");
                }
            }
        });

        ui.add_space(8.0);
        self.pro_service_card(ui, &theme, true);
        ui.add_space(8.0);
        self.pro_service_card(ui, &theme, false);
        ui.add_space(8.0);

        // ===== 运行日志 =====
        card(ui, &theme, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new("运行日志")
                        .size(13.0)
                        .strong()
                        .color(theme.text),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if widgets::pill_button(ui, &theme, "清空", false, Some(72.0)).clicked() {
                        self.netpro.logs.clear();
                    }
                    ui.label(
                        egui::RichText::new(format!("{} 条", self.netpro.logs.len()))
                            .size(10.5)
                            .color(theme.secondary),
                    );
                });
            });
            ui.add_space(4.0);
            egui::ScrollArea::vertical()
                .id_salt("network_pro_log")
                .max_height(180.0)
                .auto_shrink([false, false])
                .stick_to_bottom(true)
                .show(ui, |ui| {
                    if self.netpro.logs.is_empty() {
                        ui.label(
                            egui::RichText::new("暂无日志")
                                .size(10.5)
                                .color(theme.secondary),
                        );
                    }
                    for line in &self.netpro.logs {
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

    fn pro_service_card(&mut self, ui: &mut Ui, theme: &Theme, intra: bool) {
        let title = if intra { "内网服务" } else { "外网服务" };
        let id = if intra { "pro_ip_intra" } else { "pro_ip_extra" };
        card(ui, theme, |ui| {
            ui.set_width(ui.available_width());
            let running_count = netpro::ServiceKind::ALL
                .iter()
                .filter(|kind| self.pro_service_running(intra, **kind))
                .count();
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new(title)
                        .size(13.0)
                        .strong()
                        .color(theme.text),
                );
                ui.label(
                    egui::RichText::new(if running_count > 0 {
                        format!("● 运行中 {}/4", running_count)
                    } else {
                        "● 已停止".to_owned()
                    })
                    .size(10.5)
                    .color(if running_count > 0 {
                        theme.success
                    } else {
                        theme.secondary
                    }),
                );
            });
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new("服务 IP")
                        .size(10.5)
                        .color(theme.secondary),
                );
                let current = if intra {
                    self.netpro.intranet_ip.clone()
                } else {
                    self.netpro.extranet_ip.clone()
                };
                egui::ComboBox::from_id_salt(id)
                    .selected_text(if current.is_empty() {
                        "0.0.0.0".to_owned()
                    } else {
                        current.clone()
                    })
                    .width(150.0)
                    .show_ui(ui, |ui| {
                        if ui.selectable_label(current.is_empty(), "0.0.0.0").clicked() {
                            if intra {
                                self.netpro.intranet_ip.clear();
                            } else {
                                self.netpro.extranet_ip.clear();
                            }
                        }
                        for ip in self.netpro.local_ips.clone() {
                            if ui.selectable_label(current == ip, &ip).clicked() {
                                if intra {
                                    self.netpro.intranet_ip = ip.clone();
                                } else {
                                    self.netpro.extranet_ip = ip.clone();
                                }
                            }
                        }
                    });
            });
            ui.add_space(8.0);

            for kind in netpro::ServiceKind::ALL {
                self.pro_service_row(ui, theme, intra, kind);
                ui.add_space(2.0);
            }

            ui.add_space(4.0);
            ui.label(
                egui::RichText::new(
                    "HTTPS 首次启动自动生成 10 年有效期自签名证书；FTP 使用 NAS 页面的账号与权限；P2P 监听组网端口，客户端接入与连通性测试结果写入运行日志。",
                )
                .size(10.0)
                .color(theme.secondary),
            );
        });
    }

    fn pro_service_row(
        &mut self,
        ui: &mut Ui,
        theme: &Theme,
        intra: bool,
        kind: netpro::ServiceKind,
    ) {
        let running = self.pro_service_running(intra, kind);
        let addr = self.pro_service_addr(intra, kind);
        ui.horizontal(|ui| {
            ui.add_sized(
                [52.0, 30.0],
                egui::Label::new(
                    egui::RichText::new(kind.label())
                        .size(11.0)
                        .color(theme.text),
                ),
            );
            ui.label(
                egui::RichText::new("端口")
                    .size(10.5)
                    .color(theme.secondary),
            );
            let port_value = self.pro_port_mut(intra, kind);
            ui.add_sized([70.0, 28.0], egui::TextEdit::singleline(port_value));
            let is_p2p = kind == netpro::ServiceKind::P2p;
            if is_p2p {
                ui.add_space(8.0);
                ui.label(
                    egui::RichText::new("目标 IP")
                        .size(10.5)
                        .color(theme.secondary),
                );
                let target = if intra {
                    &mut self.netpro.p2p_target_intra
                } else {
                    &mut self.netpro.p2p_target_extra
                };
                ui.add_sized(
                    [120.0, 28.0],
                    egui::TextEdit::singleline(target).hint_text("对方地址"),
                );
            }
            ui.add_space(8.0);
            if running {
                if widgets::pill_button(ui, theme, "停止", false, Some(80.0)).clicked() {
                    self.stop_pro_service(intra, kind);
                }
            } else if widgets::pill_button(ui, theme, "启动", true, Some(80.0)).clicked() {
                self.start_pro_service(intra, kind);
            }
            if is_p2p
                && widgets::pill_button(ui, theme, "连接", false, Some(72.0)).clicked()
            {
                self.connect_pro_p2p(intra);
            }
            if let Some(addr) = addr {
                ui.label(
                    egui::RichText::new(format!("访问地址：{}", addr))
                        .size(10.5)
                        .color(theme.accent_soft),
                );
            }
        });
    }

    fn pro_service_running(&self, intra: bool, kind: netpro::ServiceKind) -> bool {
        match (intra, kind) {
            (true, netpro::ServiceKind::Http) => self.netpro.http_intra.is_some(),
            (false, netpro::ServiceKind::Http) => self.netpro.http_extra.is_some(),
            (true, netpro::ServiceKind::Https) => self.netpro.https_intra.is_some(),
            (false, netpro::ServiceKind::Https) => self.netpro.https_extra.is_some(),
            (true, netpro::ServiceKind::Ftp) => self.netpro.ftp_intra.is_some(),
            (false, netpro::ServiceKind::Ftp) => self.netpro.ftp_extra.is_some(),
            (true, netpro::ServiceKind::P2p) => self.netpro.p2p_intra.is_some(),
            (false, netpro::ServiceKind::P2p) => self.netpro.p2p_extra.is_some(),
        }
    }

    fn pro_service_addr(&self, intra: bool, kind: netpro::ServiceKind) -> Option<String> {
        match (intra, kind) {
            (true, netpro::ServiceKind::Http) => {
                self.netpro.http_intra.as_ref().map(|server| server.addr.clone())
            }
            (false, netpro::ServiceKind::Http) => {
                self.netpro.http_extra.as_ref().map(|server| server.addr.clone())
            }
            (true, netpro::ServiceKind::Https) => {
                self.netpro.https_intra.as_ref().map(|server| server.addr.clone())
            }
            (false, netpro::ServiceKind::Https) => {
                self.netpro.https_extra.as_ref().map(|server| server.addr.clone())
            }
            (true, netpro::ServiceKind::Ftp) => {
                self.netpro.ftp_intra.as_ref().map(|server| server.addr.clone())
            }
            (false, netpro::ServiceKind::Ftp) => {
                self.netpro.ftp_extra.as_ref().map(|server| server.addr.clone())
            }
            (true, netpro::ServiceKind::P2p) => {
                self.netpro.p2p_intra.as_ref().map(|server| server.addr.clone())
            }
            (false, netpro::ServiceKind::P2p) => {
                self.netpro.p2p_extra.as_ref().map(|server| server.addr.clone())
            }
        }
    }

    fn pro_port_value(&self, intra: bool, kind: netpro::ServiceKind) -> String {
        match (intra, kind) {
            (true, netpro::ServiceKind::Http) => self.netpro.http_port_intra.clone(),
            (false, netpro::ServiceKind::Http) => self.netpro.http_port_extra.clone(),
            (true, netpro::ServiceKind::Https) => self.netpro.https_port_intra.clone(),
            (false, netpro::ServiceKind::Https) => self.netpro.https_port_extra.clone(),
            (true, netpro::ServiceKind::Ftp) => self.netpro.ftp_port_intra.clone(),
            (false, netpro::ServiceKind::Ftp) => self.netpro.ftp_port_extra.clone(),
            (true, netpro::ServiceKind::P2p) => self.netpro.p2p_port_intra.clone(),
            (false, netpro::ServiceKind::P2p) => self.netpro.p2p_port_extra.clone(),
        }
    }

    fn pro_port_mut(&mut self, intra: bool, kind: netpro::ServiceKind) -> &mut String {
        match (intra, kind) {
            (true, netpro::ServiceKind::Http) => &mut self.netpro.http_port_intra,
            (false, netpro::ServiceKind::Http) => &mut self.netpro.http_port_extra,
            (true, netpro::ServiceKind::Https) => &mut self.netpro.https_port_intra,
            (false, netpro::ServiceKind::Https) => &mut self.netpro.https_port_extra,
            (true, netpro::ServiceKind::Ftp) => &mut self.netpro.ftp_port_intra,
            (false, netpro::ServiceKind::Ftp) => &mut self.netpro.ftp_port_extra,
            (true, netpro::ServiceKind::P2p) => &mut self.netpro.p2p_port_intra,
            (false, netpro::ServiceKind::P2p) => &mut self.netpro.p2p_port_extra,
        }
    }

    pub(crate) fn refresh_netpro(&mut self) {
        self.netpro.local_ips = netpro::collect_local_ips();
        if self.netpro.intranet_ip.is_empty() {
            if let Some(first) = self.netpro.local_ips.first().cloned() {
                self.netpro.intranet_ip = first.clone();
                self.netpro.extranet_ip = first;
            }
        }
        self.netpro.public_ip_loading = true;
        netpro::fetch_public_ip(self.worker_tx.clone());
        self.netpro.log("网络信息已刷新");
    }

    pub(crate) fn start_pro_service(&mut self, intra: bool, kind: netpro::ServiceKind) {
        if self.pro_service_running(intra, kind) {
            return;
        }
        let host = if intra {
            self.netpro.intranet_ip.clone()
        } else {
            self.netpro.extranet_ip.clone()
        };
        let port_text = self.pro_port_value(intra, kind);
        let port = match port_text.trim().parse::<u16>() {
            Ok(port) if port > 0 => port,
            _ => {
                self.toast("端口号无效");
                return;
            }
        };
        let ip = if host.trim().is_empty() {
            "0.0.0.0".to_owned()
        } else {
            host
        };
        let root = PathBuf::from(self.netpro.shared_dir.trim());
        if !root.is_dir() {
            let message = format!("共享目录不存在：{}", root.display());
            self.netpro.log(message.clone());
            self.toast(message);
            return;
        }
        let result: Result<String, String> = match kind {
            netpro::ServiceKind::Http => {
                netpro::start_http(self.worker_tx.clone(), ip, port, root).map(|server| {
                    let addr = server.addr.clone();
                    if intra {
                        self.netpro.http_intra = Some(server);
                    } else {
                        self.netpro.http_extra = Some(server);
                    }
                    addr
                })
            }
            netpro::ServiceKind::Https => {
                let lan_ip = if ip == "0.0.0.0" {
                    "127.0.0.1".to_owned()
                } else {
                    ip.clone()
                };
                crate::nas::start_https(
                    self.worker_tx.clone(),
                    ip,
                    port,
                    root,
                    self.nas.accounts.clone(),
                    lan_ip,
                )
                .map(|server| {
                    let addr = server.addr.clone();
                    if intra {
                        self.netpro.https_intra = Some(server);
                    } else {
                        self.netpro.https_extra = Some(server);
                    }
                    addr
                })
            }
            netpro::ServiceKind::Ftp => crate::ftp::start_ftp(
                self.worker_tx.clone(),
                ip,
                port,
                root,
                self.nas.accounts.clone(),
            )
            .map(|server| {
                let addr = server.addr.clone();
                if intra {
                    self.netpro.ftp_intra = Some(server);
                } else {
                    self.netpro.ftp_extra = Some(server);
                }
                addr
            }),
            netpro::ServiceKind::P2p => {
                netpro::start_p2p(self.worker_tx.clone(), ip, port).map(|server| {
                    let addr = server.addr.clone();
                    if intra {
                        self.netpro.p2p_intra = Some(server);
                    } else {
                        self.netpro.p2p_extra = Some(server);
                    }
                    addr
                })
            }
        };
        match result {
            Ok(addr) => {
                self.netpro.log(format!(
                    "网络 PRO {} 服务已启动：{}",
                    kind.label(),
                    addr
                ));
            }
            Err(message) => {
                self.netpro.log(message.clone());
                self.toast(message);
            }
        }
    }

    pub(crate) fn stop_pro_service(&mut self, intra: bool, kind: netpro::ServiceKind) {
        let addr = match (intra, kind) {
            (true, netpro::ServiceKind::Http) => self.netpro.http_intra.take().map(|server| {
                server.stop();
                server.addr
            }),
            (false, netpro::ServiceKind::Http) => self.netpro.http_extra.take().map(|server| {
                server.stop();
                server.addr
            }),
            (true, netpro::ServiceKind::Https) => self.netpro.https_intra.take().map(|server| {
                server.stop();
                server.addr
            }),
            (false, netpro::ServiceKind::Https) => self.netpro.https_extra.take().map(|server| {
                server.stop();
                server.addr
            }),
            (true, netpro::ServiceKind::Ftp) => self.netpro.ftp_intra.take().map(|server| {
                server.stop();
                server.addr
            }),
            (false, netpro::ServiceKind::Ftp) => self.netpro.ftp_extra.take().map(|server| {
                server.stop();
                server.addr
            }),
            (true, netpro::ServiceKind::P2p) => self.netpro.p2p_intra.take().map(|server| {
                server.stop();
                server.addr
            }),
            (false, netpro::ServiceKind::P2p) => self.netpro.p2p_extra.take().map(|server| {
                server.stop();
                server.addr
            }),
        };
        if let Some(addr) = addr {
            self.netpro.log(format!(
                "正在停止网络 PRO {} 服务：{}",
                kind.label(),
                addr
            ));
        }
    }

    fn connect_pro_p2p(&mut self, intra: bool) {
        let target = if intra {
            self.netpro.p2p_target_intra.trim().to_owned()
        } else {
            self.netpro.p2p_target_extra.trim().to_owned()
        };
        if target.is_empty() {
            self.toast("请输入目标 IP");
            return;
        }
        let port_text = self.pro_port_value(intra, netpro::ServiceKind::P2p);
        let port = match port_text.trim().parse::<u16>() {
            Ok(port) if port > 0 => port,
            _ => {
                self.toast("端口号无效");
                return;
            }
        };
        netpro::connect_p2p(self.worker_tx.clone(), target, port);
    }
}

fn open_directory(path: &str) {
    let path = path.trim();
    if path.is_empty() {
        return;
    }
    #[cfg(windows)]
    {
        let _ = std::process::Command::new("explorer").arg(path).spawn();
    }
}
