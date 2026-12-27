// SPDX-License-Identifier: MIT
// Copyright (c) 2026 小思分布式人工智能平台
use crate::app::WorkerMsg;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc::Sender;

#[derive(Default)]
pub struct BackupState {
    pub src: String,
    pub dst: String,
    pub restore_file: String,
    pub log: Vec<String>,
    pub busy: bool,
}

impl BackupState {
    pub fn new() -> Self {
        let home = crate::file_manager::home_dir();
        Self {
            src: home.to_string_lossy().into_owned(),
            dst: home
                .join("xiaosi_backups")
                .to_string_lossy()
                .into_owned(),
            restore_file: String::new(),
            log: Vec::new(),
            busy: false,
        }
    }

    pub fn push_log(&mut self, line: String) {
        self.log.push(line);
        while self.log.len() > 500 {
            self.log.remove(0);
        }
    }
}

pub fn log_line(message: impl AsRef<str>) -> String {
    format!(
        "[{}] {}",
        crate::nas::now_hms_public(),
        message.as_ref()
    )
}

/// 与原版命名一致：目录名_年月日_时分秒.zip
pub fn backup_zip_name(src: &Path, dst: &Path) -> PathBuf {
    let name = src
        .file_name()
        .map(|value| value.to_string_lossy().into_owned())
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| "backup".to_owned());
    dst.join(format!("{}_{}.zip", name, now_stamp()))
}

pub fn start_backup(tx: Sender<WorkerMsg>, src: String, dst: String) {
    std::thread::spawn(move || {
        let src_path = PathBuf::from(&src);
        let dst_path = PathBuf::from(&dst);
        let _ = tx.send(WorkerMsg::BackupLog(log_line(format!("开始备份: {}", src))));
        if let Err(error) = std::fs::create_dir_all(&dst_path) {
            let _ = tx.send(WorkerMsg::BackupLog(log_line(format!(
                "× 备份失败: {}",
                error
            ))));
            let _ = tx.send(WorkerMsg::BackupDone);
            return;
        }
        let zip = backup_zip_name(&src_path, &dst_path);
        match archive(&src_path, &zip) {
            Ok(()) => {
                let _ = tx.send(WorkerMsg::BackupLog(log_line(format!(
                    "√ 备份完成: {}",
                    zip.display()
                ))));
                if let Ok(meta) = std::fs::metadata(&zip) {
                    let _ = tx.send(WorkerMsg::BackupLog(log_line(format!(
                        "  文件大小: {}",
                        crate::file_manager::format_size(meta.len())
                    ))));
                }
            }
            Err(message) => {
                let _ = tx.send(WorkerMsg::BackupLog(log_line(format!(
                    "× 备份失败: {}",
                    message
                ))));
            }
        }
        let _ = tx.send(WorkerMsg::BackupDone);
    });
}

pub fn start_restore(tx: Sender<WorkerMsg>, zip: String, target: String) {
    std::thread::spawn(move || {
        let zip_path = PathBuf::from(&zip);
        let target_path = PathBuf::from(&target);
        let _ = tx.send(WorkerMsg::BackupLog(log_line(format!(
            "开始还原: {}",
            zip
        ))));
        match extract(&zip_path, &target_path) {
            Ok(()) => {
                let _ = tx.send(WorkerMsg::BackupLog(log_line(format!(
                    "√ 还原完成: {}",
                    target
                ))));
            }
            Err(message) => {
                let _ = tx.send(WorkerMsg::BackupLog(log_line(format!(
                    "× 还原失败: {}",
                    message
                ))));
            }
        }
        let _ = tx.send(WorkerMsg::BackupDone);
    });
}

/// 使用系统自带 bsdtar 打包 ZIP，避免引入额外压缩依赖，且没有 2GB 限制。
fn archive(src: &Path, zip: &Path) -> Result<(), String> {
    if !src.is_dir() {
        return Err("备份源必须是存在的目录".to_owned());
    }
    let output = hidden_command(&tar_exe())
        .args(["-a", "-c", "-f"])
        .arg(zip)
        .arg("-C")
        .arg(src)
        .arg(".")
        .output()
        .map_err(|error| format!("无法启动打包程序：{}", error))?;
    if !output.status.success() {
        return Err(format!(
            "打包失败：{}",
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    if !zip.exists() {
        return Err("未生成 ZIP 文件".to_owned());
    }
    Ok(())
}

fn extract(zip: &Path, target: &Path) -> Result<(), String> {
    if !zip.is_file() {
        return Err("备份文件不存在".to_owned());
    }
    std::fs::create_dir_all(target).map_err(|error| format!("创建还原目录失败：{}", error))?;
    let output = hidden_command(&tar_exe())
        .args(["-x", "-f"])
        .arg(zip)
        .arg("-C")
        .arg(target)
        .output()
        .map_err(|error| format!("无法启动解压程序：{}", error))?;
    if !output.status.success() {
        return Err(format!(
            "解压失败：{}",
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    Ok(())
}

fn tar_exe() -> PathBuf {
    let system = PathBuf::from("C:\\Windows\\System32\\tar.exe");
    if system.exists() {
        system
    } else {
        PathBuf::from("tar")
    }
}

/// 目录选择对话框（PowerShell + WinForms，表现形式与原版一致）。
pub fn pick_directory(title: &str, initial: &str) -> Option<String> {
    let title = escape_ps(title);
    let initial = escape_ps(initial);
    let script = format!(
        "Add-Type -AssemblyName System.Windows.Forms | Out-Null; \
         $d = New-Object System.Windows.Forms.FolderBrowserDialog; \
         $d.Description = '{}'; \
         if ('{}' -ne '') {{ $d.SelectedPath = '{}' }}; \
         if ($d.ShowDialog() -eq [System.Windows.Forms.DialogResult]::OK) {{ [Console]::Out.Write($d.SelectedPath) }}",
        title, initial, initial
    );
    let output = hidden_command_str("powershell")
        .args(["-NoProfile", "-Sta", "-Command", &script])
        .output()
        .ok()?;
    let text = String::from_utf8_lossy(&output.stdout).trim().to_owned();
    if text.is_empty() {
        None
    } else {
        Some(text)
    }
}

/// ZIP 文件选择对话框，仅筛选 zip 与所有文件。
pub fn pick_backup_file(title: &str, initial_dir: &str) -> Option<String> {
    let title = escape_ps(title);
    let initial = escape_ps(initial_dir);
    let script = format!(
        "Add-Type -AssemblyName System.Windows.Forms | Out-Null; \
         $d = New-Object System.Windows.Forms.OpenFileDialog; \
         $d.Title = '{}'; \
         $d.Filter = 'ZIP 备份|*.zip|所有文件|*.*'; \
         if ('{}' -ne '' -and (Test-Path '{}')) {{ $d.InitialDirectory = '{}' }}; \
         if ($d.ShowDialog() -eq [System.Windows.Forms.DialogResult]::OK) {{ [Console]::Out.Write($d.FileName) }}",
        title, initial, initial, initial
    );
    let output = hidden_command_str("powershell")
        .args(["-NoProfile", "-Sta", "-Command", &script])
        .output()
        .ok()?;
    let text = String::from_utf8_lossy(&output.stdout).trim().to_owned();
    if text.is_empty() {
        None
    } else {
        Some(text)
    }
}

fn escape_ps(value: &str) -> String {
    value.replace('\'', "''")
}

fn hidden_command(program: &Path) -> Command {
    let mut command = Command::new(program);
    hide_window(&mut command);
    command.stdout(Stdio::piped()).stderr(Stdio::piped());
    command
}

fn hidden_command_str(program: &str) -> Command {
    let mut command = Command::new(program);
    hide_window(&mut command);
    command
}

#[cfg(windows)]
fn hide_window(command: &mut Command) {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    command.creation_flags(CREATE_NO_WINDOW);
}

#[cfg(not(windows))]
fn hide_window(_command: &mut Command) {}

#[cfg(windows)]
fn now_stamp() -> String {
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
    format!(
        "{:04}{:02}{:02}_{:02}{:02}{:02}",
        time.year, time.month, time.day, time.hour, time.minute, time.second
    )
}

#[cfg(not(windows))]
fn now_stamp() -> String {
    "19700101_000000".to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_backup_zip_with_source_folder_and_stamp() {
        let zip = backup_zip_name(Path::new("C:\\Users\\demo\\Documents"), Path::new("D:\\bak"));
        let name = zip.file_name().unwrap().to_string_lossy().into_owned();
        assert!(name.starts_with("Documents_"));
        assert!(name.ends_with(".zip"));
        assert_eq!(name.len(), "Documents_".len() + 15 + 4);
    }

    #[test]
    fn archives_and_restores_round_trip() {
        let root = std::env::temp_dir().join("xiaosi_backup_test");
        let _ = std::fs::remove_dir_all(&root);
        let src = root.join("src");
        std::fs::create_dir_all(src.join("sub")).unwrap();
        std::fs::write(src.join("sub").join("note.txt"), b"hello backup").unwrap();
        std::fs::write(src.join("top.txt"), b"top").unwrap();

        let zip = root.join("out.zip");
        archive(&src, &zip).unwrap();
        assert!(zip.exists());

        let restored = root.join("restored");
        extract(&zip, &restored).unwrap();
        assert_eq!(
            std::fs::read(restored.join("sub").join("note.txt")).unwrap(),
            b"hello backup"
        );
        assert!(restored.join("top.txt").exists());

        let _ = std::fs::remove_dir_all(&root);
    }
}
