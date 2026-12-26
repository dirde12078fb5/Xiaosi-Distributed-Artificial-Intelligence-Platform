use crate::app::WorkerMsg;
use base64::Engine;
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use std::fs::File;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};
use std::time::Duration;

#[derive(Clone, Serialize, Deserialize)]
pub struct NasAccount {
    pub username: String,
    pub password: String,
    /// rw 读写 / ro 只读 / wo 只写 / vo 只查看
    pub permission: String,
}

#[derive(Clone)]
pub struct AccessEvent {
    pub ip: String,
    pub user: String,
    pub method: String,
    pub path: String,
    pub status: u16,
    pub time: String,
}

pub struct NasServer {
    stop: Arc<AtomicBool>,
    pub addr: String,
}

impl NasServer {
    pub fn stop(&self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

pub struct NasState {
    pub accounts: Arc<Mutex<Vec<NasAccount>>>,
    pub bind_ip: String,
    pub port: String,
    pub https_port: String,
    pub ftp_port: String,
    pub share_dir: String,
    pub running: Option<NasServer>,
    pub https_running: Option<NasServer>,
    pub ftp_running: Option<crate::ftp::FtpServer>,
    pub records: VecDeque<AccessEvent>,
    pub new_user: String,
    pub new_password: String,
    pub new_permission: String,
    pub selected_account: Option<usize>,
}

impl Default for NasState {
    fn default() -> Self {
        let accounts = load_accounts();
        Self {
            accounts: Arc::new(Mutex::new(accounts)),
            bind_ip: "0.0.0.0".to_owned(),
            port: "8080".to_owned(),
            https_port: "8443".to_owned(),
            ftp_port: "2121".to_owned(),
            share_dir: std::env::current_dir()
                .map(|path| path.display().to_string())
                .unwrap_or_default(),
            running: None,
            https_running: None,
            ftp_running: None,
            records: VecDeque::new(),
            new_user: String::new(),
            new_password: String::new(),
            new_permission: "rw".to_owned(),
            selected_account: None,
        }
    }
}

pub fn accounts_path() -> PathBuf {
    crate::config::config_dir().join("nas_accounts.json")
}

pub fn load_accounts() -> Vec<NasAccount> {
    if let Ok(text) = std::fs::read_to_string(accounts_path()) {
        if let Ok(accounts) = serde_json::from_str::<Vec<NasAccount>>(&text) {
            // Remove the legacy built-in credential if it was persisted by an
            // earlier version. An empty account list is safe: HTTP and FTP
            // authentication reject every login until the user adds an account.
            let mut accounts = accounts;
            let original_len = accounts.len();
            accounts.retain(|account| {
                !(account.username == "admin" && account.password == "admin")
            });
            if accounts.len() != original_len {
                save_accounts(&accounts);
            }
            return accounts;
        }
    }
    Vec::new()
}

pub fn save_accounts(accounts: &[NasAccount]) {
    if let Ok(text) = serde_json::to_string_pretty(accounts) {
        let _ = std::fs::create_dir_all(crate::config::config_dir());
        let _ = std::fs::write(accounts_path(), text);
    }
}

pub fn permission_label(permission: &str) -> &'static str {
    match permission {
        "rw" => "读写",
        "ro" => "只读",
        "wo" => "只写",
        "vo" => "只查看",
        _ => "读写",
    }
}

pub fn start_http(
    tx: Sender<WorkerMsg>,
    ip: String,
    port: u16,
    root: PathBuf,
    accounts: Arc<Mutex<Vec<NasAccount>>>,
) -> Result<NasServer, String> {
    let listener = TcpListener::bind((ip.as_str(), port))
        .map_err(|error| format!("端口绑定失败：{}", error))?;
    let _ = listener.set_nonblocking(true);
    let stop = Arc::new(AtomicBool::new(false));
    let flag = stop.clone();
    let bind_ip = ip.clone();
    let display_root = root.display().to_string();
    let thread_tx = tx.clone();
    std::thread::spawn(move || {
        log_line(
            &thread_tx,
            format!(
                "NAS HTTP 服务已启动：http://{}:{}/ · 目录 {}",
                bind_ip, port, display_root
            ),
        );
        while !flag.load(Ordering::Relaxed) {
            match listener.accept() {
                Ok((stream, peer)) => {
                    let _ = stream.set_nonblocking(false);
                    let handler_tx = thread_tx.clone();
                    let handler_root = root.clone();
                    let handler_accounts = accounts.clone();
                    let peer_ip = peer.ip().to_string();
                    std::thread::spawn(move || {
                        let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
                        handle_http(
                            stream,
                            peer_ip,
                            &handler_root,
                            handler_accounts,
                            handler_tx,
                        );
                    });
                }
                Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                    std::thread::sleep(Duration::from_millis(80));
                }
                Err(_) => break,
            }
        }
        log_line(
            &thread_tx,
            format!("NAS HTTP 服务已停止：http://{}:{}/", bind_ip, port),
        );
    });
    Ok(NasServer {
        stop,
        addr: format!("http://{}:{}/", ip, port),
    })
}

fn log_line(tx: &Sender<WorkerMsg>, message: String) {
    let _ = tx.send(WorkerMsg::NetProLog(message));
}

/// HTTPS 服务：自动生成 10 年有效期的自签名证书（localhost / 127.0.0.1 / 局域网 IP）。
pub fn start_https(
    tx: Sender<WorkerMsg>,
    ip: String,
    port: u16,
    root: PathBuf,
    accounts: Arc<Mutex<Vec<NasAccount>>>,
    lan_ip: String,
) -> Result<NasServer, String> {
    let (cert_der, key_der) = ensure_certificate(&lan_ip)?;
    let certs = vec![rustls::pki_types::CertificateDer::from(cert_der)];
    let key = rustls::pki_types::PrivateKeyDer::Pkcs8(
        rustls::pki_types::PrivatePkcs8KeyDer::from(key_der),
    );
    #[allow(deprecated)]
    let config = rustls::ServerConfig::builder()
        .with_no_client_auth()
        .with_single_cert(certs, key)
        .map_err(|error| format!("TLS 配置失败：{}", error))?;
    let config = Arc::new(config);
    let listener = TcpListener::bind((ip.as_str(), port))
        .map_err(|error| format!("端口绑定失败：{}", error))?;
    let _ = listener.set_nonblocking(true);
    let stop = Arc::new(AtomicBool::new(false));
    let flag = stop.clone();
    let bind_ip = ip.clone();
    let display_root = root.display().to_string();
    let thread_tx = tx.clone();
    std::thread::spawn(move || {
        log_line(
            &thread_tx,
            format!(
                "NAS HTTPS 服务已启动：https://{}:{}/ · 目录 {}",
                bind_ip, port, display_root
            ),
        );
        while !flag.load(Ordering::Relaxed) {
            match listener.accept() {
                Ok((stream, peer)) => {
                    let _ = stream.set_nonblocking(false);
                    let handler_tx = thread_tx.clone();
                    let handler_root = root.clone();
                    let handler_accounts = accounts.clone();
                    let handler_config = config.clone();
                    let peer_ip = peer.ip().to_string();
                    std::thread::spawn(move || {
                        let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
                        let Ok(connection) = rustls::ServerConnection::new(handler_config)
                        else {
                            return;
                        };
                        let mut tls = rustls::StreamOwned::new(connection, stream);
                        handle_http(
                            &mut tls,
                            peer_ip,
                            &handler_root,
                            handler_accounts,
                            handler_tx,
                        );
                    });
                }
                Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                    std::thread::sleep(Duration::from_millis(80));
                }
                Err(_) => break,
            }
        }
        log_line(
            &thread_tx,
            format!("NAS HTTPS 服务已停止：https://{}:{}/", bind_ip, port),
        );
    });
    Ok(NasServer {
        stop,
        addr: format!("https://{}:{}/", ip, port),
    })
}

fn certificate_paths() -> (PathBuf, PathBuf) {
    let dir = crate::config::config_dir();
    (dir.join("nas_cert.der"), dir.join("nas_key.der"))
}

fn ensure_certificate(lan_ip: &str) -> Result<(Vec<u8>, Vec<u8>), String> {
    let (cert_path, key_path) = certificate_paths();
    if let (Ok(cert), Ok(key)) = (std::fs::read(&cert_path), std::fs::read(&key_path)) {
        return Ok((cert, key));
    }
    let mut sans = vec!["localhost".to_owned(), "127.0.0.1".to_owned()];
    if !lan_ip.trim().is_empty() && lan_ip != "0.0.0.0" {
        sans.push(lan_ip.to_owned());
    }
    let mut params = rcgen::CertificateParams::new(sans)
        .map_err(|error| format!("证书参数失败：{}", error))?;
    params.not_before = rcgen::date_time_ymd(2024, 1, 1);
    params.not_after = rcgen::date_time_ymd(2036, 1, 1);
    let key_pair = rcgen::KeyPair::generate()
        .map_err(|error| format!("密钥生成失败：{}", error))?;
    let cert = params
        .self_signed(&key_pair)
        .map_err(|error| format!("证书生成失败：{}", error))?;
    let cert_der = cert.der().to_vec();
    let key_der = key_pair.serialize_der();
    let _ = std::fs::create_dir_all(crate::config::config_dir());
    let _ = std::fs::write(&cert_path, &cert_der);
    let _ = std::fs::write(&key_path, &key_der);
    Ok((cert_der, key_der))
}

fn handle_http<S: Read + Write>(
    mut stream: S,
    peer_ip: String,
    root: &Path,
    accounts: Arc<Mutex<Vec<NasAccount>>>,
    tx: Sender<WorkerMsg>,
) {
    let mut raw: Vec<u8> = Vec::new();
    let mut buffer = [0u8; 8192];
    let header_end = loop {
        let read = match stream.read(&mut buffer) {
            Ok(0) => return,
            Ok(size) => size,
            Err(_) => return,
        };
        raw.extend_from_slice(&buffer[..read]);
        if let Some(position) = find_header_end(&raw) {
            break position;
        }
        if raw.len() > 64 * 1024 {
            return;
        }
    };

    let header_text = String::from_utf8_lossy(&raw[..header_end]).to_string();
    let mut lines = header_text.lines();
    let Some(first_line) = lines.next() else {
        return;
    };
    let parts: Vec<&str> = first_line.split_whitespace().collect();
    if parts.len() < 2 {
        return;
    }
    let method = parts[0].to_owned();
    let raw_path = parts[1].to_owned();
    let path_only = raw_path.split('?').next().unwrap_or("/").to_owned();
    let decoded = percent_decode(&path_only);
    let mut content_length = 0usize;
    let mut authorization = String::new();
    for line in lines {
        let lower = line.to_lowercase();
        if lower.starts_with("content-length:") {
            content_length = line
                .split_once(':')
                .and_then(|(_, value)| value.trim().parse::<usize>().ok())
                .unwrap_or(0);
        } else if lower.starts_with("authorization:") {
            authorization = line
                .split_once(':')
                .map(|(_, value)| value.trim().to_owned())
                .unwrap_or_default();
        }
    }

    let (user, permission) = match authenticate(&authorization, &accounts) {
        Some(found) => found,
        None => {
            let response = "HTTP/1.1 401 Unauthorized\r\nWWW-Authenticate: Basic realm=\"XiaoSi NAS\"\r\nContent-Type: text/plain; charset=utf-8\r\nContent-Length: 6\r\nConnection: close\r\n\r\n需要认证";
            let _ = stream.write_all(response.as_bytes());
            let _ = stream.flush();
            record(&tx, &peer_ip, "-", &method, &decoded, 401);
            return;
        }
    };

    let relative = decoded.trim_start_matches('/');
    let target = if relative.is_empty() {
        root.to_path_buf()
    } else {
        root.join(relative)
    };
    let root_canon = root.canonicalize().unwrap_or_else(|_| root.to_path_buf());
    // 不存在的路径（如上传目标）用父目录规范化后再比较，兼容 Windows \\?\ 前缀
    let resolved = if target.exists() {
        target.canonicalize().unwrap_or_else(|_| target.clone())
    } else {
        match target.parent().and_then(|parent| parent.canonicalize().ok()) {
            Some(parent) => parent.join(target.file_name().unwrap_or_default()),
            None => target.clone(),
        }
    };
    if !resolved.starts_with(&root_canon) {
        respond(&mut stream, 403, "text/plain; charset=utf-8", b"Forbidden");
        record(&tx, &peer_ip, &user, &method, &decoded, 403);
        return;
    }

    let status = match method.as_str() {
        "GET" | "HEAD" => serve_get(
            &mut stream,
            &resolved,
            &permission,
            method.eq_ignore_ascii_case("HEAD"),
        ),
        "PUT" | "POST" => upload_file(
            &mut stream,
            &resolved,
            &raw,
            header_end,
            content_length,
            &permission,
        ),
        "DELETE" => {
            let status = delete_path(&resolved, &permission);
            match status {
                200 => respond(&mut stream, 200, "text/plain; charset=utf-8", b"OK"),
                403 => respond(&mut stream, 403, "text/plain; charset=utf-8", b"Forbidden"),
                404 => respond(&mut stream, 404, "text/plain; charset=utf-8", b"Not Found"),
                _ => respond(
                    &mut stream,
                    500,
                    "text/plain; charset=utf-8",
                    b"Delete Failed",
                ),
            }
            status
        }
        _ => {
            respond(
                &mut stream,
                405,
                "text/plain; charset=utf-8",
                b"Method Not Allowed",
            );
            405
        }
    };
    record(&tx, &peer_ip, &user, &method, &decoded, status);
}

fn authenticate(
    authorization: &str,
    accounts: &Arc<Mutex<Vec<NasAccount>>>,
) -> Option<(String, String)> {
    let token = authorization.strip_prefix("Basic ")?;
    let decoded = base64::engine::general_purpose::STANDARD
        .decode(token.trim())
        .ok()?;
    let text = String::from_utf8_lossy(&decoded).to_string();
    let (username, password) = text.split_once(':')?;
    let list = accounts.lock().ok()?;
    list.iter()
        .find(|account| account.username == username && account.password == password)
        .map(|account| (account.username.clone(), account.permission.clone()))
}

fn serve_get<S: Read + Write>(stream: &mut S, path: &Path, permission: &str, head: bool) -> u16 {
    if path.is_dir() {
        match permission {
            "rw" | "ro" => {
                let html = directory_listing(path, true);
                respond(
                    stream,
                    200,
                    "text/html; charset=utf-8",
                    html.as_bytes(),
                );
                200
            }
            "vo" => {
                let html = directory_listing(path, false);
                respond(
                    stream,
                    200,
                    "text/html; charset=utf-8",
                    html.as_bytes(),
                );
                200
            }
            _ => {
                respond(stream, 403, "text/plain; charset=utf-8", b"Forbidden");
                403
            }
        }
    } else if path.is_file() {
        if permission == "rw" || permission == "ro" {
            match std::fs::read(path) {
                Ok(data) => {
                    let content_type = content_type_for(path);
                    if head {
                        respond_head(stream, 200, content_type, data.len());
                    } else {
                        respond(stream, 200, content_type, &data);
                    }
                    200
                }
                Err(_) => {
                    respond(stream, 404, "text/plain; charset=utf-8", b"Not Found");
                    404
                }
            }
        } else {
            respond(stream, 403, "text/plain; charset=utf-8", b"Forbidden");
            403
        }
    } else {
        respond(stream, 404, "text/plain; charset=utf-8", b"Not Found");
        404
    }
}

fn upload_file<S: Read + Write>(
    stream: &mut S,
    path: &Path,
    raw: &[u8],
    header_end: usize,
    content_length: usize,
    permission: &str,
) -> u16 {
    if permission != "rw" && permission != "wo" {
        respond(stream, 403, "text/plain; charset=utf-8", b"Forbidden");
        return 403;
    }
    let mut is_dir_request = path.is_dir();
    let path_text = path.to_string_lossy().to_string();
    if !is_dir_request && (path_text.ends_with('/') || path_text.ends_with('\\')) {
        is_dir_request = true;
    }
    if is_dir_request {
        return match std::fs::create_dir_all(path) {
            Ok(()) => {
                respond(stream, 201, "text/plain; charset=utf-8", b"Created");
                201
            }
            Err(error) => {
                let message = format!("创建目录失败：{}", error);
                respond(stream, 500, "text/plain; charset=utf-8", message.as_bytes());
                500
            }
        };
    }
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let mut file = match File::create(path) {
        Ok(file) => file,
        Err(error) => {
            let message = format!("写入失败：{}", error);
            respond(stream, 500, "text/plain; charset=utf-8", message.as_bytes());
            return 500;
        }
    };
    let initial = raw.get(header_end..).unwrap_or_default();
    let mut written = 0usize;
    if !initial.is_empty() {
        let take = initial.len().min(content_length);
        if file.write_all(&initial[..take]).is_err() {
            respond(stream, 500, "text/plain; charset=utf-8", b"Write Failed");
            return 500;
        }
        written += take;
    }
    let mut buffer = [0u8; 64 * 1024];
    while written < content_length {
        let want = (content_length - written).min(buffer.len());
        match stream.read(&mut buffer[..want]) {
            Ok(0) => break,
            Ok(size) => {
                if file.write_all(&buffer[..size]).is_err() {
                    respond(stream, 500, "text/plain; charset=utf-8", b"Write Failed");
                    return 500;
                }
                written += size;
            }
            Err(_) => break,
        }
    }
    respond(stream, 201, "text/plain; charset=utf-8", b"Created");
    201
}

fn delete_path(path: &Path, permission: &str) -> u16 {
    if permission != "rw" {
        return 403;
    }
    if path.is_dir() {
        if std::fs::remove_dir_all(path).is_ok() {
            200
        } else {
            500
        }
    } else if path.is_file() {
        if std::fs::remove_file(path).is_ok() {
            200
        } else {
            500
        }
    } else {
        404
    }
}

fn respond<S: Write>(stream: &mut S, status: u16, content_type: &str, body: &[u8]) {
    let header = format!(
        "HTTP/1.1 {} {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        status,
        reason(status),
        content_type,
        body.len()
    );
    let _ = stream.write_all(header.as_bytes());
    let _ = stream.write_all(body);
    let _ = stream.flush();
}

fn respond_head<S: Write>(stream: &mut S, status: u16, content_type: &str, length: usize) {
    let header = format!(
        "HTTP/1.1 {} {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        status,
        reason(status),
        content_type,
        length
    );
    let _ = stream.write_all(header.as_bytes());
    let _ = stream.flush();
}

fn record(
    tx: &Sender<WorkerMsg>,
    peer_ip: &str,
    user: &str,
    method: &str,
    path: &str,
    status: u16,
) {
    let _ = tx.send(WorkerMsg::NasAccess(AccessEvent {
        ip: peer_ip.to_owned(),
        user: user.to_owned(),
        method: method.to_owned(),
        path: path.to_owned(),
        status,
        time: now_hms(),
    }));
}

fn find_header_end(data: &[u8]) -> Option<usize> {
    data.windows(4)
        .position(|window| window == b"\r\n\r\n")
        .map(|position| position + 4)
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

fn directory_listing(dir: &Path, with_links: bool) -> String {
    let mut items: Vec<(String, bool)> = Vec::new();
    if let Ok(read_dir) = std::fs::read_dir(dir) {
        for entry in read_dir.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            items.push((name, entry.path().is_dir()));
        }
    }
    items.sort_by(|a, b| a.0.to_lowercase().cmp(&b.0.to_lowercase()));
    let mut body = String::new();
    body.push_str("<!doctype html><html><head><meta charset=\"utf-8\"><title>XiaoSi NAS</title>");
    body.push_str(
        "<style>body{font-family:Segoe UI,Microsoft YaHei;background:#202020;color:#eee;padding:24px}\
         a{color:#4cc2ff;text-decoration:none}li{line-height:1.8}</style></head><body>",
    );
    body.push_str(&format!("<h3>目录：{}</h3><ul>", dir.display()));
    if dir.parent().is_some() {
        body.push_str("<li><a href=\"../\">../</a></li>");
    }
    for (name, is_dir) in items {
        let suffix = if is_dir { "/" } else { "" };
        if with_links {
            let href = name.replace(' ', "%20");
            body.push_str(&format!(
                "<li><a href=\"{}{}\">{}{}</a></li>",
                href, suffix, name, suffix
            ));
        } else {
            body.push_str(&format!("<li>{}{}</li>", name, suffix));
        }
    }
    body.push_str("</ul></body></html>");
    body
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
        "zip" => "application/zip",
        _ => "application/octet-stream",
    }
}

fn reason(status: u16) -> &'static str {
    match status {
        200 => "OK",
        201 => "Created",
        401 => "Unauthorized",
        403 => "Forbidden",
        404 => "Not Found",
        405 => "Method Not Allowed",
        500 => "Internal Server Error",
        _ => "OK",
    }
}

pub fn now_hms_public() -> String {
    now_hms()
}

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

    fn basic(username: &str, password: &str) -> String {
        format!(
            "Basic {}",
            base64::engine::general_purpose::STANDARD
                .encode(format!("{}:{}", username, password))
        )
    }

    #[test]
    fn nas_generates_certificate() {
        let (cert, key) = ensure_certificate("127.0.0.1").unwrap();
        assert!(!cert.is_empty());
        assert!(!key.is_empty());
    }

    #[test]
    fn nas_auth_and_permissions() {
        let dir = std::env::temp_dir().join("xiaosi_nas_test");
        let _ = std::fs::remove_dir_all(&dir);
        let _ = std::fs::create_dir_all(&dir);
        std::fs::write(dir.join("hello.txt"), "hello").unwrap();

        let probe = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = probe.local_addr().unwrap().port();
        drop(probe);

        let accounts = Arc::new(Mutex::new(vec![
            NasAccount {
                username: "admin".to_owned(),
                password: "admin".to_owned(),
                permission: "rw".to_owned(),
            },
            NasAccount {
                username: "guest".to_owned(),
                password: "guest".to_owned(),
                permission: "ro".to_owned(),
            },
            NasAccount {
                username: "writer".to_owned(),
                password: "writer".to_owned(),
                permission: "wo".to_owned(),
            },
            NasAccount {
                username: "viewer".to_owned(),
                password: "viewer".to_owned(),
                permission: "vo".to_owned(),
            },
        ]));
        let (tx, rx) = std::sync::mpsc::channel();
        let server = start_http(
            tx,
            "127.0.0.1".to_owned(),
            port,
            dir.clone(),
            accounts.clone(),
        )
        .unwrap();
        std::thread::sleep(Duration::from_millis(250));
        let base = format!("http://127.0.0.1:{}", port);

        // 未认证 → 401
        let unauth = ureq::get(&format!("{}/hello.txt", base)).call();
        assert!(matches!(unauth, Err(ureq::Error::Status(401, _))));

        // 读写账号可以下载
        let body = ureq::get(&format!("{}/hello.txt", base))
            .set("Authorization", &basic("admin", "admin"))
            .call()
            .unwrap()
            .into_string()
            .unwrap();
        assert_eq!(body, "hello");

        // 只写账号可以上传
        let upload = ureq::put(&format!("{}/upload.txt", base))
            .set("Authorization", &basic("writer", "writer"))
            .send_bytes(b"data");
        assert!(upload.is_ok());

        // 只查看账号不能下载文件
        let viewer = ureq::get(&format!("{}/hello.txt", base))
            .set("Authorization", &basic("viewer", "viewer"))
            .call();
        assert!(matches!(viewer, Err(ureq::Error::Status(403, _))));

        // 只读账号不能删除
        let delete = ureq::delete(&format!("{}/hello.txt", base))
            .set("Authorization", &basic("guest", "guest"))
            .call();
        assert!(matches!(delete, Err(ureq::Error::Status(403, _))));

        // 访问记录应已回传
        std::thread::sleep(Duration::from_millis(150));
        assert!(rx.try_iter().count() > 0);

        server.stop();
        let _ = std::fs::remove_dir_all(&dir);
    }
}
