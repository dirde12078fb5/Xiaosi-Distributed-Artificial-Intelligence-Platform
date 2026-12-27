// SPDX-License-Identifier: MIT
// Copyright (c) 2026 小思分布式人工智能平台
use crate::app::WorkerMsg;
use serde_json::Value;
use std::process::Command;
use std::sync::mpsc::Sender;

#[derive(Clone, Default)]
pub struct ServiceRow {
    pub name: String,
    pub display: String,
    pub state: String,
    pub start_mode: String,
}

#[derive(Default)]
pub struct ServicesState {
    pub rows: Vec<ServiceRow>,
    pub loading: bool,
    pub loaded_once: bool,
    pub filter: String,
    pub selected: Option<String>,
}

/// 后台枚举 Windows 服务：单次 PowerShell CIM 查询，避免逐服务阻塞界面。
pub fn refresh_services(tx: Sender<WorkerMsg>) {
    std::thread::spawn(move || {
        let script = "[Console]::OutputEncoding=[Text.Encoding]::UTF8; \
                      @(Get-CimInstance Win32_Service | Select-Object Name,DisplayName,State,StartMode) \
                      | ConvertTo-Json -Compress";
        let mut command = Command::new("powershell");
        command.args([
            "-NoProfile",
            "-NonInteractive",
            "-ExecutionPolicy",
            "Bypass",
            "-Command",
            script,
        ]);
        hide_window(&mut command);
        match command.output() {
            Ok(output) if output.status.success() => {
                let text = String::from_utf8_lossy(&output.stdout);
                let rows = parse_rows(text.trim());
                if rows.is_empty() {
                    let _ = tx.send(WorkerMsg::ServiceActionDone(
                        "服务列表为空或读取失败".to_owned(),
                    ));
                } else {
                    let _ = tx.send(WorkerMsg::Services(rows));
                }
            }
            Ok(output) => {
                let detail = String::from_utf8_lossy(&output.stderr);
                let _ = tx.send(WorkerMsg::ServiceActionDone(format!(
                    "读取服务失败：{}",
                    truncate(detail.trim(), 200)
                )));
            }
            Err(error) => {
                let _ = tx.send(WorkerMsg::ServiceActionDone(format!(
                    "读取服务失败：{}",
                    error
                )));
            }
        }
    });
}

/// 启动 / 停止服务，结果通过 WorkerMsg 回传后再刷新列表。
pub fn control_service(tx: Sender<WorkerMsg>, name: String, start: bool) {
    std::thread::spawn(move || {
        let mut command = Command::new("sc.exe");
        command.args([if start { "start" } else { "stop" }, &name]);
        hide_window(&mut command);
        match command.output() {
            Ok(output) => {
                if output.status.success() {
                    let _ = tx.send(WorkerMsg::ServiceActionDone(format!(
                        "{}成功：{}",
                        if start { "启动" } else { "停止" },
                        name
                    )));
                } else {
                    let stdout = String::from_utf8_lossy(&output.stdout);
                    let stderr = String::from_utf8_lossy(&output.stderr);
                    let detail = if stderr.trim().is_empty() {
                        stdout.trim()
                    } else {
                        stderr.trim()
                    };
                    let _ = tx.send(WorkerMsg::ServiceActionDone(format!(
                        "{}失败：{} · {}",
                        if start { "启动" } else { "停止" },
                        name,
                        truncate(detail, 200)
                    )));
                }
            }
            Err(error) => {
                let _ = tx.send(WorkerMsg::ServiceActionDone(format!(
                    "{}失败：{} · {}",
                    if start { "启动" } else { "停止" },
                    name,
                    error
                )));
            }
        }
    });
}

fn parse_rows(text: &str) -> Vec<ServiceRow> {
    let Ok(value) = serde_json::from_str::<Value>(text) else {
        return Vec::new();
    };
    let items: Vec<&Value> = match &value {
        Value::Array(items) => items.iter().collect(),
        Value::Object(_) => vec![&value],
        _ => Vec::new(),
    };
    let mut rows: Vec<ServiceRow> = items
        .iter()
        .map(|item| ServiceRow {
            name: string_field(item, "Name"),
            display: string_field(item, "DisplayName"),
            state: state_text(&string_field(item, "State")),
            start_mode: start_mode_text(&string_field(item, "StartMode")),
        })
        .filter(|row| !row.name.is_empty())
        .collect();
    rows.sort_by(|a, b| a.display.to_lowercase().cmp(&b.display.to_lowercase()));
    rows
}

fn string_field(value: &Value, key: &str) -> String {
    value
        .get(key)
        .and_then(|item| item.as_str())
        .unwrap_or_default()
        .to_owned()
}

fn state_text(raw: &str) -> String {
    let key = raw.trim().to_lowercase().replace(' ', "_");
    match key.as_str() {
        "running" => "运行中".to_owned(),
        "stopped" => "已停止".to_owned(),
        "paused" => "已暂停".to_owned(),
        "start_pending" => "正在启动".to_owned(),
        "stop_pending" => "正在停止".to_owned(),
        "continue_pending" => "正在继续".to_owned(),
        "pause_pending" => "正在暂停".to_owned(),
        "" => "—".to_owned(),
        _ => raw.to_owned(),
    }
}

fn start_mode_text(raw: &str) -> String {
    match raw.trim().to_lowercase().as_str() {
        "auto" | "automatic" => "自动".to_owned(),
        "manual" => "手动".to_owned(),
        "disabled" => "已禁用".to_owned(),
        "" => "—".to_owned(),
        _ => raw.to_owned(),
    }
}

fn truncate(text: &str, limit: usize) -> String {
    let cleaned = text.replace('\n', " ").trim().to_owned();
    if cleaned.chars().count() <= limit {
        cleaned
    } else {
        let head: String = cleaned.chars().take(limit).collect();
        format!("{}…", head)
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
