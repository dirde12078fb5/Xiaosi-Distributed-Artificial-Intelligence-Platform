// SPDX-License-Identifier: MIT
// Copyright (c) 2026 小思分布式人工智能平台
use crate::app::WorkerMsg;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::net::{TcpStream, ToSocketAddrs};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::Sender;
use std::sync::Mutex;
use std::time::Duration;

pub const KNOWN_SERVICES: &[(u16, &str)] = &[
    (20, "FTP 数据"),
    (21, "FTP"),
    (22, "SSH"),
    (23, "Telnet"),
    (25, "SMTP"),
    (53, "DNS"),
    (80, "HTTP"),
    (110, "POP3"),
    (135, "RPC"),
    (139, "NetBIOS"),
    (143, "IMAP"),
    (443, "HTTPS"),
    (445, "SMB"),
    (993, "IMAPS"),
    (995, "POP3S"),
    (1433, "SQL Server"),
    (2121, "FTP 备用"),
    (3306, "MySQL"),
    (3389, "RDP"),
    (4433, "HTTPS 备用"),
    (5432, "PostgreSQL"),
    (5900, "VNC"),
    (6379, "Redis"),
    (8080, "HTTP 备用"),
    (8443, "HTTPS 备用"),
    (20250, "P2P 组网"),
    (27017, "MongoDB"),
];

pub const SECURITY_COMMON_PORTS: &[u16] = &[
    21, 22, 23, 25, 53, 80, 110, 135, 139, 143, 443, 445, 1433, 2121, 3306, 3389, 4433, 5432,
    5900, 6379, 8080, 8443, 20250, 27017,
];

#[derive(Clone, Default)]
pub struct PortEntry {
    pub addresses: Vec<String>,
    pub pids: Vec<u32>,
}

#[derive(Clone)]
pub struct PortRow {
    pub port: u16,
    pub proto: String,
    pub status: String,
    pub service: String,
    pub process: String,
    pub address: String,
    pub listening: bool,
    pub own: bool,
    pub pids: Vec<u32>,
}

pub struct PortScanResult {
    pub rows: Vec<PortRow>,
    pub total_listening: usize,
    pub own_total: usize,
    pub error: Option<String>,
    pub fallback: bool,
    pub source: String,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum MetricLevel {
    Normal,
    Success,
    Warning,
    Error,
}

#[derive(Clone)]
pub struct Metric {
    pub text: String,
    pub level: MetricLevel,
}

impl Metric {
    fn new(text: impl Into<String>, level: MetricLevel) -> Self {
        Self {
            text: text.into(),
            level,
        }
    }
}

pub const METRIC_FIREWALL: usize = 0;
pub const METRIC_PORTS: usize = 3;

pub struct SecurityState {
    pub metrics: [Metric; 5],
    pub show_all: bool,
    pub rows: Vec<PortRow>,
    pub summary: String,
    pub log: Vec<String>,
    pub scanning: bool,
    pub checking_ports: bool,
    pub selected: Option<usize>,
}

impl SecurityState {
    pub fn new() -> Self {
        Self {
            metrics: std::array::from_fn(|_| Metric::new("检测中…", MetricLevel::Normal)),
            show_all: false,
            rows: Vec::new(),
            summary: "尚未检测".to_owned(),
            log: Vec::new(),
            scanning: false,
            checking_ports: false,
            selected: None,
        }
    }

    pub fn push_log(&mut self, message: impl AsRef<str>) {
        self.log.push(crate::backup::log_line(message));
        while self.log.len() > 500 {
            self.log.remove(0);
        }
    }

    pub fn begin_scan(&mut self) {
        for metric in &mut self.metrics {
            *metric = Metric::new("扫描中...", MetricLevel::Warning);
        }
        self.scanning = true;
        self.push_log("开始安全扫描...");
    }

    pub fn finish_scan(&mut self, code: &str) {
        self.scanning = false;
        self.metrics[METRIC_FIREWALL] = match code {
            "on" => Metric::new("√ 已启用", MetricLevel::Success),
            "partial" => Metric::new("! 部分启用", MetricLevel::Warning),
            "off" => Metric::new("× 未启用", MetricLevel::Error),
            _ => Metric::new("× 无法检测", MetricLevel::Error),
        };
        self.metrics[1] = Metric::new("! 需手动确认", MetricLevel::Warning);
        self.metrics[2] = Metric::new("! 需手动确认", MetricLevel::Warning);
        self.metrics[4] = Metric::new("√ 建议定期更换", MetricLevel::Success);
        self.push_log("安全扫描完成");
    }

    pub fn apply_ports(&mut self, result: PortScanResult) {
        self.checking_ports = false;
        self.selected = None;
        self.rows = result.rows;
        let mut summary = format!(
            "本机监听 {} 个 · 本程序 {} 个 · 显示 {} 行",
            result.total_listening,
            result.own_total,
            self.rows.len()
        );
        if result.source == "native" {
            summary.push_str(" · 监听表直读");
        }
        if result.fallback {
            summary.push_str(" · 连通性探测");
        }
        if let Some(error) = &result.error {
            summary.push_str(&format!(" · 枚举受限：{}", error));
        }
        self.summary = summary;
        self.metrics[METRIC_PORTS] = if result.total_listening > 0 {
            Metric::new(
                format!("! {} 个监听端口", result.total_listening),
                MetricLevel::Warning,
            )
        } else {
            Metric::new("√ 0 个监听端口", MetricLevel::Success)
        };
        if result.fallback {
            self.push_log("监听表不可用，已回退为常见端口连通性探测");
        }
        if let Some(error) = result.error {
            self.push_log(format!("端口枚举错误: {}", error));
        }
    }
}

/// 本程序界面中登记的端口映射：HTTP / HTTPS / FTP / 内外网 HTTP。
pub fn platform_labels(
    http_port: &str,
    https_port: &str,
    ftp_port: &str,
    intra_http_port: &str,
    extra_http_port: &str,
) -> BTreeMap<u16, String> {
    let mut labels = BTreeMap::new();
    for (value, text) in [
        (http_port, "本程序 · HTTP 服务"),
        (https_port, "本程序 · HTTPS 服务"),
        (ftp_port, "本程序 · FTP 服务"),
        (intra_http_port, "本程序 · 内网 HTTP"),
        (extra_http_port, "本程序 · 外网 HTTP"),
    ] {
        if let Ok(port) = value.trim().parse::<u16>() {
            if port > 0 {
                labels.entry(port).or_insert_with(|| text.to_owned());
            }
        }
    }
    labels
}

/// 直接读取内核 TCP 监听表（GetExtendedTcpTable），不发起网络连接。
pub fn collect_listening_ports() -> Result<BTreeMap<u16, PortEntry>, String> {
    #[cfg(windows)]
    {
        collect_windows()
    }
    #[cfg(not(windows))]
    {
        Err("仅支持 Windows".to_owned())
    }
}

#[cfg(windows)]
fn collect_windows() -> Result<BTreeMap<u16, PortEntry>, String> {
    use std::ffi::c_void;

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct MibTcpRow {
        state: u32,
        local_addr: u32,
        local_port: u32,
        remote_addr: u32,
        remote_port: u32,
        pid: u32,
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct MibTcp6Row {
        local_addr: [u8; 16],
        local_scope: u32,
        local_port: u32,
        remote_addr: [u8; 16],
        remote_scope: u32,
        remote_port: u32,
        state: u32,
        pid: u32,
    }

    #[link(name = "iphlpapi")]
    extern "system" {
        fn GetExtendedTcpTable(
            table: *mut c_void,
            size: *mut u32,
            order: i32,
            af: u32,
            table_class: u32,
            reserved: u32,
        ) -> u32;
    }

    const AF_INET: u32 = 2;
    const AF_INET6: u32 = 23;
    const TCP_TABLE_OWNER_PID_LISTENER: u32 = 3;
    const MIB_TCP_STATE_LISTEN: u32 = 2;

    unsafe fn query(af: u32) -> Vec<u8> {
        let mut size: u32 = 0;
        let _ = GetExtendedTcpTable(
            std::ptr::null_mut(),
            &mut size,
            0,
            af,
            TCP_TABLE_OWNER_PID_LISTENER,
            0,
        );
        if size == 0 {
            return Vec::new();
        }
        let mut buffer = vec![0u8; size as usize];
        let result = GetExtendedTcpTable(
            buffer.as_mut_ptr() as *mut c_void,
            &mut size,
            0,
            af,
            TCP_TABLE_OWNER_PID_LISTENER,
            0,
        );
        if result != 0 {
            return Vec::new();
        }
        buffer.truncate(size as usize);
        buffer
    }

    fn add_entry(ports: &mut BTreeMap<u16, PortEntry>, port: u16, ip: String, pid: u32) {
        let entry = ports.entry(port).or_default();
        if !entry.addresses.contains(&ip) {
            entry.addresses.push(ip);
        }
        if pid != 0 && !entry.pids.contains(&pid) {
            entry.pids.push(pid);
        }
    }

    let mut ports: BTreeMap<u16, PortEntry> = BTreeMap::new();
    unsafe {
        let buffer = query(AF_INET);
        if buffer.len() >= 4 {
            let count = u32::from_ne_bytes([buffer[0], buffer[1], buffer[2], buffer[3]]) as usize;
            let ptr = buffer.as_ptr().add(4) as *const MibTcpRow;
            for index in 0..count {
                let row = std::ptr::read_unaligned(ptr.add(index));
                if row.state != MIB_TCP_STATE_LISTEN {
                    continue;
                }
                let port = u16::from_be((row.local_port & 0xFFFF) as u16);
                let ip = std::net::Ipv4Addr::from(row.local_addr.to_le_bytes()).to_string();
                add_entry(&mut ports, port, ip, row.pid);
            }
        }

        let buffer = query(AF_INET6);
        if buffer.len() >= 4 {
            let count = u32::from_ne_bytes([buffer[0], buffer[1], buffer[2], buffer[3]]) as usize;
            let ptr = buffer.as_ptr().add(4) as *const MibTcp6Row;
            for index in 0..count {
                let row = std::ptr::read_unaligned(ptr.add(index));
                if row.state != MIB_TCP_STATE_LISTEN {
                    continue;
                }
                let port = u16::from_be((row.local_port & 0xFFFF) as u16);
                let ip = std::net::Ipv6Addr::from(row.local_addr).to_string();
                add_entry(&mut ports, port, ip, row.pid);
            }
        }
    }

    if ports.is_empty() {
        return Err("监听表为空或读取失败".to_owned());
    }
    for entry in ports.values_mut() {
        entry.addresses.sort();
    }
    Ok(ports)
}

pub fn start_port_check(
    tx: Sender<WorkerMsg>,
    show_all: bool,
    labels: BTreeMap<u16, String>,
    names: HashMap<u32, String>,
) {
    std::thread::spawn(move || {
        let mut names = names;
        // 快照里的进程名可能不完整，用 sysinfo 补全后再匹配监听进程。
        for (pid, name) in system_process_names() {
            names.entry(pid).or_insert(name);
        }
        let own_pid = std::process::id();
        let result = scan_ports(show_all, &labels, &names, own_pid);
        let _ = tx.send(WorkerMsg::SecurityPorts(result));
    });
}

fn system_process_names() -> HashMap<u32, String> {
    let mut system = sysinfo::System::new();
    system.refresh_processes(sysinfo::ProcessesToUpdate::All, true);
    system
        .processes()
        .iter()
        .map(|(pid, process)| {
            (
                pid.as_u32(),
                process.name().to_string_lossy().into_owned(),
            )
        })
        .collect()
}

fn scan_ports(
    show_all: bool,
    labels: &BTreeMap<u16, String>,
    names: &HashMap<u32, String>,
    own_pid: u32,
) -> PortScanResult {
    let mut error = None;
    let mut source = "native";
    let mut fallback = false;
    let ports = match collect_listening_ports() {
        Ok(ports) => ports,
        Err(message) => {
            error = Some(message);
            source = "probe";
            fallback = true;
            probe_ports(labels)
        }
    };
    let total_listening = ports.len();
    let own_total = ports
        .iter()
        .filter(|(port, entry)| {
            entry.pids.contains(&own_pid) || (entry.pids.is_empty() && labels.contains_key(port))
        })
        .count();
    let rows = build_rows(show_all, &ports, labels, names, own_pid);
    PortScanResult {
        rows,
        total_listening,
        own_total,
        error,
        fallback,
        source: source.to_owned(),
    }
}

fn build_rows(
    show_all: bool,
    ports: &BTreeMap<u16, PortEntry>,
    labels: &BTreeMap<u16, String>,
    names: &HashMap<u32, String>,
    own_pid: u32,
) -> Vec<PortRow> {
    let mut targets: BTreeSet<u16> = SECURITY_COMMON_PORTS.iter().copied().collect();
    targets.extend(labels.keys().copied());
    if show_all {
        targets.extend(ports.keys().copied());
    }
    let mut rows = Vec::new();
    for port in targets {
        match ports.get(&port) {
            Some(entry) => rows.push(PortRow {
                port,
                proto: "TCP".to_owned(),
                status: "已开启（监听中）".to_owned(),
                service: describe_service(port, &entry.pids, names, labels, own_pid),
                process: format_processes(&entry.pids, names),
                address: if entry.addresses.is_empty() {
                    "-".to_owned()
                } else {
                    entry.addresses.join(", ")
                },
                listening: true,
                own: entry.pids.contains(&own_pid),
                pids: entry.pids.clone(),
            }),
            None => rows.push(PortRow {
                port,
                proto: "TCP".to_owned(),
                status: "未开启".to_owned(),
                service: labels
                    .get(&port)
                    .cloned()
                    .or_else(|| known_service(port).map(str::to_owned))
                    .unwrap_or_else(|| "未知服务".to_owned()),
                process: "-".to_owned(),
                address: "-".to_owned(),
                listening: false,
                own: false,
                pids: Vec::new(),
            }),
        }
    }
    rows.sort_by_key(|row| (!row.listening, row.port));
    rows
}

fn describe_service(
    port: u16,
    pids: &[u32],
    names: &HashMap<u32, String>,
    labels: &BTreeMap<u16, String>,
    own_pid: u32,
) -> String {
    if let Some(name) = labels.get(&port) {
        return name.clone();
    }
    if pids.contains(&own_pid) {
        return "本程序服务（未登记端口）".to_owned();
    }
    if let Some(name) = known_service(port) {
        return name.to_owned();
    }
    let mut process_names = process_names_of(pids, names);
    if !process_names.is_empty() {
        process_names.sort();
        process_names.dedup();
        return format!("{} 监听", process_names.join(", "));
    }
    "未知服务".to_owned()
}

fn format_processes(pids: &[u32], names: &HashMap<u32, String>) -> String {
    if pids.is_empty() {
        return "-".to_owned();
    }
    let mut sorted = pids.to_vec();
    sorted.sort_unstable();
    let mut process_names = process_names_of(&sorted, names);
    process_names.sort();
    process_names.dedup();
    let name_text = if process_names.is_empty() {
        "未知进程".to_owned()
    } else {
        process_names.join(", ")
    };
    let pid_text = sorted
        .iter()
        .map(|pid| pid.to_string())
        .collect::<Vec<_>>()
        .join(", ");
    format!("{} (PID {})", name_text, pid_text)
}

fn process_names_of(pids: &[u32], names: &HashMap<u32, String>) -> Vec<String> {
    pids.iter()
        .filter_map(|pid| names.get(pid).cloned())
        .collect()
}

pub fn known_service(port: u16) -> Option<&'static str> {
    KNOWN_SERVICES
        .iter()
        .find(|(value, _)| *value == port)
        .map(|(_, name)| *name)
}

/// 监听表不可用时的保底方案：并行 TCP 连通性探测常见端口。
fn probe_ports(labels: &BTreeMap<u16, String>) -> BTreeMap<u16, PortEntry> {
    let mut candidates: BTreeSet<u16> = SECURITY_COMMON_PORTS.iter().copied().collect();
    candidates.extend(labels.keys().copied());
    let mut ips: BTreeSet<String> = BTreeSet::new();
    ips.insert("127.0.0.1".to_owned());
    for ip in crate::netpro::collect_local_ips() {
        if !ip.contains(':') {
            ips.insert(ip);
        }
    }
    let tasks: Vec<(String, u16)> = ips
        .iter()
        .flat_map(|ip| candidates.iter().map(move |port| (ip.clone(), *port)))
        .collect();
    if tasks.is_empty() {
        return BTreeMap::new();
    }
    let next = AtomicUsize::new(0);
    let results: Mutex<BTreeMap<u16, Vec<String>>> = Mutex::new(BTreeMap::new());
    let workers = tasks.len().min(16);
    std::thread::scope(|scope| {
        for _ in 0..workers {
            scope.spawn(|| loop {
                let index = next.fetch_add(1, Ordering::Relaxed);
                if index >= tasks.len() {
                    break;
                }
                let (ip, port) = &tasks[index];
                if probe_port(ip, *port) {
                    results
                        .lock()
                        .unwrap()
                        .entry(*port)
                        .or_default()
                        .push(ip.clone());
                }
            });
        }
    });
    results
        .into_inner()
        .unwrap()
        .into_iter()
        .map(|(port, addresses)| {
            (
                port,
                PortEntry {
                    addresses,
                    pids: Vec::new(),
                },
            )
        })
        .collect()
}

fn probe_port(ip: &str, port: u16) -> bool {
    let Ok(mut addresses) = (ip, port).to_socket_addrs() else {
        return false;
    };
    let Some(address) = addresses.next() else {
        return false;
    };
    TcpStream::connect_timeout(&address, Duration::from_millis(300)).is_ok()
}

pub fn start_scan(tx: Sender<WorkerMsg>) {
    std::thread::spawn(move || {
        let _ = tx.send(WorkerMsg::SecurityScan(detect_firewall()));
    });
}

/// 通过 NetSecurity 模块读取域/专用/公用三个防火墙配置。
fn detect_firewall() -> String {
    let script = "$p = Get-NetFirewallProfile -ErrorAction SilentlyContinue; \
                  if (-not $p) { 'unknown' } \
                  elseif (($p | Where-Object { -not $_.Enabled }).Count -eq 0) { 'on' } \
                  elseif (($p | Where-Object { $_.Enabled }).Count -eq 0) { 'off' } \
                  else { 'partial' }";
    let mut command = Command::new("powershell");
    command.args(["-NoProfile", "-NonInteractive", "-Command", script]);
    hide_window(&mut command);
    match command.output() {
        Ok(output) => match String::from_utf8_lossy(&output.stdout).trim() {
            "on" => "on",
            "off" => "off",
            "partial" => "partial",
            _ => "unknown",
        }
        .to_owned(),
        Err(_) => "unknown".to_owned(),
    }
}

#[cfg(windows)]
fn hide_window(command: &mut Command) {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    command.creation_flags(CREATE_NO_WINDOW);
}

#[cfg(not(windows))]
fn hide_window(_command: &mut Command) {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_rows_with_listening_first_and_labels() {
        let mut ports = BTreeMap::new();
        ports.insert(
            8080,
            PortEntry {
                addresses: vec!["0.0.0.0".to_owned()],
                pids: vec![4321],
            },
        );
        let labels = platform_labels("8080", "8443", "2121", "8080", "8081");
        assert_eq!(labels.get(&8080).map(String::as_str), Some("本程序 · HTTP 服务"));
        assert_eq!(labels.get(&8443).map(String::as_str), Some("本程序 · HTTPS 服务"));

        let mut names = HashMap::new();
        names.insert(4321u32, "xiaosi.exe".to_owned());
        let rows = build_rows(false, &ports, &labels, &names, 9999);
        assert!(rows[0].listening);
        assert_eq!(rows[0].port, 8080);
        assert_eq!(rows[0].service, "本程序 · HTTP 服务");
        assert_eq!(rows[0].process, "xiaosi.exe (PID 4321)");
        assert!(rows.iter().any(|row| !row.listening && row.port == 22));

        let all = build_rows(true, &ports, &labels, &names, 9999);
        assert!(all.len() >= rows.len());
    }

    #[test]
    fn describes_own_process_and_unknown_services() {
        let labels = BTreeMap::new();
        let mut names = HashMap::new();
        names.insert(77u32, "demo.exe".to_owned());
        assert_eq!(
            describe_service(65000, &[77], &names, &labels, 77),
            "本程序服务（未登记端口）"
        );
        assert_eq!(describe_service(65000, &[77], &names, &labels, 1), "demo.exe 监听");
        assert_eq!(describe_service(65001, &[], &names, &labels, 1), "未知服务");
        assert_eq!(known_service(443), Some("HTTPS"));
    }

    #[test]
    fn enumerates_system_listeners_when_available() {
        // 在 Windows 上至少应能看到一些系统监听端口；若枚举失败则跳过。
        if let Ok(ports) = collect_listening_ports() {
            assert!(!ports.is_empty());
            for (port, entry) in ports {
                assert!(port > 0);
                assert!(!entry.addresses.is_empty());
            }
        }
    }
}
