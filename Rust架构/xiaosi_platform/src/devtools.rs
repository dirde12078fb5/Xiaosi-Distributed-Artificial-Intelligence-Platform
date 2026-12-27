// SPDX-License-Identifier: MIT
// Copyright (c) 2026 小思分布式人工智能平台
use base64::Engine as _;
use serde_json::Value;
use sha2::Digest;
use std::fmt::Write as _;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tool {
    JsonFormat,
    Base64,
    NumberConvert,
    TextDiff,
    UrlEncode,
    Hash,
    Regex,
    Timestamp,
    Uuid,
    Password,
    Color,
    Jwt,
    Case,
    Lines,
    TextStats,
    UrlParse,
}

pub const TOOLS: [(Tool, &str); 16] = [
    (Tool::JsonFormat, "JSON格式化"),
    (Tool::Base64, "Base64 编解码"),
    (Tool::NumberConvert, "进制转换"),
    (Tool::TextDiff, "文本对比"),
    (Tool::UrlEncode, "URL编解码"),
    (Tool::Hash, "Hash计算"),
    (Tool::Regex, "正则测试"),
    (Tool::Timestamp, "时间戳转换"),
    (Tool::Uuid, "UUID 生成"),
    (Tool::Password, "密码生成"),
    (Tool::Color, "颜色转换"),
    (Tool::Jwt, "JWT 解析"),
    (Tool::Case, "命名转换"),
    (Tool::Lines, "行处理"),
    (Tool::TextStats, "文本统计"),
    (Tool::UrlParse, "URL 解析"),
];

impl Tool {
    pub fn hint(self) -> &'static str {
        match self {
            Tool::JsonFormat => "输入 JSON 文本，自动格式化并校验",
            Tool::Base64 => "输入文本自动编码；输入 Base64 自动解码",
            Tool::NumberConvert => "输入数字，支持 0x / 0o / 0b 前缀",
            Tool::TextDiff => "两段文本用单独一行 --- 分隔",
            Tool::UrlEncode => "输入文本或 URL，输出编码与解码结果",
            Tool::Hash => "输入文本，计算多种哈希值",
            Tool::Regex => "第一行写正则表达式，其余行是测试文本",
            Tool::Timestamp => "输入秒级时间戳，或日期如 2026-10-25 12:00:00",
            Tool::Uuid => "无需输入直接生成；输入数字指定数量（1-20）",
            Tool::Password => "输入密码长度（默认 16，范围 4-128）",
            Tool::Color => "输入 #RRGGBB、#RGB 或 rgb(r,g,b)",
            Tool::Jwt => "输入 JWT，解析 Header 与 Payload（不校验签名）",
            Tool::Case => "输入文本，输出多种命名风格",
            Tool::Lines => "输入多行文本，输出排序、去重、倒序和行号",
            Tool::TextStats => "输入文本，统计字符、字节、行、词和中文数量",
            Tool::UrlParse => "输入完整 URL，解析协议、主机、端口、路径和参数",
        }
    }
}

pub struct DevtoolsState {
    pub input: String,
    pub output: String,
    pub hint: String,
}

impl Default for DevtoolsState {
    fn default() -> Self {
        Self {
            input: String::new(),
            output: "选择上方工具后，结果会显示在这里。\n输入格式会显示在工作区标题上。".to_owned(),
            hint: "选择工具并输入内容".to_owned(),
        }
    }
}

pub fn run_tool(tool: Tool, raw: &str) -> (String, String) {
    let hint = tool.hint().to_owned();
    let trimmed = raw.trim();
    let output = match tool {
        Tool::JsonFormat => json_format(trimmed),
        Tool::Base64 => base64_tool(trimmed),
        Tool::NumberConvert => number_convert(trimmed),
        Tool::TextDiff => text_diff(raw),
        Tool::UrlEncode => format!(
            "编码: {}\n解码: {}",
            percent_encode(trimmed),
            percent_decode(trimmed)
        ),
        Tool::Hash => hash_tool(trimmed),
        Tool::Regex => regex_tool(raw),
        Tool::Timestamp => timestamp_tool(trimmed),
        Tool::Uuid => uuid_tool(trimmed),
        Tool::Password => password_tool(trimmed),
        Tool::Color => color_tool(trimmed),
        Tool::Jwt => jwt_tool(trimmed),
        Tool::Case => case_tool(trimmed),
        Tool::Lines => lines_tool(raw),
        Tool::TextStats => text_stats(raw),
        Tool::UrlParse => url_parse(trimmed),
    };
    (hint, output)
}

fn json_format(input: &str) -> String {
    match serde_json::from_str::<Value>(input) {
        Ok(value) => serde_json::to_string_pretty(&value)
            .unwrap_or_else(|error| format!("JSON解析错误: {}", error)),
        Err(error) => {
            let text = error.to_string();
            let message = text.split(" at line ").next().unwrap_or(&text).to_owned();
            let (line, column) = (error.line(), error.column());
            if line > 0 && column > 0 {
                format!(
                    "JSON解析错误（第 {} 行第 {} 列）: {}",
                    line, column, message
                )
            } else {
                format!("JSON解析错误: {}", message)
            }
        }
    }
}

fn base64_tool(input: &str) -> String {
    if input.is_empty() {
        return "请输入要编码或解码的文本".to_owned();
    }
    let encoded = base64::engine::general_purpose::STANDARD.encode(input.as_bytes());
    match base64::engine::general_purpose::STANDARD.decode(input) {
        Ok(bytes) => match String::from_utf8(bytes) {
            Ok(decoded) => format!("解码结果:\n{}\n\n编码结果:\n{}", decoded, encoded),
            Err(_) => format!("编码结果:\n{}", encoded),
        },
        Err(_) => format!("编码结果:\n{}", encoded),
    }
}

fn number_convert(input: &str) -> String {
    match parse_integer(input) {
        Some(value) => format!(
            "十进制: {}\n十六进制: {}\n八进制: {}\n二进制: {}",
            value,
            radix_text(value, "0x", 16),
            radix_text(value, "0o", 8),
            radix_text(value, "0b", 2)
        ),
        None => "请输入有效整数，例如 255、0xFF、0b1010".to_owned(),
    }
}

fn parse_integer(text: &str) -> Option<i128> {
    let text = text.trim();
    let (negative, rest) = match text.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, text),
    };
    let lower = rest.to_ascii_lowercase();
    let (radix, digits) = if lower.starts_with("0x") {
        (16, &rest[2..])
    } else if lower.starts_with("0o") {
        (8, &rest[2..])
    } else if lower.starts_with("0b") {
        (2, &rest[2..])
    } else {
        (10, rest)
    };
    if digits.is_empty() {
        return None;
    }
    i128::from_str_radix(digits, radix)
        .ok()
        .map(|value| if negative { -value } else { value })
}

fn radix_text(value: i128, prefix: &str, radix: u32) -> String {
    if value < 0 {
        format!("-{}{}", prefix, radix_digits(value.unsigned_abs(), radix))
    } else {
        format!("{}{}", prefix, radix_digits(value as u128, radix))
    }
}

fn radix_digits(mut value: u128, radix: u32) -> String {
    if value == 0 {
        return "0".to_owned();
    }
    const DIGITS: &[u8] = b"0123456789abcdef";
    let mut out = Vec::new();
    while value > 0 {
        out.push(DIGITS[(value % radix as u128) as usize]);
        value /= radix as u128;
    }
    out.reverse();
    String::from_utf8(out).unwrap_or_default()
}

enum DiffOp {
    Equal(String),
    Delete(String),
    Insert(String),
}

fn text_diff(raw: &str) -> String {
    let Some((left, right)) = raw.split_once("\n---\n") else {
        return "请在输入区放入两段文本，并用单独一行 --- 分隔，例如：\n\n第一段文本\n---\n第二段文本"
            .to_owned();
    };
    let a: Vec<&str> = left.lines().collect();
    let b: Vec<&str> = right.lines().collect();
    let ops = diff_ops(&a, &b);
    if ops.iter().all(|op| matches!(op, DiffOp::Equal(_))) {
        return "两段文本完全一致".to_owned();
    }
    // 带旧/新行号的编辑行表
    let mut rows: Vec<(char, String, usize, usize)> = Vec::new();
    let (mut old_no, mut new_no) = (1usize, 1usize);
    for op in ops {
        match op {
            DiffOp::Equal(text) => {
                rows.push((' ', text, old_no, new_no));
                old_no += 1;
                new_no += 1;
            }
            DiffOp::Delete(text) => {
                rows.push(('-', text, old_no, new_no));
                old_no += 1;
            }
            DiffOp::Insert(text) => {
                rows.push(('+', text, old_no, new_no));
                new_no += 1;
            }
        }
    }
    let mut show = vec![false; rows.len()];
    for (index, row) in rows.iter().enumerate() {
        if row.0 != ' ' {
            let from = index.saturating_sub(3);
            let to = (index + 3).min(rows.len() - 1);
            for flag in &mut show[from..=to] {
                *flag = true;
            }
        }
    }
    let mut hunks: Vec<(usize, usize)> = Vec::new();
    let mut index = 0;
    while index < rows.len() {
        if !show[index] {
            index += 1;
            continue;
        }
        let start = index;
        while index < rows.len() && show[index] {
            index += 1;
        }
        hunks.push((start, index - 1));
    }

    let mut out = String::new();
    out.push_str("--- 文本 A\n+++ 文本 B");
    for (start, end) in hunks {
        let old_count = rows[start..=end].iter().filter(|row| row.0 != '+').count();
        let new_count = rows[start..=end].iter().filter(|row| row.0 != '-').count();
        let mut old_start = rows[start].2;
        let mut new_start = rows[start].3;
        if old_count == 0 {
            old_start = old_start.saturating_sub(1);
        }
        if new_count == 0 {
            new_start = new_start.saturating_sub(1);
        }
        let _ = write!(
            out,
            "\n@@ -{} +{} @@",
            hunk_range(old_start, old_count),
            hunk_range(new_start, new_count)
        );
        for row in &rows[start..=end] {
            let _ = write!(&mut out, "\n{}{}", row.0, row.1);
        }
    }
    out
}

fn hunk_range(start: usize, count: usize) -> String {
    if count == 1 {
        start.to_string()
    } else {
        format!("{},{}", start, count)
    }
}

fn diff_ops(a: &[&str], b: &[&str]) -> Vec<DiffOp> {
    let (n, m) = (a.len(), b.len());
    let mut dp = vec![vec![0u32; m + 1]; n + 1];
    for i in (0..n).rev() {
        for j in (0..m).rev() {
            dp[i][j] = if a[i] == b[j] {
                dp[i + 1][j + 1] + 1
            } else {
                dp[i + 1][j].max(dp[i][j + 1])
            };
        }
    }
    let mut ops = Vec::new();
    let (mut i, mut j) = (0usize, 0usize);
    while i < n && j < m {
        if a[i] == b[j] {
            ops.push(DiffOp::Equal(a[i].to_owned()));
            i += 1;
            j += 1;
        } else if dp[i + 1][j] >= dp[i][j + 1] {
            ops.push(DiffOp::Delete(a[i].to_owned()));
            i += 1;
        } else {
            ops.push(DiffOp::Insert(b[j].to_owned()));
            j += 1;
        }
    }
    while i < n {
        ops.push(DiffOp::Delete(a[i].to_owned()));
        i += 1;
    }
    while j < m {
        ops.push(DiffOp::Insert(b[j].to_owned()));
        j += 1;
    }
    ops
}

pub fn percent_encode(text: &str) -> String {
    let mut out = String::with_capacity(text.len() * 3);
    for byte in text.bytes() {
        let ch = byte as char;
        if ch.is_ascii_alphanumeric() || matches!(ch, '_' | '.' | '-' | '~' | '/') {
            out.push(ch);
        } else {
            let _ = write!(&mut out, "%{:02X}", byte);
        }
    }
    out
}

pub fn percent_decode(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%' && index + 2 < bytes.len() {
            if let (Some(high), Some(low)) = (hex_value(bytes[index + 1]), hex_value(bytes[index + 2]))
            {
                out.push(high * 16 + low);
                index += 3;
                continue;
            }
        }
        out.push(bytes[index]);
        index += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn hex_value(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

fn hex(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        let _ = write!(&mut out, "{:02x}", byte);
    }
    out
}

fn hash_tool(input: &str) -> String {
    if input.is_empty() {
        return "请输入要计算哈希的文本".to_owned();
    }
    let data = input.as_bytes();
    [
        ("md5", hex(md5::Md5::digest(data).as_slice())),
        ("sha1", hex(sha1::Sha1::digest(data).as_slice())),
        ("sha224", hex(sha2::Sha224::digest(data).as_slice())),
        ("sha256", hex(sha2::Sha256::digest(data).as_slice())),
        ("sha384", hex(sha2::Sha384::digest(data).as_slice())),
        ("sha512", hex(sha2::Sha512::digest(data).as_slice())),
        ("sha3_256", hex(sha3::Sha3_256::digest(data).as_slice())),
        ("blake2b", hex(blake2::Blake2b512::digest(data).as_slice())),
    ]
    .iter()
    .map(|(name, value)| format!("{}: {}", name, value))
    .collect::<Vec<_>>()
    .join("\n")
}

fn regex_tool(raw: &str) -> String {
    let lines: Vec<&str> = raw.lines().collect();
    if lines.len() < 2 {
        return "第一行写正则表达式，从第二行开始写测试文本，例如：\n\n\\d+\n订单号 20261025，数量 12"
            .to_owned();
    }
    let pattern = lines[0];
    if pattern.is_empty() {
        return "第一行正则表达式不能为空".to_owned();
    }
    let target = lines[1..].join("\n");
    let regex = match regex::Regex::new(pattern) {
        Ok(regex) => regex,
        Err(error) => return format!("正则表达式错误: {}", error),
    };
    let mut entries = Vec::new();
    let mut count = 0usize;
    for captures in regex.captures_iter(&target) {
        let Some(whole) = captures.get(0) else {
            continue;
        };
        count += 1;
        let start = whole.start();
        let prefix = &target[..start];
        let line = prefix.matches('\n').count() + 1;
        let line_start = prefix
            .rfind('\n')
            .map(|position| position + 1)
            .unwrap_or(0);
        let column = target[line_start..start].chars().count() + 1;
        entries.push(format!(
            "{}. 第 {} 行第 {} 列: {:?}",
            count,
            line,
            column,
            whole.as_str()
        ));
        if captures.len() > 1 {
            let groups: Vec<String> = captures
                .iter()
                .skip(1)
                .map(|group| format!("{:?}", group.map(|item| item.as_str()).unwrap_or("")))
                .collect();
            entries.push(format!("   分组: [{}]", groups.join(", ")));
        }
    }
    if count == 0 {
        return "未匹配到内容".to_owned();
    }
    format!("匹配到 {} 处：\n\n{}", count, entries.join("\n"))
}

fn timestamp_tool(input: &str) -> String {
    let mut result: Vec<String> = Vec::new();
    let now = current_timestamp();
    if !input.is_empty() {
        if input.chars().all(|ch| ch.is_ascii_digit() || ch == '-') {
            if let Ok(stamp) = input.parse::<i64>() {
                result.push(format!(
                    "时间戳 {} → {}",
                    stamp,
                    local_time_text(stamp).unwrap_or_else(|| "无效时间".to_owned())
                ));
            }
        } else if let Some((year, month, day, hour, minute, second)) = parse_datetime(input) {
            match local_timestamp(year, month, day, hour, minute, second) {
                Some(stamp) => result.push(format!("{} → 时间戳 {}", input, stamp)),
                None => result.push("无法识别，请输入秒级时间戳或日期时间".to_owned()),
            }
        } else {
            result.push("无法识别，请输入秒级时间戳或日期时间".to_owned());
        }
    }
    result.push(String::new());
    result.push(format!("当前时间戳: {}", now));
    result.push(format!(
        "当前时间: {}",
        local_time_text(now).unwrap_or_else(|| "—".to_owned())
    ));
    result.join("\n")
}

fn parse_datetime(text: &str) -> Option<(u16, u16, u16, u16, u16, u16)> {
    let parts: Vec<&str> = text.split_whitespace().collect();
    if parts.is_empty() || parts.len() > 2 {
        return None;
    }
    let date = parts[0].replace('/', "-");
    let date_parts: Vec<&str> = date.split('-').collect();
    if date_parts.len() != 3 {
        return None;
    }
    let year: u16 = date_parts[0].parse().ok()?;
    let month: u16 = date_parts[1].parse().ok()?;
    let day: u16 = date_parts[2].parse().ok()?;
    let (mut hour, mut minute, mut second) = (0u16, 0u16, 0u16);
    if parts.len() == 2 {
        let time_parts: Vec<&str> = parts[1].split(':').collect();
        if time_parts.len() < 2 || time_parts.len() > 3 {
            return None;
        }
        hour = time_parts[0].parse().ok()?;
        minute = time_parts[1].parse().ok()?;
        if time_parts.len() == 3 {
            second = time_parts[2].parse().ok()?;
        }
    }
    if month == 0 || month > 12 || day == 0 || day > 31 || hour > 23 || minute > 59 || second > 59 {
        return None;
    }
    Some((year, month, day, hour, minute, second))
}

#[cfg(windows)]
fn local_time_text(stamp: i64) -> Option<String> {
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
    if stamp < -11_644_473_600 {
        return None;
    }
    let ticks = ((stamp + 11_644_473_600) as u64).checked_mul(10_000_000)?;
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
            return None;
        }
        if FileTimeToSystemTime(&local, &mut system) == 0 {
            return None;
        }
    }
    Some(format!(
        "{:04}-{:02}-{:02} {:02}:{:02}:{:02}",
        system.year, system.month, system.day, system.hour, system.minute, system.second
    ))
}

#[cfg(not(windows))]
fn local_time_text(stamp: i64) -> Option<String> {
    // 非 Windows 平台按 UTC 显示，保持函数可用。
    let days = stamp.div_euclid(86_400);
    let seconds = stamp.rem_euclid(86_400);
    let (year, month, day) = civil_from_days(days);
    Some(format!(
        "{:04}-{:02}-{:02} {:02}:{:02}:{:02}",
        year,
        month,
        day,
        seconds / 3600,
        (seconds % 3600) / 60,
        seconds % 60
    ))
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

#[cfg(windows)]
fn local_timestamp(year: u16, month: u16, day: u16, hour: u16, minute: u16, second: u16) -> Option<i64> {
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
        fn SystemTimeToFileTime(system: *const SysTime, file_time: *mut FileTime) -> i32;
        fn LocalFileTimeToFileTime(local: *const FileTime, file_time: *mut FileTime) -> i32;
    }
    let system = SysTime {
        year,
        month,
        day_of_week: 0,
        day,
        hour,
        minute,
        second,
        milliseconds: 0,
    };
    let mut local = FileTime { low: 0, high: 0 };
    let mut utc = FileTime { low: 0, high: 0 };
    unsafe {
        if SystemTimeToFileTime(&system, &mut local) == 0 {
            return None;
        }
        if LocalFileTimeToFileTime(&local, &mut utc) == 0 {
            return None;
        }
    }
    let ticks = ((utc.high as u64) << 32) | utc.low as u64;
    Some((ticks / 10_000_000) as i64 - 11_644_473_600)
}

#[cfg(not(windows))]
fn local_timestamp(year: u16, month: u16, day: u16, hour: u16, minute: u16, second: u16) -> Option<i64> {
    let _ = (year, month, day, hour, minute, second);
    None
}

#[cfg(windows)]
fn current_timestamp() -> i64 {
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
        fn GetLocalTime(time: *mut SysTime);
    }
    let mut time = SysTime {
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
    local_timestamp(
        time.year,
        time.month,
        time.day,
        time.hour,
        time.minute,
        time.second,
    )
    .unwrap_or_else(|| {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|duration| duration.as_secs() as i64)
            .unwrap_or(0)
    })
}

#[cfg(not(windows))]
fn current_timestamp() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_secs() as i64)
        .unwrap_or(0)
}

fn uuid_tool(input: &str) -> String {
    let count = input.parse::<usize>().unwrap_or(5).clamp(1, 20);
    let rng = Rng::new();
    (0..count)
        .map(|_| uuid_v4(&rng))
        .collect::<Vec<_>>()
        .join("\n")
}

fn uuid_v4(rng: &Rng) -> String {
    let mut bytes = [0u8; 16];
    rng.fill(&mut bytes);
    bytes[6] = (bytes[6] & 0x0F) | 0x40;
    bytes[8] = (bytes[8] & 0x3F) | 0x80;
    format!(
        "{:02x}{:02x}{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}",
        bytes[0], bytes[1], bytes[2], bytes[3], bytes[4], bytes[5], bytes[6], bytes[7],
        bytes[8], bytes[9], bytes[10], bytes[11], bytes[12], bytes[13], bytes[14], bytes[15]
    )
}

const SYMBOLS: &[u8] = b"!@#$%^&*()-_=+[]{};:,.<>?";
const LOWERCASE: &[u8] = b"abcdefghijklmnopqrstuvwxyz";
const UPPERCASE: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ";
const DIGITS: &[u8] = b"0123456789";

fn password_tool(input: &str) -> String {
    let length = input.parse::<i32>().unwrap_or(16).clamp(4, 128) as usize;
    let rng = Rng::new();
    let mut alphabet: Vec<u8> = Vec::new();
    alphabet.extend_from_slice(LOWERCASE);
    alphabet.extend_from_slice(UPPERCASE);
    alphabet.extend_from_slice(DIGITS);
    alphabet.extend_from_slice(SYMBOLS);
    let mut chars = vec![
        pick(&rng, LOWERCASE),
        pick(&rng, UPPERCASE),
        pick(&rng, DIGITS),
        pick(&rng, SYMBOLS),
    ];
    while chars.len() < length {
        chars.push(pick(&rng, &alphabet));
    }
    for index in (1..chars.len()).rev() {
        let target = rng.below((index + 1) as u32) as usize;
        chars.swap(index, target);
    }
    format!(
        "长度 {} 的随机密码:\n{}\n\n包含大小写字母、数字和符号",
        length,
        String::from_utf8_lossy(&chars)
    )
}

fn pick(rng: &Rng, alphabet: &[u8]) -> u8 {
    alphabet[rng.below(alphabet.len() as u32) as usize]
}

fn color_tool(input: &str) -> String {
    let (r, g, b, hex_value) = if let Some(value) = input.strip_prefix('#') {
        let expanded = if value.len() == 3 {
            value.chars().flat_map(|ch| [ch, ch]).collect::<String>()
        } else {
            value.to_owned()
        };
        if expanded.len() != 6 {
            return "请输入有效颜色，例如 #1E88E5 或 rgb(30,136,229)".to_owned();
        }
        let r = match u8::from_str_radix(&expanded[0..2], 16) {
            Ok(value) => value,
            Err(_) => return "请输入有效颜色，例如 #1E88E5 或 rgb(30,136,229)".to_owned(),
        };
        let g = match u8::from_str_radix(&expanded[2..4], 16) {
            Ok(value) => value,
            Err(_) => return "请输入有效颜色，例如 #1E88E5 或 rgb(30,136,229)".to_owned(),
        };
        let b = match u8::from_str_radix(&expanded[4..6], 16) {
            Ok(value) => value,
            Err(_) => return "请输入有效颜色，例如 #1E88E5 或 rgb(30,136,229)".to_owned(),
        };
        (r, g, b, expanded.to_uppercase())
    } else {
        let numbers = extract_numbers(input);
        if numbers.len() < 3 {
            return "请输入有效颜色，例如 #1E88E5 或 rgb(30,136,229)".to_owned();
        }
        let clamp = |value: i32| value.clamp(0, 255) as u8;
        let (r, g, b) = (clamp(numbers[0]), clamp(numbers[1]), clamp(numbers[2]));
        (r, g, b, format!("{:02X}{:02X}{:02X}", r, g, b))
    };
    let (hue, lightness, saturation) = rgb_to_hls(r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0);
    let brightness = (0.299 * r as f32 + 0.587 * g as f32 + 0.114 * b as f32) / 255.0 * 100.0;
    format!(
        "HEX: #{}\nRGB: rgb({}, {}, {})\nHSL: {:.0}°, {:.0}%, {:.0}%\n亮度: {:.1}%",
        hex_value,
        r,
        g,
        b,
        hue * 360.0,
        saturation * 100.0,
        lightness * 100.0,
        brightness
    )
}

fn extract_numbers(text: &str) -> Vec<i32> {
    let mut numbers = Vec::new();
    let mut current = String::new();
    for ch in text.chars() {
        if ch.is_ascii_digit() {
            current.push(ch);
        } else if !current.is_empty() {
            numbers.push(current.parse().unwrap_or(0));
            current.clear();
        }
    }
    if !current.is_empty() {
        numbers.push(current.parse().unwrap_or(0));
    }
    numbers
}

fn rgb_to_hls(r: f32, g: f32, b: f32) -> (f32, f32, f32) {
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let lightness = (max + min) / 2.0;
    let delta = max - min;
    if delta.abs() < f32::EPSILON {
        return (0.0, lightness, 0.0);
    }
    let saturation = if lightness > 0.5 {
        delta / (2.0 - max - min)
    } else {
        delta / (max + min)
    };
    let hue = if (max - r).abs() < f32::EPSILON {
        ((g - b) / delta + if g < b { 6.0 } else { 0.0 }) / 6.0
    } else if (max - g).abs() < f32::EPSILON {
        ((b - r) / delta + 2.0) / 6.0
    } else {
        ((r - g) / delta + 4.0) / 6.0
    };
    (hue, lightness, saturation)
}

fn jwt_tool(input: &str) -> String {
    let parts: Vec<&str> = input.split('.').collect();
    if parts.len() < 2 {
        return "请输入有效的 JWT，格式为 Header.Payload.Signature".to_owned();
    }
    let decode_part = |part: &str| -> Result<String, String> {
        let normalized = part.replace('-', "+").replace('_', "/");
        let padding = (4 - normalized.len() % 4) % 4;
        let encoded = format!("{}{}", normalized, "=".repeat(padding));
        let bytes = base64::engine::general_purpose::STANDARD
            .decode(encoded)
            .map_err(|error| error.to_string())?;
        let decoded = String::from_utf8(bytes).map_err(|error| error.to_string())?;
        Ok(match serde_json::from_str::<Value>(&decoded) {
            Ok(value) => serde_json::to_string_pretty(&value).unwrap_or(decoded),
            Err(_) => decoded,
        })
    };
    let header = match decode_part(parts[0]) {
        Ok(text) => text,
        Err(error) => return format!("JWT 解析失败: {}", error),
    };
    let payload = match decode_part(parts[1]) {
        Ok(text) => text,
        Err(error) => return format!("JWT 解析失败: {}", error),
    };
    format!(
        "Header:\n{}\n\nPayload:\n{}\n\n注意：仅解码内容，未验证签名有效性。",
        header, payload
    )
}

fn case_tool(input: &str) -> String {
    let mut spaced = String::with_capacity(input.len() + 8);
    let mut previous: Option<char> = None;
    for ch in input.chars() {
        if let Some(last) = previous {
            if (last.is_ascii_lowercase() || last.is_ascii_digit()) && ch.is_ascii_uppercase() {
                spaced.push(' ');
            }
        }
        spaced.push(ch);
        previous = Some(ch);
    }
    let words: Vec<String> = spaced
        .split(|ch: char| !ch.is_ascii_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(|word| word.to_ascii_lowercase())
        .collect();
    if words.is_empty() {
        return "请输入包含英文字母或数字的文本".to_owned();
    }
    let camel = format!(
        "{}{}",
        words[0],
        words[1..]
            .iter()
            .map(|word| capitalize(word))
            .collect::<String>()
    );
    let pascal = words
        .iter()
        .map(|word| capitalize(word))
        .collect::<String>();
    format!(
        "大写: {}\n小写: {}\n标题: {}\nsnake_case: {}\nkebab-case: {}\ncamelCase: {}\nPascalCase: {}",
        input.to_uppercase(),
        input.to_lowercase(),
        title_case(input),
        words.join("_"),
        words.join("-"),
        camel,
        pascal
    )
}

fn capitalize(word: &str) -> String {
    let mut chars = word.chars();
    match chars.next() {
        Some(first) => format!(
            "{}{}",
            first.to_ascii_uppercase(),
            chars.as_str().to_ascii_lowercase()
        ),
        None => String::new(),
    }
}

fn title_case(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut new_word = true;
    for ch in text.chars() {
        if ch.is_alphabetic() {
            if new_word {
                out.extend(ch.to_uppercase());
                new_word = false;
            } else {
                out.extend(ch.to_lowercase());
            }
        } else {
            out.push(ch);
            new_word = true;
        }
    }
    out
}

fn lines_tool(raw: &str) -> String {
    let lines: Vec<&str> = raw.lines().collect();
    let non_empty: Vec<String> = lines
        .iter()
        .filter(|line| !line.trim().is_empty())
        .map(|line| line.trim().to_owned())
        .collect();
    let mut unique: Vec<String> = Vec::new();
    for line in &non_empty {
        if !unique.contains(line) {
            unique.push(line.clone());
        }
    }
    let mut sorted = unique.clone();
    sorted.sort();
    let numbered = lines
        .iter()
        .enumerate()
        .map(|(index, line)| format!("{:>3}. {}", index + 1, line))
        .collect::<Vec<_>>()
        .join("\n");
    let joined = |items: Vec<String>| -> String {
        if items.is_empty() {
            "（空）".to_owned()
        } else {
            items.join("\n")
        }
    };
    format!(
        "总行数: {} · 非空行: {} · 去重后: {}\n\n排序后:\n{}\n\n去重后:\n{}\n\n倒序:\n{}\n\n带行号:\n{}",
        lines.len(),
        non_empty.len(),
        unique.len(),
        joined(sorted),
        joined(unique),
        joined(lines.iter().rev().map(|line| (*line).to_owned()).collect()),
        if numbered.is_empty() {
            "（空）".to_owned()
        } else {
            numbered
        }
    )
}

fn text_stats(raw: &str) -> String {
    if raw.is_empty() {
        return "请输入要统计的文本".to_owned();
    }
    let mut words = 0usize;
    let mut in_word = false;
    for ch in raw.chars() {
        let word_char = ch.is_ascii_alphanumeric() || ch == '_';
        if word_char && !in_word {
            words += 1;
        }
        in_word = word_char;
    }
    let chinese = raw
        .chars()
        .filter(|ch| ('\u{4e00}'..='\u{9fff}').contains(ch))
        .count();
    let digits = raw.chars().filter(|ch| ch.is_ascii_digit()).count();
    let spaces = raw.chars().filter(|ch| ch.is_whitespace()).count();
    format!(
        "字符数: {}\nUTF-8 字节: {}\n行数: {}\n英文单词/数字串: {}\n中文字符: {}\n数字字符: {}\n空白字符: {}",
        raw.chars().count(),
        raw.len(),
        raw.matches('\n').count() + 1,
        words,
        chinese,
        digits,
        spaces
    )
}

struct ParsedUrl {
    scheme: String,
    username: Option<String>,
    host: String,
    port: Option<u16>,
    path: String,
    query: Option<String>,
    fragment: Option<String>,
}

fn url_parse(input: &str) -> String {
    if input.is_empty() {
        return "请输入 URL，例如 https://example.com:8443/path?a=1".to_owned();
    }
    let candidate = if input.contains("://") {
        input.to_owned()
    } else {
        format!("http://{}", input)
    };
    let parsed = match parse_url(&candidate) {
        Ok(parsed) => parsed,
        Err(message) => return format!("URL 解析失败: {}", message),
    };
    let default_port = match parsed.scheme.as_str() {
        "http" => Some(80u16),
        "https" => Some(443u16),
        _ => None,
    };
    let port = parsed.port.or(default_port);
    let scheme = if parsed.scheme.is_empty() {
        "—"
    } else {
        parsed.scheme.as_str()
    };
    let host = if parsed.host.is_empty() {
        "—"
    } else {
        parsed.host.as_str()
    };
    let path = if parsed.path.is_empty() {
        "/"
    } else {
        parsed.path.as_str()
    };
    let mut result = vec![
        format!("协议: {}", scheme),
        format!("主机: {}", host),
        format!(
            "端口: {}",
            port.map(|value| value.to_string()).unwrap_or_else(|| "—".to_owned())
        ),
        format!("路径: {}", path),
        format!(
            "查询: {}",
            parsed.query.as_deref().filter(|value| !value.is_empty()).unwrap_or("—")
        ),
        format!(
            "片段: {}",
            parsed.fragment.as_deref().filter(|value| !value.is_empty()).unwrap_or("—")
        ),
    ];
    if let Some(username) = &parsed.username {
        result.push(format!("用户名: {}", username));
    }
    if let Some(query) = parsed.query.as_deref().filter(|value| !value.is_empty()) {
        let pairs = parse_query(query);
        if !pairs.is_empty() {
            result.push(String::new());
            result.push("查询参数:".to_owned());
            for (key, values) in pairs {
                result.push(format!("  {} = {}", key, values.join(", ")));
            }
        }
    }
    result.join("\n")
}

fn parse_url(text: &str) -> Result<ParsedUrl, String> {
    let (scheme, rest) = match text.split_once("://") {
        Some((scheme, rest)) => (scheme.to_owned(), rest),
        None => (String::new(), text),
    };
    let (before_fragment, fragment) = match rest.split_once('#') {
        Some((head, tail)) => (head, Some(tail.to_owned())),
        None => (rest, None),
    };
    let split_at = before_fragment
        .find(|ch| ch == '/' || ch == '?')
        .unwrap_or(before_fragment.len());
    let authority = &before_fragment[..split_at];
    let path_query = &before_fragment[split_at..];
    let (path, query) = match path_query.split_once('?') {
        Some((path, query)) => (path.to_owned(), Some(query.to_owned())),
        None => (path_query.to_owned(), None),
    };
    let (userinfo, host_port) = match authority.rsplit_once('@') {
        Some((userinfo, host)) => (Some(userinfo), host),
        None => (None, authority),
    };
    let username = userinfo.map(|value| {
        value
            .split_once(':')
            .map(|(user, _)| user.to_owned())
            .unwrap_or_else(|| value.to_owned())
    });
    let (host, port) = if host_port.starts_with('[') {
        // IPv6 字面量 [::1]:8080
        match host_port.split_once(']') {
            Some((host, rest)) => {
                let host = host.trim_start_matches('[').to_owned();
                let port = match rest.strip_prefix(':') {
                    Some(port) if !port.is_empty() => Some(
                        port.parse::<u16>()
                            .map_err(|_| "端口不是有效整数".to_owned())?,
                    ),
                    _ => None,
                };
                (host, port)
            }
            None => (host_port.to_owned(), None),
        }
    } else {
        match host_port.rsplit_once(':') {
            Some((host, port)) if !port.is_empty() && port.chars().all(|ch| ch.is_ascii_digit()) => (
                host.to_owned(),
                Some(
                    port.parse::<u16>()
                        .map_err(|_| "端口不是有效整数".to_owned())?,
                ),
            ),
            _ => (host_port.to_owned(), None),
        }
    };
    Ok(ParsedUrl {
        scheme: scheme.to_lowercase(),
        username,
        host: host.to_lowercase(),
        port,
        path,
        query,
        fragment,
    })
}

fn parse_query(query: &str) -> Vec<(String, Vec<String>)> {
    let mut pairs: Vec<(String, Vec<String>)> = Vec::new();
    for part in query.split('&') {
        if part.is_empty() {
            continue;
        }
        let (key, value) = part.split_once('=').unwrap_or((part, ""));
        let key = percent_decode(&key.replace('+', " "));
        let value = percent_decode(&value.replace('+', " "));
        if value.is_empty() {
            continue;
        }
        if let Some(entry) = pairs.iter_mut().find(|(existing, _)| *existing == key) {
            entry.1.push(value);
        } else {
            pairs.push((key, vec![value]));
        }
    }
    pairs
}

/// 密码学随机源：Windows 使用 BCryptGenRandom，其他平台使用时间种子兜底。
pub struct Rng;

impl Rng {
    pub fn new() -> Self {
        Rng
    }

    pub fn fill(&self, buffer: &mut [u8]) {
        #[cfg(windows)]
        {
            #[link(name = "bcrypt")]
            extern "system" {
                fn BCryptGenRandom(
                    handle: *mut std::ffi::c_void,
                    buffer: *mut u8,
                    len: u32,
                    flags: u32,
                ) -> i32;
            }
            const BCRYPT_USE_SYSTEM_PREFERRED_RNG: u32 = 0x0000_0002;
            unsafe {
                let _ = BCryptGenRandom(
                    std::ptr::null_mut(),
                    buffer.as_mut_ptr(),
                    buffer.len() as u32,
                    BCRYPT_USE_SYSTEM_PREFERRED_RNG,
                );
            }
        }
        #[cfg(not(windows))]
        {
            use std::sync::atomic::{AtomicU64, Ordering};
            static STATE: AtomicU64 = AtomicU64::new(0x9E37_79B9_7F4A_7C15);
            let nanos = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|duration| duration.as_nanos() as u64)
                .unwrap_or(0);
            let mut seed = STATE.load(Ordering::Relaxed) ^ nanos ^ std::process::id() as u64;
            for chunk in buffer.chunks_mut(8) {
                seed ^= seed << 13;
                seed ^= seed >> 7;
                seed ^= seed << 17;
                let bytes = seed.to_le_bytes();
                chunk.copy_from_slice(&bytes[..chunk.len()]);
            }
            STATE.store(seed, Ordering::Relaxed);
        }
    }

    pub fn below(&self, bound: u32) -> u32 {
        if bound <= 1 {
            return 0;
        }
        let limit = u32::MAX - (u32::MAX % bound);
        let mut bytes = [0u8; 4];
        loop {
            self.fill(&mut bytes);
            let value = u32::from_le_bytes(bytes);
            if value < limit {
                return value % bound;
            }
        }
    }
}

impl Default for Rng {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_and_validates_json() {
        let output = json_format("{\"name\":\"小思\",\"n\":1}");
        assert!(output.contains("\"name\": \"小思\""));
        assert!(output.contains("\n  \"n\": 1"));
        let error = json_format("{bad}");
        assert!(error.starts_with("JSON解析错误"));
    }

    #[test]
    fn base64_round_trip_and_number_radix() {
        let encoded = base64::engine::general_purpose::STANDARD.encode("5bCP5oCd");
        let output = base64_tool("5bCP5oCd");
        assert!(output.contains("解码结果:\n小思"));
        assert!(output.contains(&format!("编码结果:\n{}", encoded)));
        assert!(base64_tool("").contains("请输入"));
        let text = number_convert("0xFF");
        assert!(text.contains("十进制: 255"));
        assert!(text.contains("十六进制: 0xff"));
        assert!(text.contains("八进制: 0o377"));
        assert!(text.contains("二进制: 0b11111111"));
        assert!(number_convert("abc").contains("请输入有效整数"));
    }

    #[test]
    fn hashes_known_vectors() {
        let output = hash_tool("abc");
        assert!(output.contains("md5: 900150983cd24fb0d6963f7d28e17f72"));
        assert!(output.contains(
            "sha256: ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        ));
    }

    #[test]
    fn diffs_text_with_unified_header() {
        let output = text_diff("a\nb\n---\na\nc");
        assert!(output.starts_with("--- 文本 A\n+++ 文本 B\n@@"));
        assert!(output.contains("\n-b\n+c"));
        assert_eq!(text_diff("same\n---\nsame"), "两段文本完全一致");
        assert!(text_diff("only one").contains("--- 分隔"));
    }

    #[test]
    fn encodes_and_decodes_url_components() {
        assert_eq!(percent_encode("a b/中"), "a%20b/%E4%B8%AD");
        assert_eq!(percent_decode("a%20b%2Fc"), "a b/c");
        assert_eq!(percent_decode("a+b"), "a+b");
    }

    #[test]
    fn converts_colors() {
        let output = color_tool("#1E88E5");
        assert!(output.contains("HEX: #1E88E5"));
        assert!(output.contains("RGB: rgb(30, 136, 229)"));
        assert!(output.contains("HSL: 208°"));
        assert!(color_tool("rgb(30,136,229)").contains("HEX: #1E88E5"));
        assert!(color_tool("bad").contains("请输入有效颜色"));
    }

    #[test]
    fn parses_jwt_parts() {
        let token = "eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOiIxMjMifQ.sig";
        let output = jwt_tool(token);
        assert!(output.contains("Header:"));
        assert!(output.contains("\"alg\": \"HS256\""));
        assert!(output.contains("\"sub\": \"123\""));
        assert!(jwt_tool("abc").contains("请输入有效的 JWT"));
    }

    #[test]
    fn converts_case_styles() {
        let output = case_tool("helloWorld_test-Name");
        assert!(output.contains("snake_case: hello_world_test_name"));
        assert!(output.contains("kebab-case: hello-world-test-name"));
        assert!(output.contains("camelCase: helloWorldTestName"));
        assert!(output.contains("PascalCase: HelloWorldTestName"));
        assert!(output.contains("大写: HELLOWORLD_TEST-NAME"));
    }

    #[test]
    fn processes_lines_and_stats() {
        let output = lines_tool("b\n\na\nb");
        assert!(output.contains("总行数: 4 · 非空行: 3 · 去重后: 2"));
        assert!(output.contains("排序后:\na\nb"));
        let stats = text_stats("hello 小思 123\n");
        assert!(stats.contains("字符数: 13"));
        assert!(stats.contains("UTF-8 字节: 17"));
        assert!(stats.contains("行数: 2"));
        assert!(stats.contains("英文单词/数字串: 2"));
        assert!(stats.contains("中文字符: 2"));
        assert!(stats.contains("数字字符: 3"));
    }

    #[test]
    fn parses_urls() {
        let output = url_parse("https://user:pw@Example.com:8443/path?a=1&b=2&a=3");
        assert!(output.contains("协议: https"));
        assert!(output.contains("主机: example.com"));
        assert!(output.contains("端口: 8443"));
        assert!(output.contains("路径: /path"));
        assert!(output.contains("用户名: user"));
        assert!(output.contains("a = 1, 3"));
        assert!(output.contains("b = 2"));
        let plain = url_parse("example.com");
        assert!(plain.contains("端口: 80"));
        assert!(plain.contains("路径: /"));
    }

    #[test]
    fn generates_uuid_and_password() {
        let uuid = uuid_tool("1");
        assert_eq!(uuid.len(), 36);
        assert_eq!(uuid.chars().filter(|ch| *ch == '-').count(), 4);
        let password = password_tool("12");
        assert!(password.contains("长度 12 的随机密码"));
        let line = password.lines().nth(1).unwrap();
        assert_eq!(line.chars().count(), 12);
        assert!(line.chars().any(|ch| ch.is_ascii_lowercase()));
        assert!(line.chars().any(|ch| ch.is_ascii_uppercase()));
        assert!(line.chars().any(|ch| ch.is_ascii_digit()));
        assert!(line.chars().any(|ch| SYMBOLS.contains(&(ch as u8))));
    }

    #[test]
    fn converts_timestamps() {
        let output = timestamp_tool("");
        assert!(output.contains("当前时间戳:"));
        assert!(output.contains("当前时间:"));
        let parsed = timestamp_tool("2026-10-25 12:00:00");
        assert!(parsed.contains("时间戳"));
        assert!(!parsed.contains("无法识别"));
    }

    #[test]
    fn matches_regex_with_positions() {
        let output = regex_tool("\\d+\n订单号 20261025，数量 12");
        assert!(output.contains("匹配到 2 处："));
        assert!(output.contains("第 1 行第 5 列"));
        assert!(regex_tool("abc\ntext").contains("未匹配到内容"));
        assert!(regex_tool("(\n\ntext").contains("正则表达式错误"));
    }
}
