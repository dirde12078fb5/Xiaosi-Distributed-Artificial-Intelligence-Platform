// SPDX-License-Identifier: MIT
// Copyright (c) 2026 小思分布式人工智能平台
use crate::app::WorkerMsg;
use serde_json::Value;
use std::path::PathBuf;
use std::process::Command;
use std::sync::mpsc::Sender;

#[derive(Clone, Default)]
pub struct StartupRow {
    pub name: String,
    pub command: String,
    pub location: String,
    pub source: String,
}

#[derive(Default)]
pub struct StartupState {
    pub rows: Vec<StartupRow>,
    pub loading: bool,
    pub loaded_once: bool,
    pub selected: Option<usize>,
}

/// 后台采集启动项：注册表 Run 键 + 用户 / 公共启动文件夹。
pub fn refresh_startup(tx: Sender<WorkerMsg>) {
    std::thread::spawn(move || {
        let mut rows: Vec<StartupRow> = Vec::new();

        // 注册表输出统一走 UTF-8，避免中文命令与名称乱码
        let script = r#"[Console]::OutputEncoding=[Text.Encoding]::UTF8;
$paths=@(
[pscustomobject]@{P='HKCU:\Software\Microsoft\Windows\CurrentVersion\Run';L='当前用户'},
[pscustomobject]@{P='HKLM:\Software\Microsoft\Windows\CurrentVersion\Run';L='所有用户'},
[pscustomobject]@{P='HKLM:\Software\WOW6432Node\Microsoft\Windows\CurrentVersion\Run';L='所有用户 (32 位)'});
$out=@();
foreach($item in $paths){
  if(Test-Path $item.P){
    (Get-ItemProperty $item.P).PSObject.Properties |
      Where-Object { $_.Name -notlike 'PS*' } |
      ForEach-Object { $out += [pscustomobject]@{Name=$_.Name; Command=[string]$_.Value; Location=$item.L} }
  }
}
@($out) | ConvertTo-Json -Compress"#;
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
        if let Ok(output) = command.output() {
            if output.status.success() {
                let text = String::from_utf8_lossy(&output.stdout);
                if let Ok(value) = serde_json::from_str::<Value>(text.trim()) {
                    let items: Vec<&Value> = match &value {
                        Value::Array(items) => items.iter().collect(),
                        Value::Object(_) => vec![&value],
                        _ => Vec::new(),
                    };
                    for item in items {
                        let name = item
                            .get("Name")
                            .and_then(|value| value.as_str())
                            .unwrap_or_default()
                            .to_owned();
                        if name.is_empty() {
                            continue;
                        }
                        rows.push(StartupRow {
                            name,
                            command: item
                                .get("Command")
                                .and_then(|value| value.as_str())
                                .unwrap_or_default()
                                .to_owned(),
                            location: item
                                .get("Location")
                                .and_then(|value| value.as_str())
                                .unwrap_or_default()
                                .to_owned(),
                            source: "注册表".to_owned(),
                        });
                    }
                }
            }
        }

        let mut folders: Vec<(String, &str)> = Vec::new();
        if let Some(appdata) = std::env::var_os("APPDATA") {
            let path = PathBuf::from(appdata)
                .join(r"Microsoft\Windows\Start Menu\Programs\Startup");
            folders.push((path.display().to_string(), "当前用户"));
        }
        if let Some(program_data) = std::env::var_os("ProgramData") {
            let path = PathBuf::from(program_data)
                .join(r"Microsoft\Windows\Start Menu\Programs\Startup");
            folders.push((path.display().to_string(), "所有用户"));
        }
        for (folder, label) in folders {
            let Ok(entries) = std::fs::read_dir(&folder) else {
                continue;
            };
            for entry in entries.flatten() {
                let name = entry.file_name().to_string_lossy().to_string();
                if name.eq_ignore_ascii_case("desktop.ini") {
                    continue;
                }
                rows.push(StartupRow {
                    name,
                    command: entry.path().display().to_string(),
                    location: label.to_owned(),
                    source: "启动文件夹".to_owned(),
                });
            }
        }

        rows.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
        let _ = tx.send(WorkerMsg::StartupItems(rows));
    });
}

pub fn user_startup_folder() -> PathBuf {
    std::env::var_os("APPDATA")
        .map(|appdata| {
            PathBuf::from(appdata).join(r"Microsoft\Windows\Start Menu\Programs\Startup")
        })
        .unwrap_or_else(|| PathBuf::from("."))
}

pub fn open_path(path: &PathBuf, directory: bool) {
    let mut command = Command::new("explorer");
    if directory {
        command.arg(path);
    } else {
        command.arg("/select,").arg(path);
    }
    hide_window(&mut command);
    let _ = command.spawn();
}

#[cfg(windows)]
fn hide_window(command: &mut Command) {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    command.creation_flags(CREATE_NO_WINDOW);
}

#[cfg(not(windows))]
fn hide_window(_command: &mut Command) {}
