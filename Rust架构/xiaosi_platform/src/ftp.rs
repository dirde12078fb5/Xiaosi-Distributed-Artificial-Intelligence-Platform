// SPDX-License-Identifier: MIT
// Copyright (c) 2026 小思分布式人工智能平台
use crate::app::WorkerMsg;
use crate::nas::NasAccount;
use std::fs::File;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};
use std::time::Duration;

pub struct FtpServer {
    stop: Arc<AtomicBool>,
    pub addr: String,
}

impl FtpServer {
    pub fn stop(&self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

pub fn start_ftp(
    tx: Sender<WorkerMsg>,
    ip: String,
    port: u16,
    root: PathBuf,
    accounts: Arc<Mutex<Vec<NasAccount>>>,
) -> Result<FtpServer, String> {
    let listener = TcpListener::bind((ip.as_str(), port))
        .map_err(|error| format!("FTP 端口绑定失败：{}", error))?;
    let _ = listener.set_nonblocking(true);
    let stop = Arc::new(AtomicBool::new(false));
    let flag = stop.clone();
    let bind_ip = ip.clone();
    let display_root = root.display().to_string();
    let thread_tx = tx.clone();
    std::thread::spawn(move || {
        let _ = thread_tx.send(WorkerMsg::NetProLog(format!(
            "NAS FTP 服务已启动：ftp://{}:{}/ · 目录 {}",
            bind_ip, port, display_root
        )));
        while !flag.load(Ordering::Relaxed) {
            match listener.accept() {
                Ok((stream, peer)) => {
                    let _ = stream.set_nonblocking(false);
                    let session_tx = thread_tx.clone();
                    let session_root = root.clone();
                    let session_accounts = accounts.clone();
                    let peer_ip = peer.ip().to_string();
                    std::thread::spawn(move || {
                        session(stream, peer_ip, session_root, session_accounts, session_tx);
                    });
                }
                Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                    std::thread::sleep(Duration::from_millis(80));
                }
                Err(_) => break,
            }
        }
        let _ = thread_tx.send(WorkerMsg::NetProLog(format!(
            "NAS FTP 服务已停止：ftp://{}:{}/",
            bind_ip, port
        )));
    });
    Ok(FtpServer {
        stop,
        addr: format!("ftp://{}:{}/", ip, port),
    })
}

fn session(
    stream: TcpStream,
    peer_ip: String,
    root: PathBuf,
    accounts: Arc<Mutex<Vec<NasAccount>>>,
    tx: Sender<WorkerMsg>,
) {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(300)));
    let Ok(mut writer) = stream.try_clone() else {
        return;
    };
    let mut reader = BufReader::new(stream);
    send(&mut writer, "220 XiaoSi NAS FTP ready");

    let mut cwd = PathBuf::new();
    let mut user = String::new();
    let mut permission: Option<String> = None;
    let mut passive: Option<TcpListener> = None;

    loop {
        let mut line = String::new();
        match reader.read_line(&mut line) {
            Ok(0) => break,
            Ok(_) => {}
            Err(_) => break,
        }
        let line = line.trim_end_matches(['\r', '\n']).to_owned();
        if line.is_empty() {
            continue;
        }
        let (command, argument) = match line.split_once(' ') {
            Some((command, argument)) => (command.to_ascii_uppercase(), argument.trim().to_owned()),
            None => (line.to_ascii_uppercase(), String::new()),
        };

        match command.as_str() {
            "USER" => {
                user = argument;
                permission = None;
                send(&mut writer, "331 Password required");
            }
            "PASS" => {
                let found = accounts
                    .lock()
                    .ok()
                    .and_then(|list| {
                        list.iter()
                            .find(|account| account.username == user && account.password == argument)
                            .map(|account| account.permission.clone())
                    });
                match found {
                    Some(value) => {
                        permission = Some(value);
                        record(&tx, &peer_ip, &user, "FTP LOGIN", "/", 230);
                        send(&mut writer, "230 Login successful");
                    }
                    None => {
                        record(&tx, &peer_ip, &user, "FTP LOGIN", "/", 530);
                        send(&mut writer, "530 Login incorrect");
                    }
                }
            }
            "SYST" => send(&mut writer, "215 UNIX Type: L8"),
            "FEAT" => send(
                &mut writer,
                "211-Features:\r\n UTF8\r\n PASV\r\n EPSV\r\n SIZE\r\n211 End",
            ),
            "OPTS" => send(&mut writer, "200 OK"),
            "NOOP" => send(&mut writer, "200 OK"),
            "TYPE" => send(&mut writer, "200 Type set"),
            "PWD" => {
                let display = format!("/{}", cwd.display()).replace('\\', "/");
                let display = if display == "/." { "/".to_owned() } else { display };
                send(&mut writer, &format!("257 \"{}\" is current directory", display));
            }
            "CWD" => {
                let Some(_perm) = permission.clone() else {
                    send(&mut writer, "530 Please login first");
                    continue;
                };
                let Some((path, relative)) = resolve(&root, &cwd, &argument) else {
                    send(&mut writer, "550 Invalid path");
                    continue;
                };
                if path.is_dir() {
                    cwd = relative;
                    send(&mut writer, "250 Directory changed");
                } else {
                    send(&mut writer, "550 Directory not found");
                }
            }
            "PASV" | "EPSV" => {
                let Some(_perm) = permission.clone() else {
                    send(&mut writer, "530 Please login first");
                    continue;
                };
                match open_passive(&writer) {
                    Some((listener, port, ip_text)) => {
                        passive = Some(listener);
                        if command == "PASV" {
                            let octets: Vec<String> =
                                ip_text.split('.').map(str::to_owned).collect();
                            if octets.len() == 4 {
                                send(
                                    &mut writer,
                                    &format!(
                                        "227 Entering Passive Mode ({},{},{},{},{},{})",
                                        octets[0],
                                        octets[1],
                                        octets[2],
                                        octets[3],
                                        port / 256,
                                        port % 256
                                    ),
                                );
                            } else {
                                send(&mut writer, "425 Cannot open passive connection");
                            }
                        } else {
                            send(
                                &mut writer,
                                &format!("229 Entering Extended Passive Mode (|||{}|)", port),
                            );
                        }
                    }
                    None => {
                        send(&mut writer, "425 Cannot open passive connection");
                    }
                }
            }
            "LIST" | "NLST" => {
                let Some(perm) = permission.clone() else {
                    send(&mut writer, "530 Please login first");
                    continue;
                };
                if !can_list(&perm) {
                    send(&mut writer, "550 Permission denied");
                    record(&tx, &peer_ip, &user, "FTP LIST", &argument, 550);
                    continue;
                }
                let argument = if argument.starts_with('-') {
                    String::new()
                } else {
                    argument
                };
                let Some((path, relative)) = resolve(&root, &cwd, &argument) else {
                    send(&mut writer, "550 Invalid path");
                    continue;
                };
                let lines = if path.is_dir() {
                    list_lines(&path)
                } else if path.is_file() {
                    vec![entry_line(
                        &path,
                        path.file_name()
                            .unwrap_or_else(|| std::ffi::OsStr::new("")),
                    )]
                } else {
                    Vec::new()
                };
                send(&mut writer, "150 Opening data connection");
                match take_data(&mut passive) {
                    Some(mut data) => {
                        let _ = data.write_all(lines.join("\r\n").as_bytes());
                        let _ = data.write_all(b"\r\n");
                        let _ = data.flush();
                        send(&mut writer, "226 Transfer complete");
                        record(&tx, &peer_ip, &user, "FTP LIST", &relative.display().to_string(), 226);
                    }
                    None => {
                        send(&mut writer, "425 Use PASV first");
                    }
                }
            }
            "RETR" => {
                let Some(perm) = permission.clone() else {
                    send(&mut writer, "530 Please login first");
                    continue;
                };
                if !can_read(&perm) {
                    send(&mut writer, "550 Permission denied");
                    record(&tx, &peer_ip, &user, "FTP RETR", &argument, 550);
                    continue;
                }
                let Some((path, relative)) = resolve(&root, &cwd, &argument) else {
                    send(&mut writer, "550 Invalid path");
                    continue;
                };
                let Ok(mut file) = File::open(&path) else {
                    send(&mut writer, "550 File not found");
                    record(&tx, &peer_ip, &user, "FTP RETR", &argument, 550);
                    continue;
                };
                send(&mut writer, "150 Opening data connection");
                match take_data(&mut passive) {
                    Some(mut data) => {
                        let mut buffer = [0u8; 64 * 1024];
                        let mut ok = true;
                        loop {
                            match file.read(&mut buffer) {
                                Ok(0) => break,
                                Ok(size) => {
                                    if data.write_all(&buffer[..size]).is_err() {
                                        ok = false;
                                        break;
                                    }
                                }
                                Err(_) => {
                                    ok = false;
                                    break;
                                }
                            }
                        }
                        let _ = data.flush();
                        if ok {
                            send(&mut writer, "226 Transfer complete");
                            record(
                                &tx,
                                &peer_ip,
                                &user,
                                "FTP RETR",
                                &relative.display().to_string(),
                                226,
                            );
                        } else {
                            send(&mut writer, "426 Transfer aborted");
                        }
                    }
                    None => {
                        send(&mut writer, "425 Use PASV first");
                    }
                }
            }
            "STOR" | "APPE" => {
                let Some(perm) = permission.clone() else {
                    send(&mut writer, "530 Please login first");
                    continue;
                };
                if !can_write(&perm) {
                    send(&mut writer, "550 Permission denied");
                    record(&tx, &peer_ip, &user, "FTP STOR", &argument, 550);
                    continue;
                }
                let Some((path, relative)) = resolve(&root, &cwd, &argument) else {
                    send(&mut writer, "550 Invalid path");
                    continue;
                };
                if let Some(parent) = path.parent() {
                    let _ = std::fs::create_dir_all(parent);
                }
                let file = if command == "APPE" {
                    std::fs::OpenOptions::new().create(true).append(true).open(&path)
                } else {
                    File::create(&path)
                };
                let Ok(mut file) = file else {
                    send(&mut writer, "550 Cannot create file");
                    continue;
                };
                send(&mut writer, "150 Opening data connection");
                match take_data(&mut passive) {
                    Some(mut data) => {
                        let mut buffer = [0u8; 64 * 1024];
                        while let Ok(size) = data.read(&mut buffer) {
                            if size == 0 {
                                break;
                            }
                            if file.write_all(&buffer[..size]).is_err() {
                                break;
                            }
                        }
                        let _ = file.flush();
                        send(&mut writer, "226 Transfer complete");
                        record(
                            &tx,
                            &peer_ip,
                            &user,
                            "FTP STOR",
                            &relative.display().to_string(),
                            226,
                        );
                    }
                    None => {
                        send(&mut writer, "425 Use PASV first");
                    }
                }
            }
            "DELE" => {
                let Some(perm) = permission.clone() else {
                    send(&mut writer, "530 Please login first");
                    continue;
                };
                if !can_delete(&perm) {
                    send(&mut writer, "550 Permission denied");
                    continue;
                }
                let Some((path, relative)) = resolve(&root, &cwd, &argument) else {
                    send(&mut writer, "550 Invalid path");
                    continue;
                };
                if path.is_file() && std::fs::remove_file(&path).is_ok() {
                    send(&mut writer, "250 File deleted");
                    record(
                        &tx,
                        &peer_ip,
                        &user,
                        "FTP DELE",
                        &relative.display().to_string(),
                        250,
                    );
                } else {
                    send(&mut writer, "550 Delete failed");
                }
            }
            "MKD" => {
                let Some(perm) = permission.clone() else {
                    send(&mut writer, "530 Please login first");
                    continue;
                };
                if !can_write(&perm) {
                    send(&mut writer, "550 Permission denied");
                    continue;
                }
                let Some((path, _relative)) = resolve(&root, &cwd, &argument) else {
                    send(&mut writer, "550 Invalid path");
                    continue;
                };
                if std::fs::create_dir_all(&path).is_ok() {
                    send(&mut writer, "257 Directory created");
                } else {
                    send(&mut writer, "550 Create directory failed");
                }
            }
            "RMD" => {
                let Some(perm) = permission.clone() else {
                    send(&mut writer, "530 Please login first");
                    continue;
                };
                if !can_delete(&perm) {
                    send(&mut writer, "550 Permission denied");
                    continue;
                }
                let Some((path, _relative)) = resolve(&root, &cwd, &argument) else {
                    send(&mut writer, "550 Invalid path");
                    continue;
                };
                if std::fs::remove_dir_all(&path).is_ok() {
                    send(&mut writer, "250 Directory removed");
                } else {
                    send(&mut writer, "550 Remove failed");
                }
            }
            "SIZE" => {
                let Some(perm) = permission.clone() else {
                    send(&mut writer, "530 Please login first");
                    continue;
                };
                if !can_read(&perm) {
                    send(&mut writer, "550 Permission denied");
                    continue;
                }
                let Some((path, _relative)) = resolve(&root, &cwd, &argument) else {
                    send(&mut writer, "550 Invalid path");
                    continue;
                };
                match std::fs::metadata(&path) {
                    Ok(metadata) if metadata.is_file() => {
                        send(&mut writer, &format!("213 {}", metadata.len()))
                    }
                    _ => send(&mut writer, "550 File not found"),
                }
            }
            "QUIT" => {
                send(&mut writer, "221 Goodbye");
                break;
            }
            _ => send(&mut writer, "502 Command not implemented"),
        }
    }
}

fn send(stream: &mut TcpStream, message: &str) {
    let _ = stream.write_all(format!("{}\r\n", message).as_bytes());
    let _ = stream.flush();
}

fn open_passive(control: &TcpStream) -> Option<(TcpListener, u16, String)> {
    let local_ip = control.local_addr().ok()?.ip();
    let listener = TcpListener::bind((local_ip, 0)).ok()?;
    let port = listener.local_addr().ok()?.port();
    Some((listener, port, local_ip.to_string()))
}

fn take_data(passive: &mut Option<TcpListener>) -> Option<TcpStream> {
    let listener = passive.take()?;
    let _ = listener.set_nonblocking(true);
    for _ in 0..50 {
        if let Ok((stream, _)) = listener.accept() {
            let _ = stream.set_nonblocking(false);
            return Some(stream);
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    None
}

fn resolve(root: &Path, cwd: &Path, argument: &str) -> Option<(PathBuf, PathBuf)> {
    let mut relative = cwd.to_path_buf();
    let trimmed = argument.trim().trim_start_matches('/');
    for part in trimmed.split(['/', '\\']) {
        match part {
            "" | "." => {}
            ".." => {
                relative.pop();
            }
            other => relative.push(other),
        }
    }
    Some((root.join(&relative), relative))
}

fn can_list(permission: &str) -> bool {
    matches!(permission, "rw" | "ro" | "vo")
}

fn can_read(permission: &str) -> bool {
    matches!(permission, "rw" | "ro")
}

fn can_write(permission: &str) -> bool {
    matches!(permission, "rw" | "wo")
}

fn can_delete(permission: &str) -> bool {
    permission == "rw"
}

fn list_lines(dir: &Path) -> Vec<String> {
    let mut lines = Vec::new();
    if let Ok(entries) = std::fs::read_dir(dir) {
        for entry in entries.flatten() {
            lines.push(entry_line(&entry.path(), &entry.file_name()));
        }
    }
    lines.sort();
    lines
}

fn entry_line(path: &Path, name: &std::ffi::OsStr) -> String {
    let metadata = std::fs::metadata(path).ok();
    let is_dir = metadata.as_ref().map(|item| item.is_dir()).unwrap_or(false);
    let size = metadata.as_ref().map(|item| item.len()).unwrap_or(0);
    format!(
        "{}rw-r--r-- 1 owner group {:>10} Jan 01 00:00 {}{}",
        if is_dir { "d" } else { "-" },
        size,
        name.to_string_lossy(),
        if is_dir { "/" } else { "" }
    )
}

fn record(
    tx: &Sender<WorkerMsg>,
    peer_ip: &str,
    user: &str,
    method: &str,
    path: &str,
    status: u16,
) {
    let _ = tx.send(WorkerMsg::NasAccess(crate::nas::AccessEvent {
        ip: peer_ip.to_owned(),
        user: user.to_owned(),
        method: method.to_owned(),
        path: path.to_owned(),
        status,
        time: crate::nas::now_hms_public(),
    }));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read_reply(reader: &mut BufReader<TcpStream>) -> String {
        let mut line = String::new();
        let _ = reader.read_line(&mut line);
        line.trim().to_owned()
    }

    #[test]
    fn ftp_login_and_retr() {
        let dir = std::env::temp_dir().join("xiaosi_ftp_test");
        let _ = std::fs::remove_dir_all(&dir);
        let _ = std::fs::create_dir_all(&dir);
        std::fs::write(dir.join("hello.txt"), "hello").unwrap();

        let probe = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = probe.local_addr().unwrap().port();
        drop(probe);

        let accounts = Arc::new(Mutex::new(vec![NasAccount {
            username: "admin".to_owned(),
            password: "admin".to_owned(),
            permission: "rw".to_owned(),
        }]));
        let (tx, _rx) = std::sync::mpsc::channel();
        let server = start_ftp(
            tx,
            "127.0.0.1".to_owned(),
            port,
            dir.clone(),
            accounts,
        )
        .unwrap();
        std::thread::sleep(Duration::from_millis(250));

        let control = TcpStream::connect(("127.0.0.1", port)).unwrap();
        control
            .set_read_timeout(Some(Duration::from_secs(5)))
            .unwrap();
        let mut writer = control.try_clone().unwrap();
        let mut reader = BufReader::new(control);
        assert!(read_reply(&mut reader).starts_with("220"));

        writer.write_all(b"USER admin\r\n").unwrap();
        let reply = read_reply(&mut reader);
        assert!(reply.starts_with("331"), "USER reply: {:?}", reply);
        writer.write_all(b"PASS admin\r\n").unwrap();
        assert!(read_reply(&mut reader).starts_with("230"));

        writer.write_all(b"PASV\r\n").unwrap();
        let pasv = read_reply(&mut reader);
        let numbers: Vec<u32> = pasv
            .split(['(', ')', ','])
            .filter_map(|part| part.trim().parse::<u32>().ok())
            .collect();
        assert!(numbers.len() >= 2);
        let data_port = (numbers[numbers.len() - 2] * 256 + numbers[numbers.len() - 1]) as u16;
        let mut data = TcpStream::connect(("127.0.0.1", data_port)).unwrap();
        data.set_read_timeout(Some(Duration::from_secs(5))).unwrap();

        writer.write_all(b"RETR hello.txt\r\n").unwrap();
        assert!(read_reply(&mut reader).starts_with("150"));
        let mut body = Vec::new();
        let _ = data.read_to_end(&mut body);
        assert_eq!(String::from_utf8_lossy(&body), "hello");
        assert!(read_reply(&mut reader).starts_with("226"));

        writer.write_all(b"QUIT\r\n").unwrap();
        assert!(read_reply(&mut reader).starts_with("221"));
        server.stop();
        let _ = std::fs::remove_dir_all(&dir);
    }
}
