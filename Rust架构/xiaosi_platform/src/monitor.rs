// SPDX-License-Identifier: MIT
// Copyright (c) 2026 小思分布式人工智能平台
use std::process::Command;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::thread;
use std::time::{Duration, Instant};
use sysinfo::{Disks, Networks, ProcessesToUpdate, System};

#[derive(Clone, Default)]
pub struct GpuProcess {
    pub pid: u32,
    pub name: String,
    pub mem_mb: f64,
}

#[derive(Clone, Default)]
pub struct GpuInfo {
    pub name: String,
    pub utilization: f32,
    pub mem_used: u64,
    pub mem_total: u64,
    pub temp: f32,
    pub power: f32,
    pub fan: f32,
    pub driver: String,
    pub processes: Vec<GpuProcess>,
}

impl GpuInfo {
    pub fn mem_percent(&self) -> f32 {
        if self.mem_total == 0 {
            0.0
        } else {
            self.mem_used as f32 / self.mem_total as f32 * 100.0
        }
    }
}

#[derive(Clone, Default)]
pub struct DiskInfo {
    pub name: String,
    pub mount: String,
    pub total: u64,
    pub available: u64,
}

#[derive(Clone, Default)]
pub struct NetInterface {
    pub name: String,
    pub rx_total: u64,
    pub tx_total: u64,
}

#[derive(Clone, Default)]
pub struct ProcInfo {
    pub pid: u32,
    pub name: String,
    pub cpu: f32,
    pub mem: u64,
    pub path: String,
    pub status: String,
    pub virtual_mem: u64,
    pub run_time: u64,
}

#[derive(Clone, Default)]
pub struct Snapshot {
    pub cpu_usage: f32,
    pub cpu_freq: u64,
    pub cpu_brand: String,
    pub core_usage: Vec<f32>,
    pub core_freq: Vec<u64>,
    pub mem_total: u64,
    pub mem_used: u64,
    pub swap_total: u64,
    pub swap_used: u64,
    pub disks: Vec<DiskInfo>,
    pub nets: Vec<NetInterface>,
    pub net_rx_rate: f64,
    pub net_tx_rate: f64,
    pub gpu: Option<GpuInfo>,
    pub processes: Vec<ProcInfo>,
    pub pid_names: std::collections::HashMap<u32, String>,
    pub uptime: u64,
    pub host: String,
    pub os: String,
}

impl Snapshot {
    pub fn mem_percent(&self) -> f32 {
        if self.mem_total == 0 {
            0.0
        } else {
            self.mem_used as f32 / self.mem_total as f32 * 100.0
        }
    }

    pub fn disk_percent(&self) -> f32 {
        match self.disks.first() {
            Some(d) if d.total > 0 => (d.total - d.available) as f32 / d.total as f32 * 100.0,
            _ => 0.0,
        }
    }
}

pub fn spawn_sampler() -> Receiver<Snapshot> {
    let (tx, rx) = channel();
    thread::spawn(move || sampler_loop(tx));
    rx
}

fn sampler_loop(tx: Sender<Snapshot>) {
    let mut sys = System::new_all();
    // 首次刷新建立 CPU 使用率基线（sysinfo 需要两次采样间隔）
    thread::sleep(Duration::from_millis(400));
    sys.refresh_cpu_all();
    sys.refresh_memory();
    sys.refresh_processes(ProcessesToUpdate::All, true);

    let mut disks = Disks::new_with_refreshed_list();
    let mut networks = Networks::new_with_refreshed_list();
    let mut last_net: Option<(u64, u64, Instant)> = None;
    let mut tick: u64 = 0;

    loop {
        sys.refresh_cpu_all();
        sys.refresh_memory();
        sys.refresh_processes(ProcessesToUpdate::All, true);
        if tick % 3 == 0 {
            disks.refresh(true);
        }
        networks.refresh(true);

        let mut rx_total: u64 = 0;
        let mut tx_total: u64 = 0;
        let mut nets: Vec<NetInterface> = Vec::new();
        for (name, data) in networks.iter() {
            if name.starts_with("Loopback") {
                continue;
            }
            rx_total += data.total_received();
            tx_total += data.total_transmitted();
            nets.push(NetInterface {
                name: name.clone(),
                rx_total: data.total_received(),
                tx_total: data.total_transmitted(),
            });
        }
        let now = Instant::now();
        let (rx_rate, tx_rate) = match last_net {
            Some((prev_rx, prev_tx, prev_at)) => {
                let secs = now.duration_since(prev_at).as_secs_f64().max(0.001);
                (
                    (rx_total.saturating_sub(prev_rx)) as f64 / secs,
                    (tx_total.saturating_sub(prev_tx)) as f64 / secs,
                )
            }
            None => (0.0, 0.0),
        };
        last_net = Some((rx_total, tx_total, now));

        let cpu_usage = sys.global_cpu_usage();
        let cpus = sys.cpus();
        let core_usage: Vec<f32> = cpus.iter().map(|cpu| cpu.cpu_usage()).collect();
        let core_freq: Vec<u64> = cpus.iter().map(|cpu| cpu.frequency()).collect();
        let cpu_brand = cpus
            .first()
            .map(|cpu| cpu.brand().trim().to_owned())
            .unwrap_or_default();
        let cpu_freq = if core_freq.is_empty() {
            0
        } else {
            core_freq.iter().sum::<u64>() / core_freq.len() as u64
        };

        let disk_list: Vec<DiskInfo> = disks
            .iter()
            .filter(|disk| disk.total_space() > 0)
            .map(|disk| DiskInfo {
                name: disk.name().to_string_lossy().to_string(),
                mount: disk.mount_point().to_string_lossy().to_string(),
                total: disk.total_space(),
                available: disk.available_space(),
            })
            .collect();

        // sysinfo 的进程 CPU 以单核为 100%，这里按逻辑核心数归一化到整机占比，
        // 与任务管理器/原版 Argus 的读数口径一致。
        let cpu_share = (cpus.len().max(1)) as f32;
        let mut processes: Vec<ProcInfo> = sys
            .processes()
            .iter()
            .map(|(pid, process)| ProcInfo {
                pid: pid.as_u32(),
                name: process.name().to_string_lossy().to_string(),
                cpu: process.cpu_usage() / cpu_share,
                mem: process.memory(),
                path: process
                    .exe()
                    .map(|path| path.to_string_lossy().to_string())
                    .unwrap_or_default(),
                status: match process.status() {
                    sysinfo::ProcessStatus::Run => "运行中",
                    sysinfo::ProcessStatus::Sleep => "休眠",
                    sysinfo::ProcessStatus::Idle => "空闲",
                    sysinfo::ProcessStatus::Stop => "已停止",
                    sysinfo::ProcessStatus::Zombie => "僵尸",
                    _ => "未知",
                }
                .to_owned(),
                virtual_mem: process.virtual_memory(),
                run_time: process.run_time(),
            })
            .collect();
        let pid_names: std::collections::HashMap<u32, String> = processes
            .iter()
            .map(|process| (process.pid, process.name.clone()))
            .collect();
        processes.sort_by(|a, b| b.cpu.partial_cmp(&a.cpu).unwrap_or(std::cmp::Ordering::Equal));
        processes.truncate(120);

        let snapshot = Snapshot {
            cpu_usage,
            cpu_freq,
            cpu_brand,
            core_usage,
            core_freq,
            mem_total: sys.total_memory(),
            mem_used: sys.used_memory(),
            swap_total: sys.total_swap(),
            swap_used: sys.used_swap(),
            disks: disk_list,
            nets,
            net_rx_rate: rx_rate,
            net_tx_rate: tx_rate,
            gpu: query_gpu(),
            processes,
            pid_names,
            uptime: System::uptime(),
            host: System::host_name().unwrap_or_default(),
            os: System::long_os_version().unwrap_or_else(|| std::env::consts::OS.to_owned()),
        };
        if tx.send(snapshot).is_err() {
            break;
        }        tick = tick.wrapping_add(1);
        thread::sleep(Duration::from_secs(1));
    }
}

/// 与任务管理器同源的 NVIDIA 采集：直接查询 nvidia-smi，无显卡时返回 None。
fn query_gpu() -> Option<GpuInfo> {
    let mut cmd = Command::new("nvidia-smi");
    cmd.args([
        "--query-gpu=name,utilization.gpu,memory.used,memory.total,temperature.gpu,power.draw,fan.speed,driver_version",
        "--format=csv,noheader,nounits",
    ]);
    hide_window(&mut cmd);
    let output = cmd.output().ok()?;
    if !output.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&output.stdout);
    let line = text.lines().next()?.trim();
    let parts: Vec<&str> = line.split(',').map(|p| p.trim()).collect();
    if parts.len() < 8 {
        return None;
    }
    Some(GpuInfo {
        name: parts[0].to_owned(),
        utilization: parse_metric(parts[1]),
        mem_used: parts[2].parse::<u64>().unwrap_or(0) * 1024 * 1024,
        mem_total: parts[3].parse::<u64>().unwrap_or(0) * 1024 * 1024,
        temp: parse_metric(parts[4]),
        power: parse_metric(parts[5]),
        fan: parse_metric(parts[6]),
        driver: parts[7].to_owned(),
        processes: query_gpu_processes(),
    })
}

fn parse_metric(text: &str) -> f32 {
    text.trim().parse::<f32>().unwrap_or(0.0)
}

/// 显卡进程占用：nvidia-smi 计算进程列表，按显存降序。
fn query_gpu_processes() -> Vec<GpuProcess> {
    let mut cmd = Command::new("nvidia-smi");
    cmd.args([
        "--query-compute-apps=pid,process_name,used_memory",
        "--format=csv,noheader,nounits",
    ]);
    hide_window(&mut cmd);
    let Ok(output) = cmd.output() else {
        return Vec::new();
    };
    if !output.status.success() {
        return Vec::new();
    }
    let text = String::from_utf8_lossy(&output.stdout);
    let mut rows: Vec<GpuProcess> = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let parts: Vec<&str> = line.splitn(3, ',').map(|p| p.trim()).collect();
        if parts.len() < 3 {
            continue;
        }
        rows.push(GpuProcess {
            pid: parts[0].parse::<u32>().unwrap_or(0),
            name: parts[1]
                .rsplit(['\\', '/'])
                .next()
                .unwrap_or(parts[1])
                .to_owned(),
            mem_mb: parts[2].parse::<f64>().unwrap_or(0.0),
        });
    }
    rows.sort_by(|a, b| b.mem_mb.partial_cmp(&a.mem_mb).unwrap_or(std::cmp::Ordering::Equal));
    rows
}

#[cfg(windows)]
fn hide_window(cmd: &mut Command) {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    cmd.creation_flags(CREATE_NO_WINDOW);
}

#[cfg(not(windows))]
fn hide_window(_cmd: &mut Command) {}

pub fn fmt_bytes(bytes: u64) -> String {
    const GB: f64 = 1024.0 * 1024.0 * 1024.0;
    const MB: f64 = 1024.0 * 1024.0;
    let value = bytes as f64;
    if value >= GB {
        format!("{:.1} GB", value / GB)
    } else {
        format!("{:.0} MB", value / MB)
    }
}

pub fn fmt_rate(bytes_per_sec: f64) -> String {
    if bytes_per_sec >= 1024.0 * 1024.0 {
        format!("{:.2} MB/s", bytes_per_sec / (1024.0 * 1024.0))
    } else if bytes_per_sec >= 1024.0 {
        format!("{:.1} KB/s", bytes_per_sec / 1024.0)
    } else {
        format!("{:.0} B/s", bytes_per_sec)
    }
}

pub fn fmt_duration(secs: u64) -> String {
    let days = secs / 86400;
    let hours = (secs % 86400) / 3600;
    let mins = (secs % 3600) / 60;
    if days > 0 {
        format!("{} 天 {} 小时 {} 分", days, hours, mins)
    } else if hours > 0 {
        format!("{} 小时 {} 分", hours, mins)
    } else {
        format!("{} 分", mins)
    }
}
