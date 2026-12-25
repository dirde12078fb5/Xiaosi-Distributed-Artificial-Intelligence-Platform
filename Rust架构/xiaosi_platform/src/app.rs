use crate::agent::{self, AgentState};
use crate::backup::BackupState;
use crate::components::ComponentsState;
use crate::config::AppConfig;
use crate::connections::ConnectionsState;
use crate::devtools::DevtoolsState;
use crate::file_manager::FilesState;
use crate::i18n::{I18n, Lang};
use crate::monitor::{self, Snapshot};
use crate::nas::NasState;
use crate::netpro::{self, NetProState};
use crate::remote::RemoteState;
use crate::security::SecurityState;
use crate::services::{self, ServicesState};
use crate::startup::{self, StartupState};
use crate::theme::{self, Theme};
use crate::ui::widgets;
use egui::{Align2, Color32, Frame, Margin, Rounding, Sense, Stroke, Vec2};
use std::collections::VecDeque;
use std::sync::mpsc::{Receiver, Sender};
use std::time::{Duration, Instant};

pub const HISTORY_LEN: usize = 900;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Page {
    Hardware,
    Core,
    Agent,
    NetworkPro,
    Monitor,
    Processes,
    Services,
    Startup,
    Connections,
    History,
    Nas,
    Remote,
    Files,
    Backup,
    Security,
    Devtools,
    Components,
    Settings,
    About,
}

impl Page {
    pub const ALL: [Page; 19] = [
        Page::Processes,
        Page::Monitor,
        Page::Services,
        Page::Startup,
        Page::Connections,
        Page::History,
        Page::Components,
        Page::Settings,
        Page::About,
        Page::Hardware,
        Page::Core,
        Page::Agent,
        Page::NetworkPro,
        Page::Files,
        Page::Backup,
        Page::Security,
        Page::Devtools,
        Page::Remote,
        Page::Nas,
    ];

    pub fn index(self) -> usize {
        Page::ALL.iter().position(|p| *p == self).unwrap_or(0)
    }

    pub fn key(self) -> &'static str {
        match self {
            Page::Hardware => "tab_hardware",
            Page::Core => "tab_core",
            Page::Agent => "tab_agent",
            Page::NetworkPro => "tab_network_pro",
            Page::Monitor => "tab_monitor",
            Page::Processes => "tab_processes",
            Page::Services => "tab_services",
            Page::Startup => "tab_startup",
            Page::Connections => "tab_connections",
            Page::History => "tab_history",
            Page::Nas => "tab_nas",
            Page::Remote => "tab_remote",
            Page::Files => "tab_file_manager",
            Page::Backup => "tab_backup",
            Page::Security => "tab_security",
            Page::Devtools => "tab_devtools",
            Page::Components => "tab_components",
            Page::Settings => "tab_settings",
            Page::About => "tab_about",
        }
    }

    /// 折叠态下显示的图标字形，颜色与原版分类色一致。
    pub fn glyph(self) -> &'static str {
        match self {
            Page::Hardware => "硬",
            Page::Core => "核",
            Page::Agent => "智",
            Page::NetworkPro => "网",
            Page::Monitor => "性",
            Page::Processes => "进",
            Page::Services => "服",
            Page::Startup => "启",
            Page::Connections => "连",
            Page::History => "历",
            Page::Nas => "存",
            Page::Remote => "远",
            Page::Files => "文",
            Page::Backup => "备",
            Page::Security => "安",
            Page::Devtools => "开",
            Page::Components => "组",
            Page::Settings => "设",
            Page::About => "关",
        }
    }

    pub fn color(self) -> Color32 {
        match self {
            Page::Hardware => Color32::from_rgb(0x22, 0xd3, 0xee),
            Page::Core => Color32::from_rgb(0xfb, 0xbf, 0x24),
            Page::Agent => Color32::from_rgb(0xa7, 0x8b, 0xfa),
            Page::NetworkPro => Color32::from_rgb(0x4a, 0xde, 0x80),
            Page::Monitor => Color32::from_rgb(0xf4, 0x72, 0xb6),
            Page::Processes => Color32::from_rgb(0x60, 0xa5, 0xfa),
            Page::Services => Color32::from_rgb(0xfb, 0x92, 0x3c),
            Page::Startup => Color32::from_rgb(0x2d, 0xd4, 0xbf),
            Page::Connections => Color32::from_rgb(0xa3, 0xe6, 0x35),
            Page::History => Color32::from_rgb(0x94, 0xa3, 0xb8),
            Page::Nas => Color32::from_rgb(0x38, 0xbd, 0xf8),
            Page::Remote => Color32::from_rgb(0xc0, 0x84, 0xfc),
            Page::Files => Color32::from_rgb(0xfa, 0xcc, 0x15),
            Page::Backup => Color32::from_rgb(0xfb, 0x71, 0x85),
            Page::Security => Color32::from_rgb(0xf8, 0x71, 0x71),
            Page::Devtools => Color32::from_rgb(0x67, 0xe8, 0xf9),
            Page::Components => Color32::from_rgb(0x81, 0x8c, 0xf8),
            Page::Settings => Color32::from_rgb(0xcb, 0xd5, 0xe1),
            Page::About => Color32::from_rgb(0x7d, 0xd3, 0xfc),
        }
    }
}

pub struct History {
    pub cpu: VecDeque<f32>,
    pub mem: VecDeque<f32>,
    pub gpu: VecDeque<f32>,
    pub gpu_mem: VecDeque<f32>,
    pub gpu_temp: VecDeque<f32>,
    pub net: VecDeque<f32>,
    pub disk: VecDeque<f32>,
}

impl History {
    fn new() -> Self {
        Self {
            cpu: VecDeque::from(vec![0.0; HISTORY_LEN]),
            mem: VecDeque::from(vec![0.0; HISTORY_LEN]),
            gpu: VecDeque::from(vec![0.0; HISTORY_LEN]),
            gpu_mem: VecDeque::from(vec![0.0; HISTORY_LEN]),
            gpu_temp: VecDeque::from(vec![0.0; HISTORY_LEN]),
            net: VecDeque::from(vec![0.0; HISTORY_LEN]),
            disk: VecDeque::from(vec![0.0; HISTORY_LEN]),
        }
    }

    fn push(queue: &mut VecDeque<f32>, value: f32) {
        if queue.len() >= HISTORY_LEN {
            queue.pop_front();
        }
        queue.push_back(value);
    }

    pub fn ingest(&mut self, snapshot: &Snapshot) {
        Self::push(&mut self.cpu, snapshot.cpu_usage);
        Self::push(&mut self.mem, snapshot.mem_percent());
        Self::push(&mut self.gpu, snapshot.gpu.as_ref().map(|g| g.utilization).unwrap_or(0.0));
        Self::push(
            &mut self.gpu_mem,
            snapshot.gpu.as_ref().map(|g| g.mem_percent()).unwrap_or(0.0),
        );
        Self::push(
            &mut self.gpu_temp,
            snapshot.gpu.as_ref().map(|g| g.temp).unwrap_or(0.0),
        );
        Self::push(
            &mut self.net,
            ((snapshot.net_rx_rate + snapshot.net_tx_rate) / 1024.0) as f32,
        );
        Self::push(&mut self.disk, snapshot.disk_percent());
    }

    /// 首个采样到达时用当前值铺满整条曲线，避免启动阶段曲线缩在右侧。
    pub fn seed(&mut self, snapshot: &Snapshot) {
        let cpu = snapshot.cpu_usage;
        let mem = snapshot.mem_percent();
        let gpu = snapshot.gpu.as_ref().map(|g| g.utilization).unwrap_or(0.0);
        let gpu_mem = snapshot.gpu.as_ref().map(|g| g.mem_percent()).unwrap_or(0.0);
        let gpu_temp = snapshot.gpu.as_ref().map(|g| g.temp).unwrap_or(0.0);
        let net = ((snapshot.net_rx_rate + snapshot.net_tx_rate) / 1024.0) as f32;
        let disk = snapshot.disk_percent();
        self.cpu = VecDeque::from(vec![cpu; HISTORY_LEN]);
        self.mem = VecDeque::from(vec![mem; HISTORY_LEN]);
        self.gpu = VecDeque::from(vec![gpu; HISTORY_LEN]);
        self.gpu_mem = VecDeque::from(vec![gpu_mem; HISTORY_LEN]);
        self.gpu_temp = VecDeque::from(vec![gpu_temp; HISTORY_LEN]);
        self.net = VecDeque::from(vec![net; HISTORY_LEN]);
        self.disk = VecDeque::from(vec![disk; HISTORY_LEN]);
    }
}

pub(crate) enum WorkerMsg {
    Dialog { title: String, body: String },
    AgentDelta { thinking: bool, text: String },
    AgentDone,
    AgentError(String),
    AgentCompareDelta {
        model: String,
        thinking: bool,
        text: String,
    },
    AgentCompareFinished {
        model: String,
        error: Option<String>,
    },
    AgentModels(Vec<String>),
    AgentRuntimeModels {
        models: Vec<crate::agent::RuntimeModel>,
        message: String,
    },
    AgentRuntimeDone {
        status: String,
        detail: String,
        ok: bool,
        reload: bool,
    },
    AgentRuntimeReady {
        status: String,
        detail: String,
    },
    AgentDistCount(usize),
    AgentDistError(String),
    PublicIp(String),
    NetProLog(String),
    Services(Vec<services::ServiceRow>),
    ServiceActionDone(String),
    StartupItems(Vec<startup::StartupRow>),
    NasAccess(crate::nas::AccessEvent),
    RemoteServers(Vec<crate::remote::RemoteServer>),
    RemoteOutput(String),
    BackupLog(String),
    BackupDone,
    SecurityScan(String),
    SecurityPorts(crate::security::PortScanResult),
}

pub struct XiaosiApp {
    pub(crate) cfg: AppConfig,
    pub(crate) i18n: I18n,
    pub(crate) theme: Theme,
    pub(crate) page: Page,
    pub(crate) snapshot: Snapshot,
    pub(crate) history: History,
    rx: Receiver<Snapshot>,
    pub(crate) show_theme_window: bool,
    pub(crate) proc_filter: String,
    pub(crate) selected_device: usize,
    pub(crate) system_light: bool,
    pub(crate) show_gpu_window: bool,
    pub(crate) info_dialog: Option<(String, String)>,
    pub(crate) status_message: Option<(String, Instant)>,
    pub(crate) worker_tx: Sender<WorkerMsg>,
    worker_rx: Receiver<WorkerMsg>,
    pub(crate) agent: AgentState,
    pub(crate) netpro: NetProState,
    pub(crate) services: ServicesState,
    pub(crate) startup: StartupState,
    pub(crate) connections: ConnectionsState,
    pub(crate) nas: NasState,
    pub(crate) remote: RemoteState,
    pub(crate) files: FilesState,
    pub(crate) backup: BackupState,
    pub(crate) security: SecurityState,
    pub(crate) devtools: DevtoolsState,
    pub(crate) components: ComponentsState,
    pub(crate) render_info: String,
    pub(crate) selected_pid: Option<u32>,
    pub(crate) proc_sort: u8,
    pub(crate) proc_grid: bool,
    pub(crate) show_side_panel: bool,
    pub(crate) icon_cache:
        std::collections::HashMap<String, Option<egui::TextureHandle>>,
    focus_search: bool,
    window_clamped: bool,
    history_seeded: bool,
}

impl XiaosiApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let cfg = AppConfig::load();
        let system_light = detect_system_light();
        let theme = theme::build(&cfg.theme, system_light);
        Self::setup_fonts(&cc.egui_ctx);
        let rx = monitor::spawn_sampler();
        let (worker_tx, worker_rx) = std::sync::mpsc::channel();
        let i18n = I18n::new(&cfg.language);
        let agent = AgentState::from_config(
            cfg.agent_preset,
            &cfg.agent_endpoint,
            &cfg.agent_api_key,
            &cfg.agent_model,
            &cfg.agent_profile,
            cfg.agent_compare_mode,
            &cfg.agent_compare_models,
        );
        let mut netpro = NetProState::default();
        netpro.local_ips = netpro::collect_local_ips();
        if let Some(first) = netpro.local_ips.first().cloned() {
            netpro.intranet_ip = first.clone();
            netpro.extranet_ip = first;
        }
        let app = Self {
            cfg,
            i18n,
            theme,
            page: Page::Processes,
            snapshot: Snapshot::default(),
            history: History::new(),
            rx,
            show_theme_window: false,
            proc_filter: String::new(),
            selected_device: 0,
            system_light,
            show_gpu_window: false,
            info_dialog: None,
            status_message: None,
            worker_tx,
            worker_rx,
            agent,
            netpro,
            services: ServicesState::default(),
            startup: StartupState::default(),
            connections: ConnectionsState::default(),
            nas: NasState::default(),
            remote: {
                let mut state = RemoteState::default();
                state.servers = crate::remote::load_servers();
                state.loaded_once = true;
                state
            },
            window_clamped: false,
            history_seeded: false,
            files: FilesState::new(),
            backup: BackupState::new(),
            security: SecurityState::new(),
            devtools: DevtoolsState::default(),
            components: ComponentsState::default(),
            render_info: probe_renderer(cc),
            selected_pid: None,
            proc_sort: 0,
            proc_grid: false,
            show_side_panel: true,
            icon_cache: std::collections::HashMap::new(),
            focus_search: false,
        };
        app.apply_style(&cc.egui_ctx);
        apply_round_corners();
        app
    }

    fn setup_fonts(ctx: &egui::Context) {
        let mut fonts = egui::FontDefinitions::default();
        // 拉丁字形优先使用 Segoe UI，贴近原版观感
        if let Ok(bytes) = std::fs::read("C:/Windows/Fonts/segoeui.ttf") {
            fonts
                .font_data
                .insert("ui".to_owned(), egui::FontData::from_owned(bytes));
            for family in [egui::FontFamily::Proportional, egui::FontFamily::Monospace] {
                fonts
                    .families
                    .entry(family)
                    .or_default()
                    .insert(0, "ui".to_owned());
            }
        }
        for path in ["C:/Windows/Fonts/simhei.ttf", "C:/Windows/Fonts/Deng.ttf"] {
            if let Ok(bytes) = std::fs::read(path) {
                fonts
                    .font_data
                    .insert("cjk".to_owned(), egui::FontData::from_owned(bytes));
                for family in [egui::FontFamily::Proportional, egui::FontFamily::Monospace] {
                    let list = fonts.families.entry(family).or_default();
                    let index = if list.is_empty() { 0 } else { 1 };
                    list.insert(index, "cjk".to_owned());
                }
                break;
            }
        }
        ctx.set_fonts(fonts);
    }

    pub(crate) fn set_theme(&mut self, id: &str, ctx: &egui::Context) {
        self.cfg.theme = id.to_owned();
        self.theme = theme::build(id, self.system_light);
        self.cfg.save();
        self.apply_style(ctx);
    }

    pub(crate) fn apply_style(&self, ctx: &egui::Context) {
        let mut visuals = if self.theme.dark {
            egui::Visuals::dark()
        } else {
            egui::Visuals::light()
        };
        visuals.panel_fill = self.theme.bg;
        visuals.window_fill = self.theme.card_bg;
        visuals.extreme_bg_color = self.theme.input_bg;
        visuals.faint_bg_color = self.theme.hover_bg;
        visuals.override_text_color = Some(self.theme.text);
        visuals.selection.bg_fill = self.theme.accent;
        visuals.selection.stroke = Stroke::new(1.0, self.theme.accent_fg);
        visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, self.theme.border);
        visuals.widgets.inactive.bg_fill = self.theme.input_bg;
        visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, self.theme.text);
        visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, self.theme.border);
        visuals.widgets.noninteractive.rounding = Rounding::same(8.0);
        visuals.widgets.inactive.rounding = Rounding::same(8.0);
        visuals.widgets.hovered.rounding = Rounding::same(8.0);
        visuals.widgets.active.rounding = Rounding::same(8.0);
        visuals.widgets.hovered.bg_fill = self.theme.hover_bg;
        visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, self.theme.accent_soft);
        visuals.widgets.active.bg_fill = self.theme.active_bg;
        visuals.widgets.active.bg_stroke = Stroke::new(1.0, self.theme.accent);
        visuals.window_stroke = Stroke::new(1.0, self.theme.card_border);
        visuals.window_rounding = Rounding::same(12.0);
        let mut style = (*ctx.style()).clone();
        style.visuals = visuals;
        style.spacing.item_spacing = egui::vec2(8.0, 8.0);
        style.spacing.button_padding = egui::vec2(12.0, 8.0);
        ctx.set_style(style);
    }

    fn title_bar(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let theme = self.theme.clone();
        let full = ui.max_rect();
        let drag = ui.interact(full, ui.id().with("titlebar_drag"), Sense::click_and_drag());
        if drag.drag_started() {
            ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
        }
        if drag.double_clicked() {
            let maximized = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
            ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(!maximized));
        }
        if ctx.input(|i| i.modifiers.command && i.key_pressed(egui::Key::F)) {
            self.focus_search = true;
        }
        let hint = self.i18n.t("search_process");
        let mut toast: Option<&'static str> = None;

        ui.horizontal_centered(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            widgets::argus_logo(ui, &theme, 18.0);
            ui.add_space(4.0);
            ui.label(
                egui::RichText::new("Argus")
                    .size(12.5)
                    .strong()
                    .color(theme.text),
            );
            let mode_label = match theme.id.as_str() {
                "dark-holiday" => Some(self.i18n.t("holiday_mode")),
                "dark-anime" => Some(self.i18n.t("anime_mode")),
                _ => None,
            };
            if let Some(label) = mode_label {
                ui.add_space(6.0);
                let _ = widgets::pill_small(ui, &theme, label, true);
            }

            let buttons_width = 4.0 * 28.0 + 12.0;
            let search_width =
                396.0f32.min((ui.available_width() - buttons_width - 40.0).max(200.0));
            let spare = (ui.available_width() - buttons_width - search_width).max(0.0);
            ui.add_space(spare / 2.0);
            let search =
                widgets::search_field(ui, &theme, &mut self.proc_filter, search_width, hint);
            if self.focus_search {
                search.request_focus();
                self.focus_search = false;
            }
            ui.add_space((spare / 2.0).max(4.0));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if widgets::icon_button(ui, &theme, widgets::Icon::Close, 28.0, false, true)
                    .clicked()
                {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
                let maximized = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
                let icon = if maximized {
                    widgets::Icon::Restore
                } else {
                    widgets::Icon::Maximize
                };
                if widgets::icon_button(ui, &theme, icon, 28.0, false, false).clicked() {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(!maximized));
                }
                if widgets::icon_button(ui, &theme, widgets::Icon::Minimize, 28.0, false, false)
                    .clicked()
                {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
                }
                if widgets::icon_button(ui, &theme, widgets::Icon::Download, 28.0, false, false)
                    .clicked()
                {
                    toast = Some("当前已是最新版本");
                }
            });
        });
        if let Some(text) = toast {
            self.toast(text);
        }
    }

    fn tab_bar(&mut self, ui: &mut egui::Ui) {
        let theme = self.theme.clone();
        let mut labels: Vec<(String, Page)> = Vec::with_capacity(Page::ALL.len());
        for page in Page::ALL {
            labels.push((self.i18n.t(page.key()).to_owned(), page));
        }
        let mut clicked: Option<Page> = None;
        let mut toast: Option<&'static str> = None;
        ui.horizontal_centered(|ui| {
            ui.spacing_mut().item_spacing.x = 1.0;
            for (label, page) in &labels {
                if widgets::top_tab(ui, &theme, label.as_str(), self.page == *page).clicked() {
                    clicked = Some(*page);
                }
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 3.0;
                if widgets::icon_button(ui, &theme, widgets::Icon::Refresh, 26.0, false, false)
                    .clicked()
                {
                    toast = Some("已刷新");
                }
                if widgets::icon_button(
                    ui,
                    &theme,
                    widgets::Icon::Split,
                    26.0,
                    self.show_side_panel,
                    false,
                )
                .clicked()
                {
                    self.show_side_panel = !self.show_side_panel;
                }
                if widgets::icon_button(ui, &theme, widgets::Icon::Hide, 26.0, false, false)
                    .clicked()
                {
                    toast = Some("隐私模式：界面数据仅保存在本机");
                }
                if widgets::icon_button(ui, &theme, widgets::Icon::List, 26.0, !self.proc_grid, false)
                    .clicked()
                {
                    self.proc_grid = false;
                }
                if widgets::icon_button(ui, &theme, widgets::Icon::Grid, 26.0, self.proc_grid, false)
                    .clicked()
                {
                    self.proc_grid = true;
                }
            });
        });
        if let Some(page) = clicked {
            self.page = page;
        }
        if let Some(text) = toast {
            self.toast(text);
        }
    }

    fn metric_cards(&mut self, ui: &mut egui::Ui) {
        let theme = self.theme.clone();
        let snap = self.snapshot.clone();
        let net_total = ((snap.net_rx_rate + snap.net_tx_rate) / 1024.0) as f32;
        let net_max = self.history.net.iter().cloned().fold(16.0f32, f32::max) * 1.3;
        let sample = |queue: &VecDeque<f32>| -> Vec<f32> {
            queue.iter().rev().take(150).rev().cloned().collect()
        };
        let disk_total: u64 = snap.disks.iter().map(|disk| disk.total).sum();
        let disk_free: u64 = snap.disks.iter().map(|disk| disk.available).sum();
        let mut specs: Vec<widgets::MetricSpec> = vec![
            widgets::MetricSpec {
                label: self.i18n.t("cpu"),
                color: theme.chart_cpu,
                value: format!("{:.0}", snap.cpu_usage),
                unit: "%".to_owned(),
                detail: format!(
                    "{:.2} GHz · {} 核",
                    snap.cpu_freq as f32 / 1000.0,
                    snap.core_usage.len()
                ),
                max_label: "100%".to_owned(),
                data: sample(&self.history.cpu),
                max_value: 100.0,
                wave: true,
                fill: true,
                progress: None,
            },
            widgets::MetricSpec {
                label: self.i18n.t("ram"),
                color: theme.chart_mem,
                value: format!("{:.1}", snap.mem_used as f64 / 1024.0 / 1024.0 / 1024.0),
                unit: format!("/{:.1} GB", snap.mem_total as f64 / 1024.0 / 1024.0 / 1024.0),
                detail: format!("{:.0}%", snap.mem_percent()),
                max_label: format!("{:.1} GB", snap.mem_total as f64 / 1024.0 / 1024.0 / 1024.0),
                data: Vec::new(),
                max_value: 100.0,
                wave: false,
                fill: false,
                progress: Some(snap.mem_percent() / 100.0),
            },
            widgets::MetricSpec {
                label: self.i18n.t("disk"),
                color: theme.chart_disk,
                value: format!("{:.0}", snap.disk_percent()),
                unit: "%".to_owned(),
                detail: format!("{} 可用", monitor::fmt_bytes(disk_free)),
                max_label: "容量".to_owned(),
                data: sample(&self.history.disk),
                max_value: 100.0,
                wave: true,
                fill: false,
                progress: None,
            },
            widgets::MetricSpec {
                label: self.i18n.t("net"),
                color: theme.chart_net,
                value: format!("{:.0}", net_total),
                unit: "KB/s".to_owned(),
                detail: format!(
                    "↓{} ↑{}",
                    monitor::fmt_rate(snap.net_rx_rate),
                    monitor::fmt_rate(snap.net_tx_rate)
                ),
                max_label: format!("{:.0} KB/s", net_max),
                data: sample(&self.history.net),
                max_value: net_max,
                wave: true,
                fill: true,
                progress: None,
            },
        ];
        let gpu_spec = if let Some(gpu) = &snap.gpu {
            widgets::MetricSpec {
                label: self.i18n.t("gpu"),
                color: theme.chart_gpu,
                value: format!("{:.0}", gpu.utilization),
                unit: "%".to_owned(),
                detail: format!("{:.2} W", gpu.power),
                max_label: "100%".to_owned(),
                data: sample(&self.history.gpu),
                max_value: 100.0,
                wave: true,
                fill: false,
                progress: None,
            }
        } else {
            widgets::MetricSpec {
                label: self.i18n.t("gpu"),
                color: theme.chart_gpu,
                value: "--".to_owned(),
                unit: String::new(),
                detail: "未检测到显卡".to_owned(),
                max_label: String::new(),
                data: Vec::new(),
                max_value: 100.0,
                wave: false,
                fill: false,
                progress: None,
            }
        };
        specs.push(gpu_spec);

        let gap = 6.0;
        let count = specs.len() as f32;
        let width = ((ui.available_width() - gap * (count - 1.0)) / count).max(110.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            for spec in &specs {
                ui.allocate_ui(egui::vec2(width, 126.0), |ui| {
                    ui.set_width(width);
                    widgets::metric_card(ui, &theme, spec);
                });
            }
        });
    }

    fn status_bar(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let theme = self.theme.clone();
        let processes = self.snapshot.processes.len().to_string();
        let memory = monitor::fmt_bytes(self.snapshot.mem_used);
        let uptime = monitor::fmt_duration(self.snapshot.uptime);
        let fps = (1.0 / ctx.input(|i| i.stable_dt).max(0.001)).round() as u32;

        ui.horizontal_centered(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            widgets::status_chip(ui, &theme, "v12.0");
            status_pair(ui, &theme, "进程", &processes);
            status_pair(ui, &theme, "内存", &memory);
            status_pair(ui, &theme, "已运行", &uptime);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                let (rect, resp) = ui.allocate_exact_size(egui::vec2(20.0, 20.0), Sense::click());
                if resp.hovered() {
                    ui.painter().circle_filled(
                        rect.center(),
                        10.0,
                        widgets::alpha(theme.accent, 24),
                    );
                }
                ui.painter()
                    .circle_stroke(rect.center(), 8.5, Stroke::new(1.1, theme.accent));
                widgets::draw_icon(
                    ui.painter(),
                    rect.shrink(6.5),
                    widgets::Icon::Power,
                    theme.accent,
                    1.0,
                );
                if resp.clicked() {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
                let (fps_rect, _) =
                    ui.allocate_exact_size(egui::vec2(24.0, 15.0), Sense::hover());
                ui.painter()
                    .rect_filled(fps_rect, Rounding::same(3.0), theme.input_bg);
                ui.painter().text(
                    fps_rect.center(),
                    Align2::CENTER_CENTER,
                    format!("{:02}", fps.min(99)),
                    egui::FontId::monospace(8.5),
                    theme.secondary,
                );
                if widgets::status_chip(ui, &theme, "● 每 1 秒刷新").clicked() {
                    self.toast("刷新间隔固定为 1 秒");
                }
            });
        });
    }

    /// 无系统边框窗口：在八条边/角放置透明拖拽区，触发系统级缩放。
    fn resize_handles(&self, ctx: &egui::Context) {
        use egui::ResizeDirection;
        let rect = ctx.screen_rect();
        let edge = 5.0;
        let corner = 8.0;
        let handles: [(ResizeDirection, egui::Rect); 8] = [
            (
                ResizeDirection::North,
                egui::Rect::from_min_max(
                    egui::pos2(rect.left() + corner, rect.top()),
                    egui::pos2(rect.right() - corner, rect.top() + edge),
                ),
            ),
            (
                ResizeDirection::South,
                egui::Rect::from_min_max(
                    egui::pos2(rect.left() + corner, rect.bottom() - edge),
                    egui::pos2(rect.right() - corner, rect.bottom()),
                ),
            ),
            (
                ResizeDirection::West,
                egui::Rect::from_min_max(
                    egui::pos2(rect.left(), rect.top() + corner),
                    egui::pos2(rect.left() + edge, rect.bottom() - corner),
                ),
            ),
            (
                ResizeDirection::East,
                egui::Rect::from_min_max(
                    egui::pos2(rect.right() - edge, rect.top() + corner),
                    egui::pos2(rect.right(), rect.bottom() - corner),
                ),
            ),
            (
                ResizeDirection::NorthWest,
                egui::Rect::from_min_size(rect.min, egui::vec2(corner, corner)),
            ),
            (
                ResizeDirection::NorthEast,
                egui::Rect::from_min_size(
                    egui::pos2(rect.right() - corner, rect.top()),
                    egui::vec2(corner, corner),
                ),
            ),
            (
                ResizeDirection::SouthWest,
                egui::Rect::from_min_size(
                    egui::pos2(rect.left(), rect.bottom() - corner),
                    egui::vec2(corner, corner),
                ),
            ),
            (
                ResizeDirection::SouthEast,
                egui::Rect::from_min_size(
                    egui::pos2(rect.right() - corner, rect.bottom() - corner),
                    egui::vec2(corner, corner),
                ),
            ),
        ];
        for (index, (direction, area)) in handles.iter().enumerate() {
            egui::Area::new(egui::Id::new(("resize_handle", index)))
                .order(egui::Order::Foreground)
                .fixed_pos(area.min)
                .show(ctx, |ui| {
                    ui.set_min_size(area.size());
                    let response = ui.allocate_rect(*area, Sense::drag());
                    if response.drag_started() {
                        ctx.send_viewport_cmd(egui::ViewportCommand::BeginResize(*direction));
                    }
                });
        }
    }

    fn theme_window(&mut self, ctx: &egui::Context) {
        if !self.show_theme_window {
            return;
        }
        let zh = self.i18n.lang == Lang::Zh;
        let theme = self.theme.clone();
        let mut open = true;
        let mut chosen: Option<String> = None;
        let mut language: Option<Lang> = None;

        egui::Window::new(if zh { "外观" } else { "Appearance" })
            .open(&mut open)
            .collapsible(false)
            .resizable(true)
            .default_width(460.0)
            .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
            .frame(
                Frame::window(&ctx.style())
                    .fill(theme.card_bg)
                    .rounding(Rounding::same(12.0))
                    .inner_margin(Margin::same(16.0)),
            )
            .show(ctx, |ui| {
                ui.label(
                    egui::RichText::new(if zh { "主题变体" } else { "Theme variants" })
                        .size(13.0)
                        .strong()
                        .color(theme.text),
                );
                ui.add_space(4.0);
                ui.horizontal_wrapped(|ui| {
                    for (id, cn, en) in theme::VARIANTS {
                        let selected = self.cfg.theme == *id;
                        if widgets::pill_small(ui, &theme, if zh { cn } else { en }, selected)
                            .clicked()
                        {
                            chosen = Some((*id).to_owned());
                        }
                    }
                });
                ui.add_space(10.0);
                ui.label(
                    egui::RichText::new(if zh { "语言" } else { "Language" })
                        .size(13.0)
                        .strong()
                        .color(theme.text),
                );
                ui.horizontal(|ui| {
                    if widgets::pill_small(ui, &theme, "简体中文", self.i18n.lang == Lang::Zh)
                        .clicked()
                    {
                        language = Some(Lang::Zh);
                    }
                    if widgets::pill_small(ui, &theme, "English", self.i18n.lang == Lang::En)
                        .clicked()
                    {
                        language = Some(Lang::En);
                    }
                });
            });
        self.show_theme_window = open;
        if let Some(id) = chosen {
            self.set_theme(&id, ctx);
        }
        if let Some(lang) = language {
            self.i18n.set(lang);
            self.cfg.language = lang.code().to_owned();
            self.cfg.save();
        }
    }
}

impl eframe::App for XiaosiApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // 启动时按显示器尺寸收敛窗口，避免小屏幕下底部控件落到屏外
        if !self.window_clamped {
            if let Some(size) = ctx.input(|i| i.viewport().monitor_size) {
                self.window_clamped = true;
                let width = size.x.min(1360.0).max(900.0);
                let height = (size.y - 70.0).min(860.0).max(560.0);
                if width < 1360.0 || height < 860.0 {
                    ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(
                        width, height,
                    )));
                }
            }
        }
        while let Ok(snapshot) = self.rx.try_recv() {
            if !self.history_seeded {
                self.history.seed(&snapshot);
                self.history_seeded = true;
            }
            self.history.ingest(&snapshot);
            self.snapshot = snapshot;
            if self.page == Page::Connections {
                // 进程名映射随快照更新，立即刷新连接列表避免显示为 PID
                self.connections.last_refresh = None;
            }
        }
        while let Ok(message) = self.worker_rx.try_recv() {
            match message {
                WorkerMsg::Dialog { title, body } => {
                    self.info_dialog = Some((title, body));
                }
                WorkerMsg::AgentDelta { thinking, text } => {
                    if thinking {
                        self.agent.stream_thinking.push_str(&text);
                    } else {
                        self.agent.stream_answer.push_str(&text);
                    }
                }
                WorkerMsg::AgentCompareDelta {
                    model,
                    thinking,
                    text,
                } => {
                    if let Some(result) = self
                        .agent
                        .compare_results
                        .iter_mut()
                        .find(|result| result.model == model)
                    {
                        if thinking {
                            result.thinking.push_str(&text);
                        } else {
                            result.answer.push_str(&text);
                        }
                    }
                }
                WorkerMsg::AgentCompareFinished { model, error } => {
                    if let Some(result) = self
                        .agent
                        .compare_results
                        .iter_mut()
                        .find(|result| result.model == model)
                    {
                        result.finished = true;
                        result.status = error
                            .map(|message| format!("失败：{}", message))
                            .unwrap_or_else(|| "完成".to_owned());
                    }
                    let all_finished = !self.agent.compare_results.is_empty()
                        && self
                            .agent
                            .compare_results
                            .iter()
                            .all(|result| result.finished);
                    if all_finished {
                        let stopped = self
                            .agent
                            .stop_flag
                            .load(std::sync::atomic::Ordering::Relaxed);
                        let combined = self
                            .agent
                            .compare_results
                            .iter()
                            .filter(|result| !result.answer.trim().is_empty())
                            .map(|result| format!("【{}】\n{}", result.model, result.answer))
                            .collect::<Vec<_>>()
                            .join("\n\n");
                        if !combined.is_empty() {
                            self.agent.messages.push(agent::ChatMessage {
                                role: "assistant".to_owned(),
                                content: format!("多模型并行对比结果\n{}", combined),
                                thinking: String::new(),
                            });
                        }
                        self.agent.generating = false;
                        self.agent.status = if stopped {
                            "已停止".to_owned()
                        } else {
                            "对比完成".to_owned()
                        };
                        self.agent
                            .stop_flag
                            .store(false, std::sync::atomic::Ordering::Relaxed);
                    }
                }
                WorkerMsg::AgentDone => {
                    let answer = std::mem::take(&mut self.agent.stream_answer);
                    let thinking = std::mem::take(&mut self.agent.stream_thinking);
                    if !answer.trim().is_empty() || !thinking.trim().is_empty() {
                        self.agent.messages.push(agent::ChatMessage {
                            role: "assistant".to_owned(),
                            content: answer,
                            thinking,
                        });
                    }
                    self.agent.generating = false;
                    self.agent.status = "就绪".to_owned();
                    self.agent
                        .stop_flag
                        .store(false, std::sync::atomic::Ordering::Relaxed);
                }
                WorkerMsg::AgentError(message) => {
                    self.agent.generating = false;
                    self.agent.status = "错误".to_owned();
                    self.toast(message);
                }
                WorkerMsg::AgentModels(models) => {
                    self.agent.connected = true;
                    self.agent.status = format!("已连接 · {} 个模型", models.len());
                    if self.agent.model.trim().is_empty() {
                        if let Some(first) = models.first() {
                            self.agent.model = first.clone();
                        }
                    }
                    self.agent
                        .compare_models
                        .retain(|selected| models.contains(selected));
                    if self.agent.compare_models.is_empty() && !self.agent.model.trim().is_empty() {
                        if models.contains(&self.agent.model) {
                            self.agent.compare_models.push(self.agent.model.clone());
                        } else if let Some(first) = models.first() {
                            self.agent.compare_models.push(first.clone());
                        }
                    }
                    self.agent.models = models;
                    self.persist_agent();
                }
                WorkerMsg::AgentRuntimeModels { models, message } => {
                    self.agent.runtime_busy = false;
                    self.agent.runtime_status = if models.is_empty() {
                        "无模型".to_owned()
                    } else {
                        format!("{} 个", models.len())
                    };
                    self.agent.runtime_ok = Some(!models.is_empty());
                    self.agent.runtime_detail = if models.is_empty() {
                        format!("{}；未发现 GGUF 模型，可点击“导入”或打开模型目录添加", message)
                    } else {
                        format!("{}；加载后模型驻留显存，可同时用于对话与服务分发", message)
                    };
                    self.agent.runtime_models = models;
                    if self.agent.runtime_selected >= self.agent.runtime_models.len() {
                        self.agent.runtime_selected = 0;
                    }
                }
                WorkerMsg::AgentRuntimeDone {
                    status,
                    detail,
                    ok,
                    reload,
                } => {
                    self.agent.runtime_busy = false;
                    self.agent.runtime_status = status;
                    self.agent.runtime_detail = detail;
                    self.agent.runtime_ok = Some(ok);
                    if reload {
                        self.refresh_agent_runtime();
                    }
                }
                WorkerMsg::AgentRuntimeReady { status, detail } => {
                    self.agent.runtime_busy = false;
                    self.agent.runtime_status = status;
                    self.agent.runtime_detail = detail;
                    self.agent.runtime_ok = Some(true);
                    self.agent.endpoint = "http://127.0.0.1:1234/v1".to_owned();
                    self.connect_agent();
                }
                WorkerMsg::AgentDistCount(count) => {
                    self.agent.dist_requests = count;
                }
                WorkerMsg::AgentDistError(message) => {
                    self.agent.messages.push(agent::ChatMessage {
                        role: "system".to_owned(),
                        content: format!("分发请求失败：{}", message),
                        thinking: String::new(),
                    });
                }
                WorkerMsg::PublicIp(ip) => {
                    self.netpro.public_ip = ip;
                    self.netpro.public_ip_loading = false;
                }
                WorkerMsg::NetProLog(line) => {
                    self.netpro.log(line);
                }
                WorkerMsg::Services(rows) => {
                    self.services.rows = rows;
                    self.services.loading = false;
                }
                WorkerMsg::ServiceActionDone(message) => {
                    let success = message.contains("成功");
                    self.toast(message);
                    if success {
                        self.services.loading = true;
                        services::refresh_services(self.worker_tx.clone());
                    }
                }
                WorkerMsg::StartupItems(rows) => {
                    self.startup.rows = rows;
                    self.startup.loading = false;
                    self.startup.selected = None;
                }
                WorkerMsg::NasAccess(event) => {
                    self.nas.records.push_back(event);
                    while self.nas.records.len() > 500 {
                        self.nas.records.pop_front();
                    }
                }
                WorkerMsg::RemoteServers(servers) => {
                    self.remote.servers = servers;
                    self.remote.checking = false;
                }
                WorkerMsg::RemoteOutput(line) => {
                    self.remote.output.push(line);
                    while self.remote.output.len() > 600 {
                        self.remote.output.remove(0);
                    }
                }
                WorkerMsg::BackupLog(line) => {
                    self.backup.push_log(line);
                }
                WorkerMsg::BackupDone => {
                    self.backup.busy = false;
                }
                WorkerMsg::SecurityScan(code) => {
                    self.security.finish_scan(&code);
                }
                WorkerMsg::SecurityPorts(result) => {
                    self.security.apply_ports(result);
                }
            }
        }
        self.apply_style(ctx);
        ctx.request_repaint_after(Duration::from_millis(33));

        let theme = self.theme.clone();
        egui::TopBottomPanel::top("titlebar")
            .exact_height(36.0)
            .frame(
                Frame::none()
                    .fill(theme.sidebar_bg)
                    .inner_margin(Margin::symmetric(8.0, 0.0)),
            )
            .show(ctx, |ui| {
                self.title_bar(ui, ctx);
            });
        egui::TopBottomPanel::top("tabbar")
            .exact_height(30.0)
            .frame(
                Frame::none()
                    .fill(theme.sidebar_bg)
                    .inner_margin(Margin::symmetric(6.0, 0.0)),
            )
            .show(ctx, |ui| {
                self.tab_bar(ui);
                let rect = ui.max_rect();
                ui.painter().line_segment(
                    [rect.left_bottom(), rect.right_bottom()],
                    Stroke::new(1.0, theme.separator),
                );
            });
        egui::TopBottomPanel::bottom("statusbar")
            .exact_height(26.0)
            .frame(
                Frame::none()
                    .fill(theme.sidebar_bg)
                    .inner_margin(Margin::symmetric(10.0, 0.0)),
            )
            .show(ctx, |ui| {
                self.status_bar(ui, ctx);
            });

        egui::CentralPanel::default()
            .frame(
                Frame::none()
                    .fill(theme.bg)
                    .inner_margin(Margin {
                        left: 10.0,
                        right: 10.0,
                        top: 8.0,
                        bottom: 0.0,
                    }),
            )
            .show(ctx, |ui| {
                self.metric_cards(ui);
                // 原版在指标卡与内容之间有一条通栏 #202020 窄分隔带
                let (band, _) = ui.allocate_exact_size(
                    egui::vec2(ui.available_width(), 10.0),
                    Sense::hover(),
                );
                let band = egui::Rect::from_min_max(
                    egui::pos2(band.left() - 10.0, band.top()),
                    egui::pos2(band.right() + 10.0, band.bottom()),
                );
                ui.painter().rect_filled(band, Rounding::ZERO, theme.sidebar_bg);
                ui.painter().line_segment(
                    [band.left_top(), band.right_top()],
                    Stroke::new(1.0, theme.card_border),
                );
                ui.painter().line_segment(
                    [band.left_bottom(), band.right_bottom()],
                    Stroke::new(1.0, theme.card_border),
                );
                let page = self.page;
                if page == Page::Processes {
                    self.page_processes(ui);
                } else {
                    egui::ScrollArea::vertical()
                        .id_salt(("page_scroll", page.index()))
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            match page {
                                Page::Hardware => self.page_hardware(ui),
                                Page::Core => self.page_core(ui),
                                Page::Agent => self.page_agent(ui),
                                Page::NetworkPro => self.page_network_pro(ui),
                                Page::Services => self.page_services(ui),
                                Page::Startup => self.page_startup(ui),
                                Page::Connections => self.page_connections(ui),
                                Page::History => self.page_history(ui),
                                Page::Nas => self.page_nas(ui),
                                Page::Remote => self.page_remote(ui),
                                Page::Files => self.page_files(ui),
                                Page::Backup => self.page_backup(ui),
                                Page::Security => self.page_security(ui),
                                Page::Devtools => self.page_devtools(ui),
                                Page::Components => self.page_components(ui),
                                Page::Monitor => self.page_performance(ui),
                                Page::Processes => {}
                                Page::Settings => self.page_settings(ui, ctx),
                                Page::About => self.page_about(ui),
                            }
                            ui.add_space(24.0);
                        });
                }
            });

        if self.show_gpu_window {
            self.gpu_monitor_window(ctx);
        }
        self.resize_handles(ctx);
        self.theme_window(ctx);
        self.info_dialog_window(ctx);
        self.render_toast(ctx);
    }
}

impl XiaosiApp {
    pub(crate) fn toast(&mut self, text: impl Into<String>) {
        self.status_message = Some((text.into(), Instant::now()));
    }

    pub(crate) fn persist_agent(&mut self) {
        self.cfg.agent_preset = self.agent.preset_index;
        self.cfg.agent_endpoint = self.agent.endpoint.clone();
        self.cfg.agent_api_key = self.agent.api_key.clone();
        self.cfg.agent_model = self.agent.model.clone();
        self.cfg.agent_profile = self.agent.profile.clone();
        self.cfg.agent_compare_mode = self.agent.compare_mode;
        self.cfg.agent_compare_models = self.agent.compare_models.clone();
        self.cfg.save();
    }

    fn render_toast(&mut self, ctx: &egui::Context) {
        let Some((text, at)) = self.status_message.clone() else {
            return;
        };
        if at.elapsed() > Duration::from_secs(4) {
            self.status_message = None;
            return;
        }
        let theme = self.theme.clone();
        egui::Area::new(egui::Id::new("toast"))
            .anchor(Align2::CENTER_BOTTOM, egui::vec2(0.0, -30.0))
            .show(ctx, |ui| {
                Frame::none()
                    .fill(theme.card_bg)
                    .stroke(Stroke::new(1.0, theme.card_border))
                    .rounding(Rounding::same(8.0))
                    .inner_margin(Margin::symmetric(14.0, 8.0))
                    .show(ui, |ui| {
                        ui.label(egui::RichText::new(text).size(12.0).color(theme.text));
                    });
            });
        ctx.request_repaint_after(Duration::from_millis(150));
    }

    fn info_dialog_window(&mut self, ctx: &egui::Context) {
        let Some((title, body)) = self.info_dialog.clone() else {
            return;
        };
        let theme = self.theme.clone();
        let mut open = true;
        let mut closed = false;
        egui::Window::new(title)
            .open(&mut open)
            .collapsible(false)
            .resizable(true)
            .default_width(560.0)
            .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
            .frame(
                Frame::window(&ctx.style())
                    .fill(theme.card_bg)
                    .rounding(Rounding::same(12.0))
                    .inner_margin(Margin::same(16.0)),
            )
            .show(ctx, |ui| {
                egui::ScrollArea::vertical().max_height(420.0).show(ui, |ui| {
                    ui.label(
                        egui::RichText::new(&body)
                            .size(12.0)
                            .monospace()
                            .color(theme.text),
                    );
                });
                ui.add_space(8.0);
                if widgets::pill_button(ui, &theme, "关闭", true, Some(120.0)).clicked() {
                    closed = true;
                }
            });
        if closed || !open {
            self.info_dialog = None;
        }
    }
}

/// 无边框窗口启用 Windows 11 圆角（DWMWCP_ROUND），与原版窗口观感一致。
#[cfg(windows)]
fn apply_round_corners() {
    #[link(name = "user32")]
    extern "system" {
        fn FindWindowW(class: *const u16, title: *const u16) -> isize;
    }
    #[link(name = "dwmapi")]
    extern "system" {
        fn DwmSetWindowAttribute(hwnd: isize, attr: u32, value: *const i32, size: u32) -> i32;
    }
    let title: Vec<u16> = "小思分布式人工智能™ 多功能平台 12 Ultra X3D RTX Spark (Rust)\0"
        .encode_utf16()
        .collect();
    let hwnd = unsafe { FindWindowW(std::ptr::null(), title.as_ptr()) };
    if hwnd != 0 {
        let preference: i32 = 2;
        let dark_caption: i32 = 1;
        unsafe {
            DwmSetWindowAttribute(hwnd, 33, &preference, 4);
            // DWMWA_USE_IMMERSIVE_DARK_MODE：让系统标题栏跟随深色主题
            DwmSetWindowAttribute(hwnd, 20, &dark_caption, 4);
        }
    }
}

#[cfg(not(windows))]
fn apply_round_corners() {}

/// 状态栏“标签 值”组合，标签灰、数值白。
fn status_pair(ui: &mut egui::Ui, theme: &Theme, label: &str, value: &str) {
    ui.label(egui::RichText::new(label).size(9.5).color(theme.secondary));
    ui.label(egui::RichText::new(value).size(9.5).color(theme.text));
}

/// 读取当前 OpenGL 渲染器信息，用于设置页展示实际生效的 GPU。
fn probe_renderer(cc: &eframe::CreationContext<'_>) -> String {
    if let Some(gl) = cc.gl.as_ref() {
        use eframe::glow::HasContext;
        unsafe {
            let renderer = gl.get_parameter_string(eframe::glow::RENDERER);
            let version = gl.get_parameter_string(eframe::glow::VERSION);
            return format!("{} · OpenGL {}", renderer, version);
        }
    }
    "未获取到 OpenGL 上下文".to_owned()
}

fn detect_system_light() -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let output = std::process::Command::new("reg")
            .args([
                "query",
                r"HKCU\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize",
                "/v",
                "AppsUseLightTheme",
            ])
            .creation_flags(CREATE_NO_WINDOW)
            .output();
        if let Ok(output) = output {
            let text = String::from_utf8_lossy(&output.stdout);
            return text.contains("0x1");
        }
    }
    true
}
