// SPDX-License-Identifier: MIT
// Copyright (c) 2026 小思分布式人工智能平台
use crate::app::{Page, XiaosiApp, WorkerMsg};
use crate::monitor::{fmt_bytes, fmt_duration, GpuProcess, Snapshot};
use crate::theme::Theme;
use crate::ui::charts;
use crate::ui::widgets::{self, card};
use egui::{
    pos2, vec2, Align2, Color32, FontId, Frame, Rounding, Sense, Ui,
};
use std::path::{Path, PathBuf};
use std::time::Instant;

#[derive(Clone, Copy)]
enum Tool {
    Url(&'static str),
    Launch(&'static str, &'static str),
    GpuWindow,
    Goto(Page),
    Cleanup,
    Benchmark,
    HardwareCheck,
}

const TOOLS: [(&str, Tool); 35] = [
    ("官方主页", Tool::Url("https://gitcode.com/dirde12078fb5/Xiaosi-Distributed-Artificial-Intelligence-Platform")),
    ("其他项目", Tool::Url("https://gitcode.com/dirde12078fb5/Star_Steering")),
    ("SecureCRT", Tool::Launch("./SecureCRT/SecureCRTPortable.exe", "SecureCRT")),
    ("软仓", Tool::Url("https://www.ruancang.net/")),
    ("快速下载", Tool::Launch("./NM/NeatDM.exe", "NeatDM")),
    ("软件更新", Tool::Url("https://gitcode.com/dirde12078fb5/Xiaosi-Distributed-Artificial-Intelligence-Platform")),
    ("MC面板", Tool::Launch("./MC/X Minecraft Launcher.exe", "MC启动器")),
    ("GPU 监控", Tool::GpuWindow),
    ("图吧工具箱", Tool::Launch("./TUBA/图吧工具箱2025.exe", "图吧工具箱")),
    ("网络加速", Tool::Launch("./openspeedy/OpenSpeedy.exe", "OpenSpeedy")),
    ("多向打印", Tool::Launch("./office/办公文档批量打印器v4.1.exe", "批量打印")),
    ("数据传输", Tool::Launch("./FastCopy/FastCopy.exe", "FastCopy")),
    ("Termius", Tool::Launch("./Termius/Termius.exe", "Termius")),
    ("万磁搜索", Tool::Launch("./looking/万磁搜索.exe", "万磁搜索")),
    ("LM Stdio", Tool::Launch("./GPU/LM Studio/LM Studio.exe", "LM Studio")),
    ("GMSSH", Tool::Launch("./GMSSH/GMSSH.exe", "GMSSH")),
    ("系统清理", Tool::Cleanup),
    ("性能测试", Tool::Benchmark),
    ("视频急速下载", Tool::Launch("./res-downloader/res-downloader.exe", "视频下载器")),
    ("计算机检测", Tool::HardwareCheck),
    ("实时监控", Tool::Goto(Page::Monitor)),
    ("WindowsSSH", Tool::Launch("./mRemoteNG/mRemoteNG.exe", "mRemoteNG")),
    ("ViewTirbo", Tool::Launch("./ViewTurboLite/ViewTurboLite.exe", "ViewTurbo")),
    ("自动化网络工具", Tool::Launch("./自动化网络工具V5/自动化网络工具_.exe", "自动化网络工具")),
    ("哔哩哔哩视频下载", Tool::Launch("./Bilidown/Bilidown.exe", "Bilidown")),
    ("系统直连下载", Tool::Launch("./微软系统直链下载V1.3.0.exe", "系统直链下载")),
    ("游戏多帧生成", Tool::Launch("./game.exe", "游戏多帧生成")),
    ("VMware", Tool::Launch("./VMware/vmware.exe", "VMware")),
    ("元宝", Tool::Launch("./Yuanbao/yuanbao.exe", "元宝")),
    ("多向连通测试", Tool::Launch("./自动化网络工具V5/自动化网络工具_.exe", "自动化网络工具")),
    ("AdvancedIPScanner", Tool::Launch("./Advanced IP Scanner/advanced_ip_scanner.exe", "Advanced IP Scanner")),
    ("AItSendme", Tool::Launch("./AltSendme/alt-sendme.exe", "AltSendme")),
    ("设置", Tool::Goto(Page::Settings)),
    ("网盘解除限速", Tool::Launch("./YunX/YunX-Desktop.exe", "网盘解除限速")),
    ("关于", Tool::Goto(Page::About)),
];

impl XiaosiApp {
    pub(crate) fn page_core(&mut self, ui: &mut Ui) {
        let theme = self.theme.clone();
        let title = self.i18n.t("tab_core");
        let sub = self.i18n.t("core_sub");
        widgets::page_header(ui, &theme, title, sub);

        self.gpu_card(ui, &theme);
        ui.add_space(8.0);

        let picked = card(ui, &theme, |ui| {
            ui.set_width(ui.available_width());
            ui.label(
                egui::RichText::new(self.i18n.t("tools_entry"))
                    .size(13.0)
                    .strong()
                    .color(theme.text),
            );
            ui.add_space(6.0);
            let cols = 5usize;
            let gap = 8.0;
            let width =
                ((ui.available_width() - gap * (cols as f32 - 1.0)) / cols as f32).max(96.0);
            let mut picked: Option<usize> = None;
            for (row, chunk) in TOOLS.chunks(cols).enumerate() {
                ui.horizontal(|ui| {
                    for (index, (label, _)) in chunk.iter().enumerate() {
                        if widgets::pill_button(ui, &theme, label, false, Some(width)).clicked() {
                            picked = Some(row * cols + index);
                        }
                    }
                });
                ui.add_space(4.0);
            }
            picked
        });
        if let Some(index) = picked {
            self.run_tool(TOOLS[index].1);
        }
    }

    fn run_tool(&mut self, tool: Tool) {
        match tool {
            Tool::Url(url) => {
                if shell_open(url) {
                    self.toast(format!("{} {}", self.i18n.t("launching"), url));
                } else {
                    self.toast(format!("{}：{}", self.i18n.t("file_missing"), url));
                }
            }
            Tool::Launch(path, name) => match launch_tool(path) {
                Ok(()) => self.toast(format!("{} {}", self.i18n.t("launching"), name)),
                Err(message) => self.toast(message),
            },
            Tool::GpuWindow => {
                self.show_gpu_window = true;
            }
            Tool::Goto(page) => {
                self.page = page;
            }
            Tool::Cleanup => {
                let tx = self.worker_tx.clone();
                let message = self.i18n.t("cleanup_started").to_owned();
                self.toast(message);
                std::thread::spawn(move || {
                    let deleted = cleanup_temp();
                    let _ = tx.send(WorkerMsg::Dialog {
                        title: "系统清理".to_owned(),
                        body: format!("系统清理完成，共删除 {} 个临时文件", deleted),
                    });
                });
            }
            Tool::Benchmark => {
                let tx = self.worker_tx.clone();
                let message = self.i18n.t("benchmark_running").to_owned();
                self.toast(message);
                std::thread::spawn(move || {
                    let start = Instant::now();
                    let mut acc = 0.0f64;
                    for i in 0..1_000_000u64 {
                        acc += (i as f64).sqrt();
                    }
                    std::hint::black_box(acc);
                    let cpu_time = start.elapsed().as_secs_f64();

                    let start = Instant::now();
                    let values: Vec<u64> = (0..1_000_000u64).collect();
                    std::hint::black_box(&values);
                    let mem_time = start.elapsed().as_secs_f64();

                    let body = format!(
                        "性能测试结果：\n\nCPU 计算测试（100 万次开方）：{:.4} 秒\n内存操作测试（分配 100 万元素）：{:.4} 秒\n\n说明：数值越小越好，测试期间未占用界面线程。",
                        cpu_time, mem_time
                    );
                    let _ = tx.send(WorkerMsg::Dialog {
                        title: "测试完成".to_owned(),
                        body,
                    });
                });
            }
            Tool::HardwareCheck => {
                let report = self.hardware_report();
                self.info_dialog = Some((self.i18n.t("hw_report").to_owned(), report));
            }
        }
    }

    fn gpu_card(&mut self, ui: &mut Ui, theme: &Theme) {
        let snap = self.snapshot.clone();
        let util_hist = self.history.gpu.clone();
        let mem_hist = self.history.gpu_mem.clone();
        card(ui, theme, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new(self.i18n.t("gpu_live"))
                        .size(13.0)
                        .strong()
                        .color(theme.text),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(
                        egui::RichText::new("nvidia-smi · 1s 采样")
                            .size(10.5)
                            .color(theme.secondary),
                    );
                });
            });
            ui.add_space(8.0);

            match &snap.gpu {
                Some(gpu) => {
                    metric_row(
                        ui,
                        theme,
                        &[
                            (self.i18n.t("gpu_util"), format!("{:.0}%", gpu.utilization)),
                            (
                                self.i18n.t("gpu_vram"),
                                format!(
                                    "{:.1}/{:.1} GB",
                                    gpu.mem_used as f64 / 1073741824.0,
                                    gpu.mem_total as f64 / 1073741824.0
                                ),
                            ),
                            (self.i18n.t("gpu_temp"), format!("{:.0} °C", gpu.temp)),
                            (self.i18n.t("gpu_power"), format!("{:.0} W", gpu.power)),
                        ],
                    );
                    ui.add_space(6.0);
                    ui.label(
                        egui::RichText::new(format!(
                            "{} · {} {:.0}% · {} {:.1}/{:.1} GB",
                            gpu.name,
                            self.i18n.t("gpu_util"),
                            gpu.utilization,
                            self.i18n.t("gpu_vram"),
                            gpu.mem_used as f64 / 1073741824.0,
                            gpu.mem_total as f64 / 1073741824.0
                        ))
                        .size(11.0)
                        .color(theme.text),
                    );
                    ui.label(
                        egui::RichText::new(format!(
                            "{} {:.0}°C · {} {:.0} W · {} {:.0}% · {} {} · 采集：nvidia-smi",
                            self.i18n.t("gpu_temp"),
                            gpu.temp,
                            self.i18n.t("gpu_power"),
                            gpu.power,
                            self.i18n.t("gpu_fan"),
                            gpu.fan,
                            self.i18n.t("gpu_driver"),
                            if gpu.driver.is_empty() { "—" } else { &gpu.driver }
                        ))
                        .size(10.5)
                        .color(theme.secondary),
                    );
                    ui.add_space(8.0);
                    ui.columns(2, |cols| {
                        chart_block(
                            &mut cols[0],
                            theme,
                            &format!("{} %", self.i18n.t("gpu_util")),
                            &util_hist,
                            100.0,
                            theme.chart_gpu,
                        );
                        chart_block(
                            &mut cols[1],
                            theme,
                            &format!("{} %", self.i18n.t("gpu_vram")),
                            &mem_hist,
                            100.0,
                            theme.chart_mem,
                        );
                    });
                    ui.add_space(8.0);
                    gpu_process_table(ui, theme, &gpu.processes, 20);
                }
                None => {
                    metric_row(
                        ui,
                        theme,
                        &[
                            (self.i18n.t("gpu_util"), "—".to_owned()),
                            (self.i18n.t("gpu_vram"), "—".to_owned()),
                            (self.i18n.t("gpu_temp"), "—".to_owned()),
                            (self.i18n.t("gpu_power"), "—".to_owned()),
                        ],
                    );
                    ui.add_space(8.0);
                    ui.label(
                        egui::RichText::new(format!(
                            "{} · 安装或更新 NVIDIA 驱动后会自动启用",
                            self.i18n.t("no_gpu")
                        ))
                        .size(11.0)
                        .color(theme.secondary),
                    );
                }
            }
        });
    }

    pub(crate) fn gpu_monitor_window(&mut self, ctx: &egui::Context) {
        let theme = self.theme.clone();
        let snap = self.snapshot.clone();
        let util_hist = self.history.gpu.clone();
        let mem_hist = self.history.gpu_mem.clone();
        let temp_hist = self.history.gpu_temp.clone();
        let mut open = self.show_gpu_window;
        egui::Window::new("GPU 实时监控 · nvitop 风格")
            .open(&mut open)
            .collapsible(false)
            .resizable(true)
            .default_size(vec2(960.0, 660.0))
            .anchor(Align2::CENTER_CENTER, vec2(0.0, 0.0))
            .frame(
                Frame::window(&ctx.style())
                    .fill(theme.card_bg)
                    .rounding(Rounding::same(12.0))
                    .inner_margin(egui::Margin::same(16.0)),
            )
            .show(ctx, |ui| {
                ui.label(
                    egui::RichText::new("GPU 实时监控 · nvitop 风格")
                        .size(15.0)
                        .strong()
                        .color(theme.text),
                );
                ui.label(
                    egui::RichText::new("每秒刷新 · nvidia-smi 采集 · 显存与温度独立曲线")
                        .size(10.5)
                        .color(theme.secondary),
                );
                ui.add_space(8.0);
                match &snap.gpu {
                    Some(gpu) => {
                        metric_row(
                            ui,
                            &theme,
                            &[
                                (self.i18n.t("gpu_util"), format!("{:.0}%", gpu.utilization)),
                                (
                                    self.i18n.t("gpu_vram"),
                                    format!(
                                        "{:.1}/{:.1} GB",
                                        gpu.mem_used as f64 / 1073741824.0,
                                        gpu.mem_total as f64 / 1073741824.0
                                    ),
                                ),
                                (self.i18n.t("gpu_temp"), format!("{:.0} °C", gpu.temp)),
                                (self.i18n.t("gpu_power"), format!("{:.0} W", gpu.power)),
                            ],
                        );
                        ui.add_space(8.0);
                        ui.columns(3, |cols| {
                            chart_block(&mut cols[0], &theme, "利用率 %", &util_hist, 100.0, theme.chart_gpu);
                            chart_block(&mut cols[1], &theme, "显存 %", &mem_hist, 100.0, theme.chart_mem);
                            chart_block(&mut cols[2], &theme, "温度 °C", &temp_hist, 100.0, theme.chart_net);
                        });
                        ui.add_space(8.0);
                        egui::ScrollArea::vertical().max_height(240.0).show(ui, |ui| {
                            gpu_process_table(ui, &theme, &gpu.processes, 40);
                        });
                    }
                    None => {
                        ui.label(
                            egui::RichText::new(self.i18n.t("no_gpu"))
                                .size(12.0)
                                .color(theme.secondary),
                        );
                    }
                }
            });
        self.show_gpu_window = open;
    }

    fn hardware_report(&self) -> String {
        let snap: &Snapshot = &self.snapshot;
        let mut lines: Vec<String> = Vec::new();
        lines.push("小思分布式人工智能平台 · 计算机检测报告".to_owned());
        lines.push(format!("主机名：{}", snap.host));
        lines.push(format!("操作系统：{}", snap.os));
        lines.push(format!("处理器：{}", snap.cpu_brand));
        lines.push(format!("物理核心：{}", snap.core_usage.len()));
        lines.push(format!("平均频率：{:.2} GHz", snap.cpu_freq as f32 / 1000.0));
        lines.push(format!(
            "内存：已用 {} / 总计 {}",
            fmt_bytes(snap.mem_used),
            fmt_bytes(snap.mem_total)
        ));
        lines.push(format!(
            "交换空间：已用 {} / 总计 {}",
            fmt_bytes(snap.swap_used),
            fmt_bytes(snap.swap_total)
        ));
        lines.push(format!("运行时长：{}", fmt_duration(snap.uptime)));
        lines.push(String::new());
        lines.push("存储设备：".to_owned());
        if snap.disks.is_empty() {
            lines.push("  未检测到磁盘".to_owned());
        }
        for disk in &snap.disks {
            lines.push(format!(
                "  {} ({})  总容量 {}  可用 {}",
                if disk.name.is_empty() { "磁盘" } else { &disk.name },
                disk.mount,
                fmt_bytes(disk.total),
                fmt_bytes(disk.available)
            ));
        }
        lines.push(String::new());
        lines.push("显卡：".to_owned());
        match &snap.gpu {
            Some(gpu) => {
                lines.push(format!("  {}", gpu.name));
                lines.push(format!(
                    "  显存 {:.1} / {:.1} GB · 利用率 {:.0}% · 温度 {:.0}°C",
                    gpu.mem_used as f64 / 1073741824.0,
                    gpu.mem_total as f64 / 1073741824.0,
                    gpu.utilization,
                    gpu.temp
                ));
                lines.push(format!(
                    "  功耗 {:.0} W · 风扇 {:.0}% · 驱动 {}",
                    gpu.power,
                    gpu.fan,
                    if gpu.driver.is_empty() { "—" } else { &gpu.driver }
                ));
            }
            None => lines.push("  未检测到 NVIDIA 显卡".to_owned()),
        }
        lines.push(String::new());
        lines.push("网络接口：".to_owned());
        if snap.nets.is_empty() {
            lines.push("  未检测到活动接口".to_owned());
        }
        for net in &snap.nets {
            lines.push(format!(
                "  {}  累计接收 {}  累计发送 {}",
                net.name,
                fmt_bytes(net.rx_total),
                fmt_bytes(net.tx_total)
            ));
        }
        lines.push(String::new());
        lines.push("采集口径：sysinfo + nvidia-smi，与 Windows 任务管理器同源。".to_owned());
        lines.join("\n")
    }
}

fn metric_row(ui: &mut Ui, theme: &Theme, metrics: &[(&str, String)]) {
    ui.horizontal(|ui| {
        let gap = 8.0;
        let count = metrics.len() as f32;
        let width = ((ui.available_width() - gap * (count - 1.0)) / count).max(100.0);
        for (caption, value) in metrics {
            let (rect, _) = ui.allocate_exact_size(vec2(width, 56.0), Sense::hover());
            let painter = ui.painter();
            painter.rect_filled(rect, Rounding::same(8.0), theme.chart_bg);
            painter.text(
                pos2(rect.left() + 10.0, rect.top() + 9.0),
                Align2::LEFT_TOP,
                *caption,
                FontId::proportional(10.0),
                theme.secondary,
            );
            painter.text(
                pos2(rect.left() + 10.0, rect.top() + 26.0),
                Align2::LEFT_TOP,
                value,
                FontId::proportional(14.5),
                theme.text,
            );
        }
    });
}

fn chart_block(
    ui: &mut Ui,
    theme: &Theme,
    title: &str,
    data: &std::collections::VecDeque<f32>,
    max: f32,
    color: Color32,
) {
    ui.label(egui::RichText::new(title).size(10.5).color(theme.secondary));
    ui.add_space(2.0);
    charts::waveform(ui, theme, data, max, color, 110.0);
}

fn gpu_process_table(ui: &mut Ui, theme: &Theme, rows: &[GpuProcess], limit: usize) {
    ui.label(
        egui::RichText::new("显卡进程占用")
            .size(11.5)
            .color(theme.secondary),
    );
    ui.add_space(2.0);
    let (header, _) = ui.allocate_exact_size(vec2(ui.available_width(), 26.0), Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(header, Rounding::same(6.0), theme.table_header_bg);
    let widths = [80.0, (header.width() - 80.0 - 90.0 - 110.0 - 24.0).max(120.0), 90.0, 110.0];
    let headers = ["PID", "进程", "GPU %", "显存 MB"];
    let mut x = header.left() + 12.0;
    for (index, text) in headers.iter().enumerate() {
        painter.text(
            pos2(x, header.center().y),
            Align2::LEFT_CENTER,
            *text,
            FontId::proportional(10.5),
            theme.table_header_fg,
        );
        x += widths[index];
    }
    if rows.is_empty() {
        ui.add_space(6.0);
        ui.label(
            egui::RichText::new("当前没有进程占用显卡")
                .size(11.0)
                .color(theme.secondary),
        );
        return;
    }
    for (row, process) in rows.iter().take(limit).enumerate() {
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 24.0), Sense::hover());
        let painter = ui.painter();
        if row % 2 == 1 {
            painter.rect_filled(rect, Rounding::ZERO, theme.hover_bg);
        }
        let values = [
            process.pid.to_string(),
            process.name.clone(),
            "—".to_owned(),
            format!("{:.0}", process.mem_mb),
        ];
        let mut x = rect.left() + 12.0;
        for (index, value) in values.iter().enumerate() {
            painter.text(
                pos2(x, rect.center().y),
                Align2::LEFT_CENTER,
                value,
                FontId::proportional(11.0),
                theme.text,
            );
            x += widths[index];
        }
    }
}

/// 便携工具路径解析：先找 exe 同级，再找 config 子目录（与原版一致）。
fn resolve_tool(relative: &str) -> PathBuf {
    let rel = relative.trim_start_matches("./");
    let base = std::env::current_exe()
        .ok()
        .and_then(|path| path.parent().map(Path::to_path_buf))
        .unwrap_or_else(|| PathBuf::from("."));
    let primary = base.join(rel);
    let alt = base.join("config").join(rel);
    if primary.exists() {
        primary
    } else if alt.exists() {
        alt
    } else {
        primary
    }
}

fn launch_tool(relative: &str) -> Result<(), String> {
    let path = resolve_tool(relative);
    if !path.exists() {
        return Err(format!("文件不存在：{}", path.display()));
    }
    let dir = path
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_else(|| PathBuf::from("."));
    let mut command = std::process::Command::new(&path);
    command.current_dir(&dir);
    match command.spawn() {
        Ok(_) => Ok(()),
        Err(error) if error.raw_os_error() == Some(740) => {
            if shell_run_as(&path, &dir) {
                Ok(())
            } else {
                Err(format!("{} 需要管理员权限，提权启动失败", path.display()))
            }
        }
        Err(error) => Err(format!("启动失败：{}", error)),
    }
}

fn cleanup_temp() -> u64 {
    fn walk(dir: &Path, deleted: &mut u64, depth: u32) {
        if depth > 8 {
            return;
        }
        let Ok(entries) = std::fs::read_dir(dir) else {
            return;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            match entry.file_type() {
                Ok(kind) if kind.is_dir() => walk(&path, deleted, depth + 1),
                Ok(_) => {
                    if std::fs::remove_file(&path).is_ok() {
                        *deleted += 1;
                    }
                }
                Err(_) => {}
            }
        }
    }
    let Some(temp) = std::env::var_os("TEMP") else {
        return 0;
    };
    let mut deleted = 0u64;
    walk(&PathBuf::from(temp), &mut deleted, 0);
    deleted
}

fn shell_open(target: &str) -> bool {
    #[cfg(windows)]
    {
        win_shell::open(target)
    }
    #[cfg(not(windows))]
    {
        std::process::Command::new("xdg-open")
            .arg(target)
            .spawn()
            .is_ok()
    }
}

fn shell_run_as(path: &Path, dir: &Path) -> bool {
    #[cfg(windows)]
    {
        win_shell::run_as(path, dir)
    }
    #[cfg(not(windows))]
    {
        let _ = (path, dir);
        false
    }
}

#[cfg(windows)]
mod win_shell {
    use std::ffi::{c_void, OsStr};
    use std::os::windows::ffi::OsStrExt;
    use std::path::Path;

    #[link(name = "shell32")]
    extern "system" {
        fn ShellExecuteW(
            hwnd: *mut c_void,
            operation: *const u16,
            file: *const u16,
            parameters: *const u16,
            directory: *const u16,
            show: i32,
        ) -> isize;
    }

    fn wide(text: &OsStr) -> Vec<u16> {
        text.encode_wide().chain(std::iter::once(0)).collect()
    }

    pub fn open(target: &str) -> bool {
        let operation = wide(OsStr::new("open"));
        let file = wide(OsStr::new(target));
        let result = unsafe {
            ShellExecuteW(
                std::ptr::null_mut(),
                operation.as_ptr(),
                file.as_ptr(),
                std::ptr::null(),
                std::ptr::null(),
                1,
            )
        };
        result > 32
    }

    pub fn run_as(path: &Path, dir: &Path) -> bool {
        let operation = wide(OsStr::new("runas"));
        let file = wide(path.as_os_str());
        let directory = wide(dir.as_os_str());
        let result = unsafe {
            ShellExecuteW(
                std::ptr::null_mut(),
                operation.as_ptr(),
                file.as_ptr(),
                std::ptr::null(),
                directory.as_ptr(),
                1,
            )
        };
        result > 32
    }
}
