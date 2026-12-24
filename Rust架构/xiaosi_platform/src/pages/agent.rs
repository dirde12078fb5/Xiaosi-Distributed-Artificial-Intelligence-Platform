use crate::agent::{self, PRESETS};
use crate::app::XiaosiApp;
use crate::theme::Theme;
use crate::ui::widgets::{self, card};
use egui::{Frame, Margin, Rounding, Ui};
use std::sync::atomic::Ordering;

impl XiaosiApp {
    pub(crate) fn page_agent(&mut self, ui: &mut Ui) {
        let theme = self.theme.clone();

        // ===== 页头（右侧显示 GPU 状态） =====
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.label(
                    egui::RichText::new(self.i18n.t("tab_agent"))
                        .size(22.0)
                        .strong()
                        .color(theme.text),
                );
                ui.label(
                    egui::RichText::new("公司级 AI 工作台 · 本地模型 / 分布式推理 / 多模型对比")
                        .size(12.0)
                        .color(theme.secondary),
                );
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let gpu_text = self
                    .snapshot
                    .gpu
                    .as_ref()
                    .map(|gpu| format!("{} · {:.0}%", gpu.name, gpu.utilization))
                    .unwrap_or_else(|| "未检测到 NVIDIA 显卡".to_owned());
                ui.label(
                    egui::RichText::new(gpu_text)
                        .size(10.5)
                        .color(theme.secondary),
                );
            });
        });
        ui.add_space(10.0);

        // ===== 推理服务 =====
        card(ui, &theme, |ui| {
            ui.set_width(ui.available_width());
            ui.label(
                egui::RichText::new("推理服务")
                    .size(13.0)
                    .strong()
                    .color(theme.text),
            );
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                let dot_color = if self.agent.connected {
                    theme.success
                } else {
                    theme.secondary
                };
                ui.label(egui::RichText::new("●").size(11.0).color(dot_color));
                ui.label(
                    egui::RichText::new(&self.agent.status)
                        .size(11.0)
                        .strong()
                        .color(theme.text),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if widgets::pill_button(ui, &theme, "连接", true, Some(76.0)).clicked() {
                        self.connect_agent();
                    }
                    ui.add_sized(
                        [250.0, 28.0],
                        egui::TextEdit::singleline(&mut self.agent.endpoint)
                            .hint_text("接口地址，例如 http://127.0.0.1:1234/v1"),
                    );
                    egui::ComboBox::from_id_salt("agent_preset")
                        .selected_text(PRESETS[self.agent.preset_index].0)
                        .width(170.0)
                        .show_ui(ui, |ui| {
                            for (index, preset) in PRESETS.iter().enumerate() {
                                if ui
                                    .selectable_label(self.agent.preset_index == index, preset.0)
                                    .clicked()
                                {
                                    self.agent.preset_index = index;
                                    if !preset.1.is_empty() {
                                        self.agent.endpoint = preset.1.to_owned();
                                    }
                                    self.agent.model = preset.2.to_owned();
                                    self.agent.models.clear();
                                    self.agent.compare_models.clear();
                                    self.agent.compare_results.clear();
                                    self.agent.connected = false;
                                    self.agent.status = "未连接".to_owned();
                                    self.persist_agent();
                                }
                            }
                        });
                    ui.label(
                        egui::RichText::new("服务")
                            .size(10.5)
                            .color(theme.secondary),
                    );
                });
            });
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new("对话模型")
                        .size(10.5)
                        .color(theme.secondary),
                );
                ui.add_sized(
                    [230.0, 28.0],
                    egui::TextEdit::singleline(&mut self.agent.model).hint_text("模型名"),
                );
                if !self.agent.models.is_empty() {
                    egui::ComboBox::from_id_salt("agent_model_pick")
                        .selected_text("选择已发现模型")
                        .width(190.0)
                        .show_ui(ui, |ui| {
                            let models = self.agent.models.clone();
                            for model in models {
                                if ui
                                    .selectable_label(self.agent.model == model, &model)
                                    .clicked()
                                {
                                    self.agent.model = model.clone();
                                    self.persist_agent();
                                }
                            }
                        });
                }
                if widgets::pill_button(ui, &theme, "刷新模型", false, Some(90.0)).clicked() {
                    self.connect_agent();
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let key_response = ui.add_sized(
                        [210.0, 28.0],
                        egui::TextEdit::singleline(&mut self.agent.api_key)
                            .password(true)
                            .hint_text("API Key（本地模型可留空）"),
                    );
                    if !self.agent.api_key.is_empty() {
                        key_response.on_hover_text(format!(
                            "当前 Key：{}",
                            agent::mask_key(&self.agent.api_key)
                        ));
                    }
                    ui.label(
                        egui::RichText::new("模型 Key")
                            .size(10.5)
                            .color(theme.secondary),
                    );
                });
            });
            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    egui::RichText::new("企业助手")
                        .size(10.5)
                        .color(theme.secondary),
                );
                for (id, label, _) in agent::ASSISTANT_PROFILES {
                    if widgets::pill_small(
                        ui,
                        &theme,
                        label,
                        self.agent.profile.as_str() == *id,
                    )
                    .clicked()
                    {
                        self.agent.profile = (*id).to_owned();
                        self.persist_agent();
                    }
                }
            });
            if self.agent.connected && self.agent.models.len() > 1 {
                ui.add_space(5.0);
                ui.horizontal_wrapped(|ui| {
                    ui.label(
                        egui::RichText::new("并行对比")
                            .size(10.5)
                            .color(theme.secondary),
                    );
                    if widgets::pill_small(
                        ui,
                        &theme,
                        "同服务多模型",
                        self.agent.compare_mode,
                    )
                    .clicked()
                    {
                        self.agent.compare_mode = !self.agent.compare_mode;
                        self.persist_agent();
                    }
                    let mut selection_changed = false;
                    ui.menu_button(
                        format!("选择模型 · {} / 4", self.agent.compare_models.len()),
                        |ui| {
                            ui.set_min_width(260.0);
                            ui.label(
                                egui::RichText::new("选择同一接口下最多 4 个模型")
                                    .size(10.0)
                                    .color(theme.secondary),
                            );
                            let models = self.agent.models.clone();
                            for model in models {
                                let mut selected = self.agent.compare_models.contains(&model);
                                if ui.checkbox(&mut selected, &model).changed() {
                                    if selected && self.agent.compare_models.len() < 4 {
                                        self.agent.compare_models.push(model);
                                        selection_changed = true;
                                    } else if !selected {
                                        self.agent.compare_models.retain(|item| item != &model);
                                        selection_changed = true;
                                    }
                                }
                            }
                        },
                    );
                    if selection_changed {
                        self.persist_agent();
                    }
                    ui.label(
                        egui::RichText::new("并行调用会分别消耗所选模型额度")
                            .size(10.0)
                            .color(theme.secondary),
                    );
                });
            }
        });

        ui.add_space(8.0);

        // ===== 模型服务与分发 =====
        let runtime_models = self.agent.runtime_models.clone();
        let runtime_selected = self.agent.runtime_selected;
        let runtime_status = self.agent.runtime_status.clone();
        let runtime_detail = self.agent.runtime_detail.clone();
        let runtime_ok = self.agent.runtime_ok;
        card(ui, &theme, |ui| {
            ui.set_width(ui.available_width());
            ui.label(
                egui::RichText::new("模型服务与分发")
                    .size(13.0)
                    .strong()
                    .color(theme.text),
            );
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new("本机模型")
                        .size(10.5)
                        .color(theme.secondary),
                );
                let selected_text = runtime_models
                    .get(runtime_selected)
                    .map(|model| model.display())
                    .unwrap_or_else(|| "尚未发现模型".to_owned());
                egui::ComboBox::from_id_salt("agent_runtime_model")
                    .selected_text(selected_text)
                    .width(300.0)
                    .show_ui(ui, |ui| {
                        for (index, model) in runtime_models.iter().enumerate() {
                            if ui
                                .selectable_label(runtime_selected == index, model.display())
                                .clicked()
                            {
                                self.agent.runtime_selected = index;
                            }
                        }
                    });
                if widgets::pill_button(ui, &theme, "加载", true, Some(64.0)).clicked() {
                    self.load_agent_runtime_model();
                }
                if widgets::pill_button(ui, &theme, "服务", false, Some(64.0)).clicked() {
                    self.start_agent_runtime_server();
                }
                if widgets::pill_button(ui, &theme, "刷新", false, Some(64.0)).clicked() {
                    self.refresh_agent_runtime();
                }
                if widgets::pill_button(ui, &theme, "导入", false, Some(64.0)).clicked() {
                    self.import_agent_runtime_model();
                }
                if widgets::pill_button(ui, &theme, "下载", false, Some(64.0)).clicked() {
                    self.agent.show_download = true;
                }
                if widgets::pill_button(ui, &theme, "目录", false, Some(64.0)).clicked() {
                    self.open_agent_models_dir();
                }
            });
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                let dot = match runtime_ok {
                    Some(true) => theme.success,
                    Some(false) => theme.warning,
                    None => theme.secondary,
                };
                ui.label(egui::RichText::new("●").size(11.0).color(dot));
                ui.label(
                    egui::RichText::new(&runtime_status)
                        .size(10.5)
                        .color(theme.secondary),
                );
            });
            ui.add_space(2.0);
            ui.label(
                egui::RichText::new(&runtime_detail)
                    .size(10.0)
                    .color(theme.secondary),
            );
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new("服务分发")
                        .size(10.5)
                        .color(theme.secondary),
                );
                ui.add_sized(
                    [96.0, 28.0],
                    egui::TextEdit::singleline(&mut self.agent.dist_host).hint_text("0.0.0.0"),
                );
                ui.label(egui::RichText::new(":").size(11.0).color(theme.secondary));
                ui.add_sized(
                    [56.0, 28.0],
                    egui::TextEdit::singleline(&mut self.agent.dist_port),
                );
                ui.label(
                    egui::RichText::new("模式")
                        .size(10.5)
                        .color(theme.secondary),
                );
                if widgets::pill_small(ui, &theme, "跟随当前连接", !self.agent.dist_aggregate)
                    .clicked()
                {
                    self.agent.dist_aggregate = false;
                }
                if widgets::pill_small(ui, &theme, "本地+API 聚合", self.agent.dist_aggregate)
                    .clicked()
                {
                    self.agent.dist_aggregate = true;
                }
                ui.add_sized(
                    [150.0, 28.0],
                    egui::TextEdit::singleline(&mut self.agent.dist_key)
                        .password(true)
                        .hint_text("分发 Key（可空）"),
                );
                let running = self.agent.dist_server.is_some();
                if running {
                    if widgets::pill_button(ui, &theme, "停止分发", false, Some(88.0)).clicked() {
                        self.stop_agent_distribution();
                    }
                } else if widgets::pill_button(ui, &theme, "启动分发", true, Some(88.0)).clicked() {
                    self.start_agent_distribution();
                }
            });
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                let running = self.agent.dist_server.is_some();
                let dot = if running {
                    theme.success
                } else {
                    theme.secondary
                };
                ui.label(egui::RichText::new("●").size(11.0).color(dot));
                let status = if running {
                    format!("运行中 · 请求 {}", self.agent.dist_requests)
                } else if self.agent.dist_requests > 0 {
                    format!("已停止 · 请求 {}", self.agent.dist_requests)
                } else {
                    "未启动".to_owned()
                };
                ui.label(
                    egui::RichText::new(status)
                        .size(10.5)
                        .color(theme.secondary),
                );
                if running {
                    ui.label(
                        egui::RichText::new(&self.agent.dist_url)
                            .size(10.5)
                            .color(theme.accent_soft),
                    );
                    if widgets::pill_button(ui, &theme, "复制地址", false, Some(80.0)).clicked() {
                        ui.output_mut(|output| output.copied_text = self.agent.dist_url.clone());
                        self.toast("分发地址已复制");
                    }
                }
                if self.agent.dist_aggregate {
                    ui.label(
                        egui::RichText::new("聚合模式：本地不可用时回退云端 API")
                            .size(10.0)
                            .color(theme.secondary),
                    );
                }
            });
        });

        ui.add_space(8.0);

        // ===== 对话区 =====
        card(ui, &theme, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new("对话")
                        .size(13.0)
                        .strong()
                        .color(theme.text),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let clear_label = if self.agent.generating {
                        "停止"
                    } else {
                        "清空"
                    };
                    if widgets::pill_button(ui, &theme, clear_label, false, Some(72.0)).clicked() {
                        if self.agent.generating {
                            self.agent.stop_flag.store(true, Ordering::Relaxed);
                            self.agent.status = "正在停止…".to_owned();
                        } else {
                            self.agent.messages.clear();
                            self.agent.stream_answer.clear();
                            self.agent.stream_thinking.clear();
                            self.agent.compare_results.clear();
                        }
                    }
                    ui.label(
                        egui::RichText::new(if self.agent.generating {
                            "生成中…"
                        } else {
                            "就绪"
                        })
                        .size(10.5)
                        .color(theme.secondary),
                    );
                });
            });
            ui.add_space(6.0);

            egui::ScrollArea::vertical()
                .id_salt("agent_chat_scroll")
                .max_height(430.0)
                .auto_shrink([false, false])
                .stick_to_bottom(true)
                .show(ui, |ui| {
                    if self.agent.messages.is_empty() && !self.agent.generating {
                        ui.label(
                            egui::RichText::new("还没有对话，选择模型后输入消息开始。")
                                .size(11.5)
                                .color(theme.secondary),
                        );
                    }
                    for (index, message) in self.agent.messages.iter().enumerate() {
                        let is_live_comparison_summary = !self.agent.compare_results.is_empty()
                            && index + 1 == self.agent.messages.len()
                            && message.role == "assistant"
                            && message.content.starts_with("多模型并行对比结果\n");
                        if is_live_comparison_summary {
                            continue;
                        }
                        chat_message(ui, &theme, &message.role, &message.content, &message.thinking);
                        ui.add_space(6.0);
                    }
                    if self.agent.generating
                        || !self.agent.stream_answer.is_empty()
                        || !self.agent.stream_thinking.is_empty()
                    {
                        chat_message(
                            ui,
                            &theme,
                            "assistant",
                            &self.agent.stream_answer,
                            &self.agent.stream_thinking,
                        );
                    }
                });

            if !self.agent.compare_results.is_empty() {
                ui.add_space(8.0);
                ui.label(
                    egui::RichText::new("并行回答")
                        .size(12.0)
                        .strong()
                        .color(theme.text),
                );
                ui.add_space(5.0);
                let results = self.agent.compare_results.clone();
                ui.horizontal_wrapped(|ui| {
                    for result in results {
                        Frame::none()
                            .fill(theme.chart_bg)
                            .stroke(egui::Stroke::new(1.0, theme.card_border))
                            .rounding(Rounding::same(9.0))
                            .inner_margin(Margin::same(10.0))
                            .show(ui, |ui| {
                                ui.set_width(330.0);
                                ui.horizontal(|ui| {
                                    ui.label(
                                        egui::RichText::new(&result.model)
                                            .size(11.0)
                                            .strong()
                                            .color(theme.text),
                                    );
                                    ui.label(
                                        egui::RichText::new(&result.status)
                                            .size(9.5)
                                            .color(if result.finished {
                                                theme.success
                                            } else {
                                                theme.accent_soft
                                            }),
                                    );
                                });
                                ui.separator();
                                egui::ScrollArea::vertical()
                                    .id_salt(("agent_compare", &result.model))
                                    .max_height(240.0)
                                    .show(ui, |ui| {
                                        if !result.thinking.is_empty() {
                                            egui::CollapsingHeader::new("思考过程")
                                                .default_open(false)
                                                .show(ui, |ui| {
                                                    ui.label(
                                                        egui::RichText::new(&result.thinking)
                                                            .size(10.5)
                                                            .color(theme.secondary),
                                                    );
                                                });
                                        }
                                        ui.label(
                                            egui::RichText::new(if result.answer.is_empty() {
                                                if result.finished {
                                                    "模型未返回内容"
                                                } else {
                                                    "等待模型响应…"
                                                }
                                            } else {
                                                result.answer.as_str()
                                            })
                                            .size(11.0)
                                            .color(theme.text),
                                        );
                                    });
                            });
                    }
                });
            }

            ui.add_space(6.0);
            ui.horizontal(|ui| {
                let send_width = 92.0;
                let input_width = (ui.available_width() - send_width - 8.0).max(200.0);
                ui.add_sized(
                    [input_width, 58.0],
                    egui::TextEdit::multiline(&mut self.agent.input)
                        .desired_rows(2)
                        .hint_text("输入消息，Ctrl+Enter 发送…"),
                );
                if self.agent.generating {
                    if widgets::pill_button(ui, &theme, "停止", false, Some(send_width)).clicked() {
                        self.agent.stop_flag.store(true, Ordering::Relaxed);
                        self.agent.status = "正在停止…".to_owned();
                    }
                } else if widgets::pill_button(ui, &theme, "发送", true, Some(send_width)).clicked()
                {
                    self.send_agent_message();
                }
            });
            if ui.input(|i| i.modifiers.ctrl && i.key_pressed(egui::Key::Enter)) {
                self.send_agent_message();
            }
        });

        self.agent_download_window(ui.ctx());
    }

    pub(crate) fn refresh_agent_runtime(&mut self) {
        if self.agent.runtime_busy {
            return;
        }
        self.agent.runtime_busy = true;
        self.agent.runtime_status = "读取中…".to_owned();
        self.agent.runtime_ok = None;
        agent::runtime_refresh(self.worker_tx.clone());
    }

    fn start_agent_distribution(&mut self) {
        if self.agent.dist_server.is_some() {
            return;
        }
        let port = match self.agent.dist_port.trim().parse::<u16>() {
            Ok(port) if port > 0 => port,
            _ => {
                self.toast("端口必须是 1-65535 之间的整数");
                return;
            }
        };
        let host = if self.agent.dist_host.trim().is_empty() {
            "0.0.0.0".to_owned()
        } else {
            self.agent.dist_host.trim().to_owned()
        };
        let current = self.agent.endpoint.trim().to_owned();
        let current_is_local = current.contains("127.0.0.1")
            || current.contains("localhost")
            || current.contains("0.0.0.0");
        let (backend, backend_key, cloud_backend, cloud_key) = if self.agent.dist_aggregate {
            if self.agent.cloud_endpoint.is_empty() {
                self.toast("聚合模式需要先连接一次云端 API，以保存地址和 Key");
                return;
            }
            let local = if current_is_local && !current.is_empty() {
                current
            } else {
                "http://127.0.0.1:1234/v1".to_owned()
            };
            let local_key = if current_is_local {
                self.agent.api_key.clone()
            } else {
                String::new()
            };
            (
                local,
                local_key,
                self.agent.cloud_endpoint.clone(),
                self.agent.cloud_key.clone(),
            )
        } else {
            if current.is_empty() {
                self.toast("请先连接本地模型或云端 API，再启动分发");
                return;
            }
            (current, self.agent.api_key.clone(), String::new(), String::new())
        };
        let client_key = self.agent.dist_key.trim().to_owned();
        match agent::start_distribution(
            self.worker_tx.clone(),
            host,
            port,
            self.agent.dist_aggregate,
            backend,
            backend_key,
            cloud_backend,
            cloud_key,
            client_key,
        ) {
            Ok(server) => {
                self.agent.dist_url = server.addr.clone();
                self.agent.dist_requests = 0;
                self.agent.dist_server = Some(server);
                self.agent.messages.push(agent::ChatMessage {
                    role: "system".to_owned(),
                    content: format!("服务分发已启动：{}", self.agent.dist_url),
                    thinking: String::new(),
                });
            }
            Err(message) => self.toast(message),
        }
    }

    fn stop_agent_distribution(&mut self) {
        if let Some(server) = self.agent.dist_server.take() {
            self.agent.dist_requests = server.requests();
            server.stop();
            self.agent.messages.push(agent::ChatMessage {
                role: "system".to_owned(),
                content: "服务分发已停止。".to_owned(),
                thinking: String::new(),
            });
        }
    }

    fn load_agent_runtime_model(&mut self) {
        let Some(model) = self
            .agent
            .runtime_models
            .get(self.agent.runtime_selected)
            .cloned()
        else {
            self.toast("请先刷新并选择一个模型");
            return;
        };
        if self.agent.runtime_busy {
            return;
        }
        self.agent.runtime_busy = true;
        self.agent.runtime_status = "加载中…".to_owned();
        self.agent.runtime_ok = None;
        agent::runtime_load(self.worker_tx.clone(), model);
    }

    fn start_agent_runtime_server(&mut self) {
        if self.agent.runtime_busy {
            return;
        }
        self.agent.runtime_busy = true;
        self.agent.runtime_status = "启动中…".to_owned();
        self.agent.runtime_ok = None;
        agent::runtime_server(self.worker_tx.clone());
    }

    fn import_agent_runtime_model(&mut self) {
        if self.agent.runtime_busy {
            return;
        }
        let Some(path) = agent::pick_gguf_file() else {
            return;
        };
        self.agent.runtime_busy = true;
        self.agent.runtime_status = "正在导入模型…".to_owned();
        self.agent.runtime_ok = None;
        agent::runtime_import(self.worker_tx.clone(), path);
    }

    fn open_agent_models_dir(&mut self) {
        if let Err(message) = agent::open_models_dir() {
            self.toast(message);
        }
    }

    fn agent_download_window(&mut self, ctx: &egui::Context) {
        if !self.agent.show_download {
            return;
        }
        let theme = self.theme.clone();
        let mut open = true;
        let mut close = false;
        let mut start = false;
        egui::Window::new("下载模型")
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .default_width(420.0)
            .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
            .frame(
                egui::Frame::window(&ctx.style())
                    .fill(theme.card_bg)
                    .rounding(egui::Rounding::same(12.0))
                    .inner_margin(egui::Margin::same(16.0)),
            )
            .show(ctx, |ui| {
                ui.label(
                    egui::RichText::new("模型标识（Hugging Face 仓库或 LM Studio 目录名）")
                        .size(11.0)
                        .color(theme.secondary),
                );
                ui.add_space(2.0);
                ui.add_sized(
                    [ui.available_width(), 30.0],
                    egui::TextEdit::singleline(&mut self.agent.download_input)
                        .hint_text("例如 lmstudio-community/Qwen2.5-7B-Instruct-GGUF"),
                );
                ui.add_space(4.0);
                ui.label(
                    egui::RichText::new("下载由 LM Studio CLI 执行，进度与结果显示在模型状态行。")
                        .size(10.0)
                        .color(theme.secondary),
                );
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    if widgets::pill_button(ui, &theme, "开始下载", true, Some(104.0)).clicked() {
                        start = true;
                    }
                    if widgets::pill_button(ui, &theme, "关闭", false, Some(88.0)).clicked() {
                        close = true;
                    }
                });
            });
        if start {
            let reference = self.agent.download_input.trim().to_owned();
            if reference.is_empty() {
                self.toast("请输入模型标识");
            } else if self.agent.runtime_busy {
                self.toast("任务进行中，请稍候");
            } else {
                self.agent.show_download = false;
                self.agent.runtime_busy = true;
                self.agent.runtime_status = "下载中…".to_owned();
                self.agent.runtime_ok = None;
                self.agent.runtime_detail = format!("正在下载：{}", reference);
                agent::runtime_download(self.worker_tx.clone(), reference);
            }
        } else if close || !open {
            self.agent.show_download = false;
        }
    }

    pub(crate) fn connect_agent(&mut self) {
        self.agent.api_key = agent::sanitize_key(&self.agent.api_key);
        let endpoint = self.agent.endpoint.trim().to_owned();
        let is_local = endpoint.contains("127.0.0.1")
            || endpoint.contains("localhost")
            || endpoint.contains("0.0.0.0");
        if !endpoint.is_empty() && !is_local {
            self.agent.cloud_endpoint = endpoint.clone();
            self.agent.cloud_key = self.agent.api_key.clone();
        }
        let config = self.agent.config();
        if config.endpoint.trim().is_empty() {
            self.toast("请先填写接口地址");
            return;
        }
        self.agent.status = "连接中…".to_owned();
        self.agent.connected = false;
        self.persist_agent();
        agent::refresh_models(self.worker_tx.clone(), config.endpoint, config.api_key);
    }

    pub(crate) fn send_agent_message(&mut self) {
        if self.agent.generating {
            return;
        }
        let content = self.agent.input.trim().to_owned();
        if content.is_empty() {
            return;
        }
        self.agent.api_key = agent::sanitize_key(&self.agent.api_key);
        let config = self.agent.config();
        let compare_models = self.agent.compare_models.clone();
        if self.agent.compare_mode && compare_models.len() < 2 {
            self.toast("并行对比至少需要选择 2 个模型");
            return;
        }
        if !self.agent.compare_mode && config.model.trim().is_empty() {
            self.toast("请先选择或填写模型名");
            return;
        }
        self.agent.input.clear();
        self.agent.messages.push(agent::ChatMessage {
            role: "user".to_owned(),
            content,
            thinking: String::new(),
        });
        self.agent.stream_answer.clear();
        self.agent.stream_thinking.clear();
        self.agent.generating = true;
        self.agent.status = if self.agent.compare_mode {
            format!("正在并行请求 {} 个模型…", compare_models.len())
        } else {
            "生成中…".to_owned()
        };
        self.agent.stop_flag.store(false, Ordering::Relaxed);
        let history = self.agent.messages.clone();
        if self.agent.compare_mode {
            self.agent.compare_results = compare_models
                .iter()
                .map(|model| agent::CompareResponse {
                    model: model.clone(),
                    status: "生成中".to_owned(),
                    ..agent::CompareResponse::default()
                })
                .collect();
            agent::start_comparison(
                self.worker_tx.clone(),
                config,
                compare_models,
                history,
                self.agent.stop_flag.clone(),
            );
        } else {
            self.agent.compare_results.clear();
            agent::start_chat(
                self.worker_tx.clone(),
                config,
                history,
                self.agent.stop_flag.clone(),
            );
        }
        self.persist_agent();
    }
}

fn chat_message(ui: &mut Ui, theme: &Theme, role: &str, content: &str, thinking: &str) {
    let is_user = role == "user";
    let fill = if is_user {
        theme.accent_light
    } else {
        theme.chart_bg
    };
    Frame::none()
        .fill(fill)
        .rounding(Rounding::same(10.0))
        .inner_margin(Margin::symmetric(12.0, 10.0))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(
                egui::RichText::new(if is_user { "我" } else { "助手" })
                    .size(10.0)
                    .color(theme.secondary),
            );
            if !thinking.is_empty() {
                ui.push_id(("thinking", content.len(), thinking.len()), |ui| {
                    egui::CollapsingHeader::new(
                        egui::RichText::new("思考过程")
                            .size(10.5)
                            .color(theme.secondary),
                    )
                    .default_open(false)
                    .show(ui, |ui| {
                        ui.label(
                            egui::RichText::new(thinking)
                                .size(11.0)
                                .color(theme.secondary),
                        );
                    });
                });
            }
            if content.is_empty() && thinking.is_empty() {
                ui.label(
                    egui::RichText::new("…")
                        .size(12.0)
                        .color(theme.secondary),
                );
            } else if !content.is_empty() {
                ui.label(egui::RichText::new(content).size(12.5).color(theme.text));
            }
        });
}
