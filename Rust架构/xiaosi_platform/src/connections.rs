// SPDX-License-Identifier: MIT
// Copyright (c) 2026 小思分布式人工智能平台
use std::collections::HashMap;
use std::time::Instant;

#[derive(Clone, Default)]
pub struct ConnectionRow {
    pub name: String,
    pub pid: u32,
    pub proto: String,
    pub local: String,
    pub remote: String,
    pub status: String,
}

#[derive(Default)]
pub struct ConnectionsState {
    pub rows: Vec<ConnectionRow>,
    pub filter: String,
    pub selected: Option<usize>,
    pub last_refresh: Option<Instant>,
    pub pending_kill: Option<(u32, String)>,
}

/// 采集当前 TCP / UDP 连接：GetExtendedTcpTable / GetExtendedUdpTable。
pub fn collect(names: &HashMap<u32, String>) -> Vec<ConnectionRow> {
    let mut rows: Vec<ConnectionRow> = Vec::new();
    #[cfg(windows)]
    {
        collect_windows(&mut rows, names);
    }
    #[cfg(not(windows))]
    {
        let _ = names;
    }
    rows.sort_by(|a, b| {
        a.name
            .to_lowercase()
            .cmp(&b.name.to_lowercase())
            .then_with(|| a.local.cmp(&b.local))
    });
    rows
}

pub fn kill_process(pid: u32) -> Result<(), String> {
    if pid == 0 {
        return Err("系统空闲进程无法结束".to_owned());
    }
    if pid == std::process::id() {
        return Err("不能结束当前程序自身".to_owned());
    }
    let mut command = std::process::Command::new("taskkill");
    command.args(["/PID", &pid.to_string(), "/F", "/T"]);
    hide_window(&mut command);
    match command.output() {
        Ok(output) if output.status.success() => Ok(()),
        Ok(output) => {
            let stderr = String::from_utf8_lossy(&output.stderr);
            let stdout = String::from_utf8_lossy(&output.stdout);
            let detail = if stderr.trim().is_empty() {
                stdout.trim()
            } else {
                stderr.trim()
            };
            Err(format!("结束进程失败：{}", detail))
        }
        Err(error) => Err(format!("结束进程失败：{}", error)),
    }
}

#[cfg(windows)]
fn collect_windows(rows: &mut Vec<ConnectionRow>, names: &HashMap<u32, String>) {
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

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct MibUdpRow {
        local_addr: u32,
        local_port: u32,
        pid: u32,
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct MibUdp6Row {
        local_addr: [u8; 16],
        local_scope: u32,
        local_port: u32,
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
        fn GetExtendedUdpTable(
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
    const TCP_TABLE_OWNER_PID_ALL: u32 = 5;
    const UDP_TABLE_OWNER_PID: u32 = 1;

    unsafe fn query(
        function: unsafe extern "system" fn(
            *mut c_void,
            *mut u32,
            i32,
            u32,
            u32,
            u32,
        ) -> u32,
        af: u32,
        class: u32,
    ) -> Vec<u8> {
        let mut size: u32 = 0;
        let _ = function(
            std::ptr::null_mut(),
            &mut size,
            0,
            af,
            class,
            0,
        );
        if size == 0 {
            return Vec::new();
        }
        let mut buffer = vec![0u8; size as usize];
        let result = function(
            buffer.as_mut_ptr() as *mut c_void,
            &mut size,
            0,
            af,
            class,
            0,
        );
        if result != 0 {
            return Vec::new();
        }
        buffer.truncate(size as usize);
        buffer
    }

    fn port_from_net(port: u32) -> u16 {
        u16::from_be((port & 0xFFFF) as u16)
    }

    fn ipv4_text(addr: u32) -> String {
        std::net::Ipv4Addr::from(addr.to_le_bytes()).to_string()
    }

    fn ipv6_text(addr: &[u8; 16], scope: u32) -> String {
        let ip = std::net::Ipv6Addr::from(*addr);
        if scope == 0 {
            ip.to_string()
        } else {
            format!("{}%{}", ip, scope)
        }
    }

    fn name_of(names: &HashMap<u32, String>, pid: u32) -> String {
        if pid == 0 {
            return "系统".to_owned();
        }
        names
            .get(&pid)
            .cloned()
            .unwrap_or_else(|| format!("PID {}", pid))
    }

    fn state_text(state: u32) -> String {
        match state {
            1 => "已关闭",
            2 => "监听",
            3 => "同步发送",
            4 => "同步接收",
            5 => "已建立",
            6 => "结束等待 1",
            7 => "结束等待 2",
            8 => "关闭等待",
            9 => "关闭中",
            10 => "最后确认",
            11 => "等待",
            12 => "已删除",
            _ => "—",
        }
        .to_owned()
    }

    unsafe {
        // TCP IPv4
        let buffer = query(GetExtendedTcpTable, AF_INET, TCP_TABLE_OWNER_PID_ALL);
        if buffer.len() >= 4 {
            let count = u32::from_ne_bytes([buffer[0], buffer[1], buffer[2], buffer[3]]) as usize;
            let ptr = buffer.as_ptr().add(4) as *const MibTcpRow;
            for index in 0..count {
                let row = std::ptr::read_unaligned(ptr.add(index));
                rows.push(ConnectionRow {
                    name: name_of(names, row.pid),
                    pid: row.pid,
                    proto: "TCP".to_owned(),
                    local: format!("{}:{}", ipv4_text(row.local_addr), port_from_net(row.local_port)),
                    remote: if row.remote_addr == 0 && row.remote_port == 0 {
                        String::new()
                    } else {
                        format!(
                            "{}:{}",
                            ipv4_text(row.remote_addr),
                            port_from_net(row.remote_port)
                        )
                    },
                    status: state_text(row.state),
                });
            }
        }

        // TCP IPv6
        let buffer = query(GetExtendedTcpTable, AF_INET6, TCP_TABLE_OWNER_PID_ALL);
        if buffer.len() >= 4 {
            let count = u32::from_ne_bytes([buffer[0], buffer[1], buffer[2], buffer[3]]) as usize;
            let ptr = buffer.as_ptr().add(4) as *const MibTcp6Row;
            for index in 0..count {
                let row = std::ptr::read_unaligned(ptr.add(index));
                rows.push(ConnectionRow {
                    name: name_of(names, row.pid),
                    pid: row.pid,
                    proto: "TCP".to_owned(),
                    local: format!(
                        "{}:{}",
                        ipv6_text(&row.local_addr, row.local_scope),
                        port_from_net(row.local_port)
                    ),
                    remote: if row.remote_port == 0 {
                        String::new()
                    } else {
                        format!(
                            "{}:{}",
                            ipv6_text(&row.remote_addr, row.remote_scope),
                            port_from_net(row.remote_port)
                        )
                    },
                    status: state_text(row.state),
                });
            }
        }

        // UDP IPv4
        let buffer = query(GetExtendedUdpTable, AF_INET, UDP_TABLE_OWNER_PID);
        if buffer.len() >= 4 {
            let count = u32::from_ne_bytes([buffer[0], buffer[1], buffer[2], buffer[3]]) as usize;
            let ptr = buffer.as_ptr().add(4) as *const MibUdpRow;
            for index in 0..count {
                let row = std::ptr::read_unaligned(ptr.add(index));
                rows.push(ConnectionRow {
                    name: name_of(names, row.pid),
                    pid: row.pid,
                    proto: "UDP".to_owned(),
                    local: format!("{}:{}", ipv4_text(row.local_addr), port_from_net(row.local_port)),
                    remote: String::new(),
                    status: "—".to_owned(),
                });
            }
        }

        // UDP IPv6
        let buffer = query(GetExtendedUdpTable, AF_INET6, UDP_TABLE_OWNER_PID);
        if buffer.len() >= 4 {
            let count = u32::from_ne_bytes([buffer[0], buffer[1], buffer[2], buffer[3]]) as usize;
            let ptr = buffer.as_ptr().add(4) as *const MibUdp6Row;
            for index in 0..count {
                let row = std::ptr::read_unaligned(ptr.add(index));
                rows.push(ConnectionRow {
                    name: name_of(names, row.pid),
                    pid: row.pid,
                    proto: "UDP".to_owned(),
                    local: format!(
                        "{}:{}",
                        ipv6_text(&row.local_addr, row.local_scope),
                        port_from_net(row.local_port)
                    ),
                    remote: String::new(),
                    status: "—".to_owned(),
                });
            }
        }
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
