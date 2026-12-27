// SPDX-License-Identifier: MIT
// Copyright (c) 2026 小思分布式人工智能平台
use crate::app::WorkerMsg;
use serde::{Deserialize, Serialize};
use std::net::{TcpStream, ToSocketAddrs};
use std::path::PathBuf;
use std::process::Command;
use std::sync::mpsc::Sender;
use std::time::{Duration, Instant};

#[derive(Clone, Serialize, Deserialize, Default)]
pub struct RemoteServer {
    pub name: String,
    pub host: String,
    pub port: u16,
    pub username: String,
    pub password: String,
    pub status: String,
    pub last_check: String,
}

#[derive(Default)]
pub struct RemoteState {
    pub servers: Vec<RemoteServer>,
    pub selected: Option<usize>,
    pub output: Vec<String>,
    pub form_name: String,
    pub form_host: String,
    pub form_port: String,
    pub form_user: String,
    pub form_password: String,
    pub command: String,
    pub checking: bool,
    pub loaded_once: bool,
}

pub fn servers_path() -> PathBuf {
    crate::config::config_dir().join("remote_servers.json")
}

pub fn load_servers() -> Vec<RemoteServer> {
    std::fs::read_to_string(servers_path())
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

pub fn save_servers(servers: &[RemoteServer]) {
    if let Ok(text) = serde_json::to_string_pretty(servers) {
        let _ = std::fs::create_dir_all(crate::config::config_dir());
        let _ = std::fs::write(servers_path(), text);
    }
}

/// 后台检查服务器 TCP 端口连通性与延迟。
pub fn check_servers(tx: Sender<WorkerMsg>, mut servers: Vec<RemoteServer>) {
    std::thread::spawn(move || {
        for server in &mut servers {
            let address = format!("{}:{}", server.host.trim(), server.port);
            let mut ok = false;
            if let Ok(mut addresses) = address.to_socket_addrs() {
                if let Some(socket) = addresses.next() {
                    let start = Instant::now();
                    if TcpStream::connect_timeout(&socket, Duration::from_secs(2)).is_ok() {
                        ok = true;
                        let latency = start.elapsed().as_millis();
                        server.status = format!("在线 · {} ms", latency);
                    }
                }
            }
            if !ok {
                server.status = "离线".to_owned();
            }
            server.last_check = crate::nas::now_hms_public();
        }
        let _ = tx.send(WorkerMsg::RemoteServers(servers));
    });
}

fn has_program(name: &str) -> bool {
    std::env::var_os("PATH")
        .map(|paths| {
            std::env::split_paths(&paths).any(|dir| {
                dir.join(format!("{}.exe", name)).exists() || dir.join(name).exists()
            })
        })
        .unwrap_or(false)
}

fn ssh_command(server: &RemoteServer, command: &str) -> Command {
    let mut process = Command::new("ssh");
    process.args([
        "-o",
        "BatchMode=yes",
        "-o",
        "StrictHostKeyChecking=accept-new",
        "-o",
        "ConnectTimeout=6",
        "-p",
        &server.port.to_string(),
        &format!("{}@{}", server.username, server.host),
        command,
    ]);
    process
}

/// 后台执行远程命令：优先使用 SSH 密钥；配置了密码且存在 plink 时使用 plink。
pub fn execute_command(
    tx: Sender<WorkerMsg>,
    server: RemoteServer,
    command: String,
    tag: String,
) {
    std::thread::spawn(move || {
        let _ = tx.send(WorkerMsg::RemoteOutput(format!(
            ">>> [{}] {}",
            tag, command
        )));
        let mut process = if !server.password.trim().is_empty() && has_program("plink") {
            let mut plink = Command::new("plink");
            plink.args([
                "-ssh",
                "-batch",
                "-P",
                &server.port.to_string(),
                "-l",
                &server.username,
                "-pw",
                &server.password,
                &server.host,
                &command,
            ]);
            plink
        } else {
            if !server.password.trim().is_empty() {
                let _ = tx.send(WorkerMsg::RemoteOutput(
                    "[提示] 密码认证需要 plink.exe，当前改用 SSH 密钥认证；如未配置密钥请在终端中手动连接一次。"
                        .to_owned(),
                ));
            }
            ssh_command(&server, &command)
        };
        hide_window(&mut process);
        match process.output() {
            Ok(output) => {
                let stdout = String::from_utf8_lossy(&output.stdout);
                let stderr = String::from_utf8_lossy(&output.stderr);
                for line in stdout.lines().chain(stderr.lines()) {
                    let _ = tx.send(WorkerMsg::RemoteOutput(line.to_owned()));
                }
                let _ = tx.send(WorkerMsg::RemoteOutput(format!(
                    "[{}] 退出码 {}",
                    if output.status.success() { "OK" } else { "FAIL" },
                    output.status.code().unwrap_or(-1)
                )));
            }
            Err(error) => {
                let _ = tx.send(WorkerMsg::RemoteOutput(format!("[FAIL] {}", error)));
            }
        }
        let _ = tx.send(WorkerMsg::RemoteOutput("=".repeat(56)));
    });
}

pub fn metrics(tx: Sender<WorkerMsg>, server: RemoteServer) {
    execute_command(
        tx,
        server,
        "uname -a; uptime; free -m; df -h /".to_owned(),
        "系统指标".to_owned(),
    );
}

/// 打开独立 SSH 终端窗口（密码在终端内交互输入）。
pub fn open_terminal(server: &RemoteServer) -> Result<(), String> {
    let script = format!(
        "Start-Process ssh -ArgumentList @('-p','{}','{}@{}')",
        server.port, server.username, server.host
    );
    let mut process = Command::new("powershell");
    process.args(["-NoProfile", "-NonInteractive", "-Command", &script]);
    hide_window(&mut process);
    process
        .spawn()
        .map(|_| ())
        .map_err(|error| format!("打开终端失败：{}", error))
}

#[cfg(windows)]
fn hide_window(command: &mut Command) {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    command.creation_flags(CREATE_NO_WINDOW);
}

#[cfg(not(windows))]
fn hide_window(_command: &mut Command) {}
