// SPDX-License-Identifier: MIT
// Copyright (c) 2026 小思分布式人工智能平台
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Clone)]
pub struct FileEntry {
    pub name: String,
    pub is_dir: bool,
    pub size: String,
    pub ftype: String,
    pub mtime: String,
    pub icon: &'static str,
    pub color: [u8; 3],
}

#[derive(Clone)]
pub struct Clipboard {
    pub cut: bool,
    pub path: PathBuf,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum DialogKind {
    NewFolder,
    Rename,
    Delete,
    PasteOverwrite,
}

#[derive(Clone)]
pub struct Dialog {
    pub kind: DialogKind,
    pub input: String,
    pub target: Option<PathBuf>,
    pub name: String,
    pub focus_pending: bool,
}

pub struct FilesState {
    pub path: String,
    pub entries: Vec<FileEntry>,
    pub selected: Option<usize>,
    pub search: String,
    pub last_search: String,
    pub clipboard: Option<Clipboard>,
    pub clipboard_label: String,
    pub dialog: Option<Dialog>,
}

impl FilesState {
    pub fn new() -> Self {
        let mut state = Self {
            path: home_dir().to_string_lossy().into_owned(),
            entries: Vec::new(),
            selected: None,
            search: String::new(),
            last_search: String::new(),
            clipboard: None,
            clipboard_label: "剪贴板: 空".to_owned(),
            dialog: None,
        };
        state.refresh();
        state
    }

    pub fn refresh(&mut self) {
        self.last_search = self.search.clone();
        match list_dir(Path::new(&self.path), &self.search) {
            Ok(entries) => self.entries = entries,
            Err(_) => self.entries.clear(),
        }
        self.selected = None;
    }

    pub fn navigate(&mut self, path: PathBuf) {
        self.path = path.to_string_lossy().into_owned();
        self.refresh();
    }

    pub fn go_up(&mut self) {
        let current = PathBuf::from(&self.path);
        if let Some(parent) = current.parent() {
            if parent != current {
                self.navigate(parent.to_path_buf());
            }
        }
    }
}

pub fn home_dir() -> PathBuf {
    if let Some(profile) = std::env::var_os("USERPROFILE") {
        return PathBuf::from(profile);
    }
    if let (Some(drive), Some(path)) = (
        std::env::var_os("HOMEDRIVE"),
        std::env::var_os("HOMEPATH"),
    ) {
        return PathBuf::from(format!(
            "{}{}",
            drive.to_string_lossy(),
            path.to_string_lossy()
        ));
    }
    PathBuf::from("C:\\")
}

pub fn format_size(size: u64) -> String {
    let mut value = size as f64;
    for unit in ["B", "KB", "MB", "GB", "TB"] {
        if value < 1024.0 {
            return format!("{:.1} {}", value, unit);
        }
        value /= 1024.0;
    }
    format!("{:.1} PB", value)
}

/// 与原版 `_fm_get_icon` 的分组一一对应，用单色字形替代 emoji 保证字体渲染一致。
pub fn icon_for(name: &str, is_dir: bool) -> (&'static str, [u8; 3]) {
    if is_dir {
        return ("夹", [0xFA, 0xCC, 0x15]);
    }
    let ext = Path::new(name)
        .extension()
        .map(|value| value.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    match ext.as_str() {
        "py" | "pyw" | "c" | "cpp" | "h" | "java" | "go" | "rs" | "html" | "htm" | "css" | "js" => {
            ("码", [0x67, 0xE8, 0xF9])
        }
        "txt" | "md" | "log" => ("文", [0x94, 0xA3, 0xB8]),
        "jpg" | "jpeg" | "png" | "gif" | "bmp" | "webp" => ("图", [0xF4, 0x72, 0xB6]),
        "mp4" | "avi" | "mkv" | "mov" => ("影", [0xC0, 0x84, 0xFC]),
        "mp3" | "wav" | "flac" | "aac" => ("音", [0x38, 0xBD, 0xF8]),
        "zip" | "rar" | "7z" | "tar" | "gz" => ("包", [0xFB, 0x92, 0x3C]),
        "exe" | "msi" | "bat" | "cmd" => ("程", [0xF8, 0x71, 0x71]),
        "pdf" | "doc" | "docx" | "xls" | "xlsx" | "ppt" | "pptx" => ("档", [0x60, 0xA5, 0xFA]),
        "json" | "xml" | "yaml" | "yml" | "ini" | "conf" => ("配", [0xA3, 0xE6, 0x35]),
        "db" | "sql" | "sqlite" => ("库", [0x2D, 0xD4, 0xBF]),
        _ => ("件", [0xCB, 0xD5, 0xE1]),
    }
}

pub fn list_dir(path: &Path, search: &str) -> Result<Vec<FileEntry>, String> {
    let reader = std::fs::read_dir(path).map_err(|error| format!("无法读取目录：{}", error))?;
    let search = search.to_lowercase();
    let mut items = Vec::new();
    for entry in reader.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if !search.is_empty() && !name.to_lowercase().contains(&search) {
            continue;
        }
        let full = entry.path();
        let is_dir = full.is_dir();
        let (size, mtime) = match entry.metadata() {
            Ok(meta) if is_dir => (
                "<DIR>".to_owned(),
                meta.modified()
                    .map(local_time_string)
                    .unwrap_or_else(|_| "----".to_owned()),
            ),
            Ok(meta) => (
                format_size(meta.len()),
                meta.modified()
                    .map(local_time_string)
                    .unwrap_or_else(|_| "----".to_owned()),
            ),
            Err(_) => (
                if is_dir { "<DIR>" } else { "<ACCESS>" }.to_owned(),
                "----".to_owned(),
            ),
        };
        let ftype = if is_dir {
            "文件夹".to_owned()
        } else {
            let ext = Path::new(&name)
                .extension()
                .map(|value| value.to_string_lossy().to_uppercase())
                .unwrap_or_default();
            if ext.is_empty() {
                "文件".to_owned()
            } else {
                ext
            }
        };
        let (icon, color) = icon_for(&name, is_dir);
        items.push(FileEntry {
            name,
            is_dir,
            size,
            ftype,
            mtime,
            icon,
            color,
        });
    }
    // 文件夹在前，其余按名称排序。
    items.sort_by(|a, b| {
        b.is_dir
            .cmp(&a.is_dir)
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });
    Ok(items)
}

/// 用 Win32 文件时间 API 转成本地时间，保证修改时间与资源管理器一致。
#[cfg(windows)]
fn local_time_string(time: SystemTime) -> String {
    #[repr(C)]
    struct FileTime {
        low: u32,
        high: u32,
    }
    #[repr(C)]
    struct SysTime {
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
        fn FileTimeToLocalFileTime(file_time: *const FileTime, local: *mut FileTime) -> i32;
        fn FileTimeToSystemTime(file_time: *const FileTime, system: *mut SysTime) -> i32;
    }
    let Ok(duration) = time.duration_since(UNIX_EPOCH) else {
        return "----".to_owned();
    };
    // FILETIME 以 1601-01-01 起算的 100ns 为单位。
    let ticks =
        (duration.as_secs() + 11_644_473_600) * 10_000_000 + duration.subsec_nanos() as u64 / 100;
    let file_time = FileTime {
        low: ticks as u32,
        high: (ticks >> 32) as u32,
    };
    let mut local = FileTime { low: 0, high: 0 };
    let mut system = SysTime {
        year: 0,
        month: 0,
        day_of_week: 0,
        day: 0,
        hour: 0,
        minute: 0,
        second: 0,
        milliseconds: 0,
    };
    unsafe {
        if FileTimeToLocalFileTime(&file_time, &mut local) == 0 {
            return "----".to_owned();
        }
        if FileTimeToSystemTime(&local, &mut system) == 0 {
            return "----".to_owned();
        }
    }
    format!(
        "{:04}-{:02}-{:02} {:02}:{:02}",
        system.year, system.month, system.day, system.hour, system.minute
    )
}

#[cfg(not(windows))]
fn local_time_string(time: SystemTime) -> String {
    let Ok(duration) = time.duration_since(UNIX_EPOCH) else {
        return "----".to_owned();
    };
    let seconds = duration.as_secs();
    let days = seconds / 86_400;
    let day_seconds = seconds % 86_400;
    let (year, month, day) = civil_from_days(days as i64);
    format!(
        "{:04}-{:02}-{:02} {:02}:{:02}",
        year,
        month,
        day,
        day_seconds / 3600,
        (day_seconds % 3600) / 60
    )
}

#[cfg(not(windows))]
fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let mut year = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let month = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    if month <= 2 {
        year += 1;
    }
    (year, month, day)
}

pub fn open_path(path: &Path) -> Result<(), String> {
    let is_exe = path
        .extension()
        .map(|value| value.eq_ignore_ascii_case("exe"))
        .unwrap_or(false);
    let mut command = if is_exe {
        // exe 在自身目录启动，避免相对路径资源失效。
        let mut process = Command::new(path);
        if let Some(parent) = path.parent() {
            process.current_dir(parent);
        }
        process
    } else {
        let mut process = Command::new("explorer");
        process.arg(path);
        process
    };
    command
        .spawn()
        .map(|_| ())
        .map_err(|error| format!("打开失败：{}", error))
}

pub fn delete_path(path: &Path) -> Result<(), String> {
    let result = if path.is_dir() {
        std::fs::remove_dir_all(path)
    } else {
        std::fs::remove_file(path)
    };
    result.map_err(|error| format!("删除失败：{}", error))
}

fn copy_dir_all(src: &Path, dst: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(dst)?;
    for entry in std::fs::read_dir(src)? {
        let entry = entry?;
        let from = entry.path();
        let to = dst.join(entry.file_name());
        if from.is_dir() {
            copy_dir_all(&from, &to)?;
        } else {
            std::fs::copy(&from, &to)?;
        }
    }
    Ok(())
}

pub fn copy_path(src: &Path, dst: &Path) -> Result<(), String> {
    if src.is_dir() {
        copy_dir_all(src, dst).map_err(|error| format!("复制失败：{}", error))
    } else {
        if let Some(parent) = dst.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        std::fs::copy(src, dst)
            .map(|_| ())
            .map_err(|error| format!("复制失败：{}", error))
    }
}

pub fn move_path(src: &Path, dst: &Path) -> Result<(), String> {
    if std::fs::rename(src, dst).is_ok() {
        return Ok(());
    }
    // 跨盘移动：先复制再删除源。
    copy_path(src, dst)?;
    delete_path(src).map_err(|error| format!("移动失败：{}", error))
}

pub fn create_dir(path: &Path) -> Result<(), String> {
    std::fs::create_dir_all(path).map_err(|error| format!("创建失败：{}", error))
}

pub fn rename_path(from: &Path, to: &Path) -> Result<(), String> {
    std::fs::rename(from, to).map_err(|error| format!("重命名失败：{}", error))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_sizes_like_python() {
        assert_eq!(format_size(0), "0.0 B");
        assert_eq!(format_size(1023), "1023.0 B");
        assert_eq!(format_size(1024), "1.0 KB");
        assert_eq!(format_size(1024 * 1024 * 5 / 2), "2.5 MB");
    }

    #[test]
    fn maps_icons_by_extension() {
        assert_eq!(icon_for("hello.py", false).0, "码");
        assert_eq!(icon_for("photo.PNG", false).0, "图");
        assert_eq!(icon_for("archive.zip", false).0, "包");
        assert_eq!(icon_for("notes", false).0, "件");
        assert_eq!(icon_for("docs", true).0, "夹");
    }

    #[test]
    fn lists_directories_first_and_filters() {
        let dir = std::env::temp_dir().join("xiaosi_fm_test");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("zeta")).unwrap();
        std::fs::create_dir_all(dir.join("alpha")).unwrap();
        std::fs::write(dir.join("beta.txt"), b"hello").unwrap();
        std::fs::write(dir.join("gamma.log"), b"log").unwrap();

        let entries = list_dir(&dir, "").unwrap();
        let names: Vec<&str> = entries.iter().map(|entry| entry.name.as_str()).collect();
        assert_eq!(names, vec!["alpha", "zeta", "beta.txt", "gamma.log"]);
        assert_eq!(entries[2].size, "5.0 B");
        assert_eq!(entries[3].ftype, "LOG");

        let filtered = list_dir(&dir, "BETA").unwrap();
        assert_eq!(filtered.len(), 1);
        assert_eq!(filtered[0].name, "beta.txt");

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn copies_and_moves_recursively() {
        let root = std::env::temp_dir().join("xiaosi_fm_move");
        let _ = std::fs::remove_dir_all(&root);
        let src = root.join("src");
        std::fs::create_dir_all(src.join("child")).unwrap();
        std::fs::write(src.join("child").join("data.txt"), b"abc").unwrap();

        let copied = root.join("copied");
        copy_path(&src, &copied).unwrap();
        assert!(copied.join("child").join("data.txt").exists());

        let moved = root.join("moved");
        move_path(&copied, &moved).unwrap();
        assert!(!copied.exists());
        assert!(moved.join("child").join("data.txt").exists());

        delete_path(&moved).unwrap();
        assert!(!moved.exists());
        let _ = std::fs::remove_dir_all(&root);
    }
}
