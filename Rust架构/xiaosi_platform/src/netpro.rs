// SPDX-License-Identifier: MIT
// Copyright (c) 2026 小思分布式人工智能平台
use crate::app::WorkerMsg;
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream, ToSocketAddrs};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Sender;
use std::sync::Arc;
use std::time::Duration;

pub struct HttpServer {
    stop: Arc<AtomicBool>,
    pub addr: String,
}

impl HttpServer {
    pub fn stop(&self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ServiceKind {
    Http,
    Https,
    Ftp,
    P2p,
}

impl ServiceKind {
    pub const ALL: [ServiceKind; 4] = [
        ServiceKind::Http,
        ServiceKind::Https,
        ServiceKind::Ftp,
        ServiceKind::P2p,
    ];

    pub fn label(self) -> &'static str {
        match self {
            ServiceKind::Http => "HTTP",
            ServiceKind::Https => "HTTPS",
            ServiceKind::Ftp => "FTP",
            ServiceKind::P2p => "P2P",
        }
    }
}

pub struct P2pServer {
    stop: Arc<AtomicBool>,
    pub addr: String,
}

impl P2pServer {
    pub fn stop(&self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

/// P2P 组网：监听组网端口，记录客户端接入，供另一端做连通性验证。
pub fn start_p2p(tx: Sender<WorkerMsg>, ip: String, port: u16) -> Result<P2pServer, String> {
    let listener = TcpListener::bind((ip.as_str(), port))
        .map_err(|error| format!("P2P 端口绑定失败：{}", error))?;
    let _ = listener.set_nonblocking(true);
    let stop = Arc::new(AtomicBool::new(false));
    let flag = stop.clone();
    let bind_ip = ip.clone();
    let thread_tx = tx.clone();
    std::thread::spawn(move || {
        let _ = thread_tx.send(WorkerMsg::NetProLog(format!(
            "P2P 组网服务已启动：{}:{}",
            bind_ip, port
        )));
        while !flag.load(Ordering::Relaxed) {
            match listener.accept() {
                Ok((stream, peer)) => {
                    let _ = thread_tx.send(WorkerMsg::NetProLog(format!(
                        "[P2P] 客户端接入 {}:{}",
                        peer.ip(),
                        peer.port()
                    )));
                    drop(stream);
                }
                Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                    std::thread::sleep(Duration::from_millis(80));
                }
                Err(_) => break,
            }
        }
        let _ = thread_tx.send(WorkerMsg::NetProLog(format!(
            "P2P 组网服务已停止：{}:{}",
            bind_ip, port
        )));
    });
    Ok(P2pServer {
        stop,
        addr: format!("p2p://{}:{}", ip, port),
    })
}

/// 连通性测试：连接目标组网端口并写入运行日志。
pub fn connect_p2p(tx: Sender<WorkerMsg>, target: String, port: u16) {
    std::thread::spawn(move || {
        let address = format!("{}:{}", target.trim(), port);
        let socket = address
            .to_socket_addrs()
            .ok()
            .and_then(|mut addresses| addresses.next());
        let ok = socket
            .map(|socket| TcpStream::connect_timeout(&socket, Duration::from_secs(3)).is_ok())
            .unwrap_or(false);
        let _ = tx.send(WorkerMsg::NetProLog(if ok {
            format!("[P2P] √ 已连接 {}", address)
        } else {
            format!("[P2P] × 连接失败 {}", address)
        }));
    });
}

pub struct NetProState {
    pub local_ips: Vec<String>,
    pub public_ip: String,
    pub public_ip_loading: bool,
    pub intranet_ip: String,
    pub extranet_ip: String,
    pub shared_dir: String,
    pub http_port_intra: String,
    pub http_port_extra: String,
    pub https_port_intra: String,
    pub https_port_extra: String,
    pub ftp_port_intra: String,
    pub ftp_port_extra: String,
    pub p2p_port_intra: String,
    pub p2p_port_extra: String,
    pub p2p_target_intra: String,
    pub p2p_target_extra: String,
    pub http_intra: Option<HttpServer>,
    pub http_extra: Option<HttpServer>,
    pub https_intra: Option<crate::nas::NasServer>,
    pub https_extra: Option<crate::nas::NasServer>,
    pub ftp_intra: Option<crate::ftp::FtpServer>,
    pub ftp_extra: Option<crate::ftp::FtpServer>,
    pub p2p_intra: Option<P2pServer>,
    pub p2p_extra: Option<P2pServer>,
    pub logs: VecDeque<String>,
}

impl Default for NetProState {
    fn default() -> Self {
        let dir = std::env::current_dir()
            .map(|path| path.display().to_string())
            .unwrap_or_default();
        Self {
            local_ips: Vec::new(),
            public_ip: String::new(),
            public_ip_loading: false,
            intranet_ip: String::new(),
            extranet_ip: String::new(),
            shared_dir: dir,
            http_port_intra: "8080".to_owned(),
            http_port_extra: "8081".to_owned(),
            https_port_intra: "8443".to_owned(),
            https_port_extra: "8444".to_owned(),
            ftp_port_intra: "2121".to_owned(),
            ftp_port_extra: "2122".to_owned(),
            p2p_port_intra: "20250".to_owned(),
            p2p_port_extra: "20251".to_owned(),
            p2p_target_intra: String::new(),
            p2p_target_extra: String::new(),
            http_intra: None,
            http_extra: None,
            https_intra: None,
            https_extra: None,
            ftp_intra: None,
            ftp_extra: None,
            p2p_intra: None,
            p2p_extra: None,
            logs: VecDeque::new(),
        }
    }
}

impl NetProState {
    pub fn log(&mut self, message: impl Into<String>) {
        let stamp = now_hms();
        self.logs.push_back(format!("[{}] {}", stamp, message.into()));
        while self.logs.len() > 500 {
            self.logs.pop_front();
        }
    }

    pub fn active_services(&self) -> Vec<String> {
        let mut active = Vec::new();
        if let Some(server) = &self.http_intra {
            active.push(format!("内网 HTTP · {}", server.addr));
        }
        if let Some(server) = &self.http_extra {
            active.push(format!("外网 HTTP · {}", server.addr));
        }
        if let Some(server) = &self.https_intra {
            active.push(format!("内网 HTTPS · {}", server.addr));
        }
        if let Some(server) = &self.https_extra {
            active.push(format!("外网 HTTPS · {}", server.addr));
        }
        if let Some(server) = &self.ftp_intra {
            active.push(format!("内网 FTP · {}", server.addr));
        }
        if let Some(server) = &self.ftp_extra {
            active.push(format!("外网 FTP · {}", server.addr));
        }
        if let Some(server) = &self.p2p_intra {
            active.push(format!("内网 P2P · {}", server.addr));
        }
        if let Some(server) = &self.p2p_extra {
            active.push(format!("外网 P2P · {}", server.addr));
        }
        active
    }
}

#[derive(Serialize, Deserialize, Default)]
pub struct NetProConfig {
    pub shared_dir: String,
    pub http_port_intra: String,
    pub http_port_extra: String,
    pub https_port_intra: String,
    pub https_port_extra: String,
    pub ftp_port_intra: String,
    pub ftp_port_extra: String,
    pub p2p_port_intra: String,
    pub p2p_port_extra: String,
    pub p2p_target_intra: String,
    pub p2p_target_extra: String,
    pub intranet_ip: String,
    pub extranet_ip: String,
}

pub fn config_path() -> PathBuf {
    crate::config::config_dir().join("network_pro.json")
}

pub fn save_config(state: &NetProState) {
    let config = NetProConfig {
        shared_dir: state.shared_dir.clone(),
        http_port_intra: state.http_port_intra.clone(),
        http_port_extra: state.http_port_extra.clone(),
        https_port_intra: state.https_port_intra.clone(),
        https_port_extra: state.https_port_extra.clone(),
        ftp_port_intra: state.ftp_port_intra.clone(),
        ftp_port_extra: state.ftp_port_extra.clone(),
        p2p_port_intra: state.p2p_port_intra.clone(),
        p2p_port_extra: state.p2p_port_extra.clone(),
        p2p_target_intra: state.p2p_target_intra.clone(),
        p2p_target_extra: state.p2p_target_extra.clone(),
        intranet_ip: state.intranet_ip.clone(),
        extranet_ip: state.extranet_ip.clone(),
    };
    if let Ok(text) = serde_json::to_string_pretty(&config) {
        let _ = std::fs::create_dir_all(crate::config::config_dir());
        let _ = std::fs::write(config_path(), text);
    }
}

pub fn load_config(state: &mut NetProState) -> bool {
    let Ok(text) = std::fs::read_to_string(config_path()) else {
        return false;
    };
    let Ok(config) = serde_json::from_str::<NetProConfig>(&text) else {
        return false;
    };
    if !config.shared_dir.is_empty() {
        state.shared_dir = config.shared_dir;
    }
    if !config.http_port_intra.is_empty() {
        state.http_port_intra = config.http_port_intra;
    }
    if !config.http_port_extra.is_empty() {
        state.http_port_extra = config.http_port_extra;
    }
    if !config.https_port_intra.is_empty() {
        state.https_port_intra = config.https_port_intra;
    }
    if !config.https_port_extra.is_empty() {
        state.https_port_extra = config.https_port_extra;
    }
    if !config.ftp_port_intra.is_empty() {
        state.ftp_port_intra = config.ftp_port_intra;
    }
    if !config.ftp_port_extra.is_empty() {
        state.ftp_port_extra = config.ftp_port_extra;
    }
    if !config.p2p_port_intra.is_empty() {
        state.p2p_port_intra = config.p2p_port_intra;
    }
    if !config.p2p_port_extra.is_empty() {
        state.p2p_port_extra = config.p2p_port_extra;
    }
    state.p2p_target_intra = config.p2p_target_intra;
    state.p2p_target_extra = config.p2p_target_extra;
    if !config.intranet_ip.is_empty() {
        state.intranet_ip = config.intranet_ip;
    }
    if !config.extranet_ip.is_empty() {
        state.extranet_ip = config.extranet_ip;
    }
    true
}

/// 本机 IPv4 列表：UDP 路由探测主地址 + ipconfig 解析全部网卡地址。
pub fn collect_local_ips() -> Vec<String> {
    let mut ips: Vec<String> = Vec::new();
    if let Ok(socket) = std::net::UdpSocket::bind("0.0.0.0:0") {
        if socket.connect("8.8.8.8:80").is_ok() {
            if let Ok(addr) = socket.local_addr() {
                let ip = addr.ip().to_string();
                if !ip.starts_with("0.0.0.0") {
                    ips.push(ip);
                }
            }
        }
    }
    let mut command = std::process::Command::new("ipconfig");
    hide_window(&mut command);
    if let Ok(output) = command.output() {
        let text = String::from_utf8_lossy(&output.stdout);
        for line in text.lines() {
            if !line.to_lowercase().contains("ipv4") {
                continue;
            }
            if let Some((_, value)) = line.split_once(':') {
                let candidate = value.trim();
                if candidate.parse::<std::net::Ipv4Addr>().is_ok()
                    && !candidate.starts_with("127.")
                    && !candidate.starts_with("169.254.")
                    && !ips.iter().any(|ip| ip == candidate)
                {
                    ips.push(candidate.to_owned());
                }
            }
        }
    }
    ips
}

pub fn fetch_public_ip(tx: Sender<WorkerMsg>) {
    std::thread::spawn(move || {
        let mut ip = String::new();
        if let Ok(response) = ureq::get("https://ipinfo.io/json")
            .timeout(Duration::from_secs(8))
            .call()
        {
            if let Ok(value) = response.into_json::<serde_json::Value>() {
                ip = value
                    .get("ip")
                    .and_then(|item| item.as_str())
                    .unwrap_or_default()
                    .to_owned();
            }
        }
        if ip.is_empty() {
            if let Ok(response) = ureq::get("https://api.ipify.org")
                .timeout(Duration::from_secs(8))
                .call()
            {
                if let Ok(text) = response.into_string() {
                    ip = text.trim().to_owned();
                }
            }
        }
        let _ = tx.send(WorkerMsg::PublicIp(if ip.is_empty() {
            "获取失败".to_owned()
        } else {
            ip
        }));
    });
}

pub fn start_http(
    tx: Sender<WorkerMsg>,
    ip: String,
    port: u16,
    root: PathBuf,
) -> Result<HttpServer, String> {
    let listener = TcpListener::bind((ip.as_str(), port))
        .map_err(|error| format!("端口绑定失败：{}", error))?;
    let _ = listener.set_nonblocking(true);
    let stop = Arc::new(AtomicBool::new(false));
    let flag = stop.clone();
    let bind_ip = ip.clone();
    let display_root = root.display().to_string();
    let thread_tx = tx.clone();
    std::thread::spawn(move || {
        let _ = thread_tx.send(WorkerMsg::NetProLog(format!(
            "HTTP 服务已启动：http://{}:{}/ · 目录 {}",
            bind_ip, port, display_root
        )));
        while !flag.load(Ordering::Relaxed) {
            match listener.accept() {
                Ok((stream, peer)) => {
                    let _ = stream.set_nonblocking(false);
                    let handler_tx = thread_tx.clone();
                    let handler_root = root.clone();
                    std::thread::spawn(move || {
                        handle_request(stream, peer, &handler_root, handler_tx);
                    });
                }
                Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                    std::thread::sleep(Duration::from_millis(80));
                }
                Err(_) => break,
            }
        }
        let _ = thread_tx.send(WorkerMsg::NetProLog(format!(
            "HTTP 服务已停止：http://{}:{}/",
            bind_ip, port
        )));
    });
    Ok(HttpServer {
        stop,
        addr: format!("http://{}:{}/", ip, port),
    })
}

fn handle_request(
    mut stream: TcpStream,
    peer: SocketAddr,
    root: &Path,
    tx: Sender<WorkerMsg>,
) {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
    let mut buffer = [0u8; 8192];
    let read = match stream.read(&mut buffer) {
        Ok(size) => size,
        Err(_) => return,
    };
    if read == 0 {
        return;
    }
    let request = String::from_utf8_lossy(&buffer[..read]);
    let Some(first_line) = request.lines().next() else {
        return;
    };
    let parts: Vec<&str> = first_line.split_whitespace().collect();
    if parts.len() < 2 {
        return;
    }
    let method = parts[0];
    let raw_path = parts[1];
    let path_only = raw_path.split('?').next().unwrap_or("/");
    let decoded = percent_decode(path_only);
    let relative = decoded.trim_start_matches('/');
    let target = if relative.is_empty() {
        root.to_path_buf()
    } else {
        root.join(relative)
    };
    let root_canon = root.canonicalize().unwrap_or_else(|_| root.to_path_buf());
    let resolved = target.canonicalize().unwrap_or_else(|_| target.clone());

    let is_head = method.eq_ignore_ascii_case("HEAD");
    let (status, content_type, body): (u16, &str, Vec<u8>) =
        if !resolved.starts_with(&root_canon) {
            (403, "text/plain; charset=utf-8", b"Forbidden".to_vec())
        } else if !method.eq_ignore_ascii_case("GET") && !is_head {
            (405, "text/plain; charset=utf-8", b"Method Not Allowed".to_vec())
        } else if resolved.is_dir() {
            (
                200,
                "text/html; charset=utf-8",
                directory_listing(&resolved).into_bytes(),
            )
        } else if resolved.is_file() {
            match std::fs::read(&resolved) {
                Ok(data) => (200, content_type_for(&resolved), data),
                Err(_) => (404, "text/plain; charset=utf-8", b"Not Found".to_vec()),
            }
        } else {
            (404, "text/plain; charset=utf-8", b"Not Found".to_vec())
        };

    let header = format!(
        "HTTP/1.1 {} {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        status,
        reason(status),
        content_type,
        body.len()
    );
    let _ = stream.write_all(header.as_bytes());
    if !is_head {
        let _ = stream.write_all(&body);
    }
    let _ = stream.flush();
    let _ = tx.send(WorkerMsg::NetProLog(format!(
        "{} {} {} → {}",
        peer.ip(),
        method,
        path_only,
        status
    )));
}

fn percent_decode(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%' && index + 2 < bytes.len() {
            let hex = &text[index + 1..index + 3];
            if let Ok(value) = u8::from_str_radix(hex, 16) {
                out.push(value);
                index += 3;
                continue;
            }
        }
        out.push(bytes[index]);
        index += 1;
    }
    String::from_utf8_lossy(&out).to_string()
}

fn directory_listing(dir: &Path) -> String {
    let mut entries: Vec<String> = Vec::new();
    if let Ok(read_dir) = std::fs::read_dir(dir) {
        for entry in read_dir.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            let suffix = if entry.path().is_dir() { "/" } else { "" };
            let href = name.replace(' ', "%20");
            entries.push(format!(
                "<li><a href=\"{}{}\">{}{}</a></li>",
                href, suffix, name, suffix
            ));
        }
    }
    entries.sort();
    format!(
        "<!doctype html><html><head><meta charset=\"utf-8\"><title>Index of {}</title></head>\
         <body><h3>Index of {}</h3><ul>{}</ul></body></html>",
        dir.display(),
        dir.display(),
        entries.join("")
    )
}

fn content_type_for(path: &Path) -> &'static str {
    match path
        .extension()
        .and_then(|ext| ext.to_str())
        .unwrap_or_default()
        .to_lowercase()
        .as_str()
    {
        "html" | "htm" => "text/html; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "js" => "application/javascript",
        "json" => "application/json",
        "txt" | "log" => "text/plain; charset=utf-8",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "svg" => "image/svg+xml",
        "ico" => "image/x-icon",
        "pdf" => "application/pdf",
        "mp4" => "video/mp4",
        "mp3" => "audio/mpeg",
        "zip" => "application/zip",
        "exe" => "application/octet-stream",
        _ => "application/octet-stream",
    }
}

fn reason(status: u16) -> &'static str {
    match status {
        200 => "OK",
        403 => "Forbidden",
        404 => "Not Found",
        405 => "Method Not Allowed",
        _ => "OK",
    }
}

#[cfg(windows)]
fn hide_window(command: &mut std::process::Command) {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    command.creation_flags(CREATE_NO_WINDOW);
}

#[cfg(not(windows))]
fn hide_window(_command: &mut std::process::Command) {}

#[cfg(windows)]
fn now_hms() -> String {
    #[repr(C)]
    struct SystemTime {
        year: u16,
        month: u16,
        day_of_week: u16,
        day: u16,
        hour: u16,
        minute: u16,
        second: u16,
        milliseconds: u16,
    }
    #[link(name = "kernel32")]
    extern "system" {
        fn GetLocalTime(time: *mut SystemTime);
    }
    let mut time = SystemTime {
        year: 0,
        month: 0,
        day_of_week: 0,
        day: 0,
        hour: 0,
        minute: 0,
        second: 0,
        milliseconds: 0,
    };
    unsafe { GetLocalTime(&mut time) };
    format!("{:02}:{:02}:{:02}", time.hour, time.minute, time.second)
}

#[cfg(not(windows))]
fn now_hms() -> String {
    String::new()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn http_server_serves_file() {
        let dir = std::env::temp_dir().join("xiaosi_netpro_test");
        let _ = std::fs::create_dir_all(&dir);
        std::fs::write(dir.join("hello.txt"), "hello").unwrap();

        let probe = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = probe.local_addr().unwrap().port();
        drop(probe);

        let (tx, _rx) = std::sync::mpsc::channel();
        let server = start_http(tx, "127.0.0.1".to_owned(), port, dir.clone()).unwrap();
        std::thread::sleep(Duration::from_millis(250));
        let body = ureq::get(&format!("http://127.0.0.1:{}/hello.txt", port))
            .timeout(Duration::from_secs(5))
            .call()
            .unwrap()
            .into_string()
            .unwrap();
        assert_eq!(body, "hello");
        server.stop();
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn p2p_listens_logs_and_connects() {
        let (tx, rx) = std::sync::mpsc::channel();
        let probe = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = probe.local_addr().unwrap().port();
        drop(probe);
        let server = start_p2p(tx.clone(), "127.0.0.1".to_owned(), port).unwrap();
        std::thread::sleep(Duration::from_millis(150));
        connect_p2p(tx.clone(), "127.0.0.1".to_owned(), port);

        let mut lines: Vec<String> = Vec::new();
        let deadline = std::time::Instant::now() + Duration::from_secs(4);
        while std::time::Instant::now() < deadline {
            match rx.recv_timeout(Duration::from_millis(200)) {
                Ok(WorkerMsg::NetProLog(line)) => {
                    lines.push(line);
                    let connected = lines.iter().any(|item| item.contains("√ 已连接"));
                    let accepted = lines.iter().any(|item| item.contains("客户端接入"));
                    if connected && accepted {
                        break;
                    }
                }
                Ok(_) => {}
                Err(_) => continue,
            }
        }
        server.stop();
        assert!(lines.iter().any(|line| line.contains("P2P 组网服务已启动")));
        assert!(lines.iter().any(|line| line.contains("客户端接入")));
        assert!(lines.iter().any(|line| line.contains("√ 已连接")));
    }
}
