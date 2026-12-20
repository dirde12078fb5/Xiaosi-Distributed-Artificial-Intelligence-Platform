# 小思超级多版本NAS 3（第三代NAS）

<p align="center">
  <img src="https://img.shields.io/badge/Version-3.0-brightgreen.svg" alt="Version">
  <img src="https://img.shields.io/badge/Generation-3rd-orange.svg" alt="Generation">
  <img src="https://img.shields.io/badge/Python-3.8+-blue.svg" alt="Python">
  <img src="https://img.shields.io/badge/Platform-Windows%20%7C%20Linux%20%7C%20Mac-lightgrey.svg" alt="Platform">
  <img src="https://img.shields.io/badge/License-MIT-blue.svg" alt="License">
</p>

小思超级多版本NAS服务的**第三代**，代号 **NAS 3**。

面向外网通服场景的文件服务中枢：把 HTTP、HTTPS、FTP 三类文件服务、多账号四档权限、自签名证书、登录用户与来源 IP 访问记录、外网组网（P2P）统一收进一个可独立运行的服务端。

---

## 🚀 第三代升级点（对比第二代）

| 能力 | 第二代 | 第三代（NAS 3） |
|------|--------|-----------------|
| 文件服务 | 以存储卷 / SMB / 推送为主 | HTTP / HTTPS / FTP 三类文件服务统一引擎 |
| 权限体系 | 用户 CRUD | 多账号 + 四档权限：rw / ro / wo / vo |
| 账号生效 | 需重启 | HTTP/HTTPS 每次请求实时读取账号表，改完立即生效 |
| 加密访问 | 无 | 自动生成 10 年有效期自签名证书（cryptography 或 openssl） |
| 访问审计 | 无 | 按 IP + 用户聚合：请求数、首次登录、最后活动、最近操作 |
| 组网 | 局域网推送 | 外网组网（P2P）监听与连接 |
| 状态查询 | 各语言各自实现 | 统一 `/_nas3/status` JSON 接口 |
| 依赖 | 零依赖 | 核心零依赖，HTTPS 证书与 FTP 为可选增强 |

---

## 📋 目录

- [快速开始](#-快速开始)
- [权限矩阵](#-权限矩阵)
- [HTTP 接口](#-http-接口)
- [配置说明](#-配置说明)
- [命令行参数](#-命令行参数)
- [目录结构](#-目录结构)
- [安全说明](#-安全说明)
- [更新日志](#-更新日志)

---

## 🚀 快速开始

### 方式一：启动脚本

**Windows:**

```bat
start.bat
```

或进入 `python` 目录双击 `start.bat`。

**Linux / macOS:**

```bash
chmod +x start.sh python/start.sh
./start.sh
```

### 方式二：直接运行

```bash
cd python
python nas_server.py
```

### 访问服务

- HTTP 文件服务：<http://localhost:8080>
- HTTPS 加密服务：<https://localhost:4433>
- 默认账号密码：`admin / admin`（权限 rw）
- 状态接口：<http://localhost:8080/_nas3/status>（需 rw 账号）

首次访问 HTTPS 会提示证书不受信任，这是自签名证书的正常现象，选择「继续访问」即可。

### 可选依赖

核心 HTTP / HTTPS（openssl 兜底）/ P2P 仅使用 Python 标准库。以下为可选增强：

```bash
pip install cryptography   # HTTPS 自签名证书（未安装时回退系统 openssl）
pip install pyftpdlib      # FTP 文件服务（未安装时自动跳过 FTP）
```

---

## 🔐 权限矩阵

| 权限档位 | 浏览目录 | 下载文件 | 上传 / 新建目录 | 删除 | 说明 |
|----------|----------|----------|-----------------|------|------|
| `rw` 读写 | ✅ | ✅ | ✅ | ✅ | 完整读写权限 |
| `ro` 只读取 | ✅ | ✅ | ❌ | ❌ | 只能浏览与下载 |
| `wo` 只写入 | 仅上传页 | ❌ | ✅ | ❌ | 不暴露目录内容，只给上传入口 |
| `vo` 只查看 | ✅ | ❌ | ❌ | ❌ | 能看到文件条目，但没有下载链接 |

FTP 权限按档位自动映射为对应字母：

| 权限档位 | FTP 权限字母 |
|----------|--------------|
| `rw` | `elradfmw` |
| `ro` | `elr` |
| `wo` | `efamw` |
| `vo` | `el` |

---

## 📚 HTTP 接口

| 方法 | 路径 | 说明 | 所需权限 |
|------|------|------|----------|
| `GET` / `HEAD` | `/`、`/目录/` | 目录浏览（HTML 页面） | list |
| `GET` / `HEAD` | `/文件` | 文件下载 | download |
| `PUT` | `/文件` | 上传或覆盖文件，请求体即文件内容 | write |
| `DELETE` | `/文件`、`/空目录` | 删除文件或空目录 | delete |
| `MKCOL` | `/目录` | 新建目录 | write |
| `GET` | `/_nas3/status` | 服务状态、账号列表、访问记录、最近日志（JSON） | rw |

所有接口均使用 HTTP Basic Auth 认证；未配置任何账号时视为免认证并默认 rw。

上传采用临时文件 + 原子替换：请求体未收全时自动删除临时文件，原文件保持不变，不会留下半截文件。

---

## ⚙️ 配置说明

默认读取项目根目录的 `config.json`，相对路径均以配置文件所在目录为基准：

```json
{
  "server": {
    "host": "0.0.0.0",
    "http_port": 8080,
    "https_port": 4433,
    "ftp_port": 2121,
    "p2p_port": 20250
  },
  "storage": {
    "web_dir": "./nas_data",
    "ftp_dir": "./nas_data"
  },
  "accounts": [
    { "user": "admin", "pwd": "admin", "perm": "rw" }
  ],
  "tls": {
    "cert_dir": "./tls",
    "days": 3650
  },
  "features": {
    "http": true,
    "https": true,
    "ftp": true,
    "p2p": false
  }
}
```

| 字段 | 说明 |
|------|------|
| `server.host` | 绑定地址，`0.0.0.0` 表示监听全部网卡 |
| `server.http_port` | HTTP 端口，默认 8080 |
| `server.https_port` | HTTPS 端口，默认 4433 |
| `server.ftp_port` | FTP 端口，默认 2121 |
| `server.p2p_port` | 外网组网端口，默认 20250 |
| `storage.web_dir` | HTTP / HTTPS 共享目录 |
| `storage.ftp_dir` | FTP 共享目录 |
| `accounts` | 账号表：`user` 用户名、`pwd` 密码、`perm` 权限档位 |
| `tls.cert_dir` | 自签名证书存放目录 |
| `tls.days` | 证书有效期（天），默认 3650 |
| `features` | 各服务开关：http / https / ftp / p2p |

---

## 🖥️ 命令行参数

```bash
python nas_server.py [选项]
```

| 参数 | 说明 |
|------|------|
| `--config PATH` | 指定配置文件路径 |
| `--host IP` | 覆盖监听地址 |
| `--http-port N` | 覆盖 HTTP 端口 |
| `--https-port N` | 覆盖 HTTPS 端口 |
| `--ftp-port N` | 覆盖 FTP 端口 |
| `--p2p-port N` | 覆盖 P2P 组网端口 |
| `--dir PATH` | 覆盖 HTTP / HTTPS / FTP 共享目录 |
| `--no-http` / `--no-https` / `--no-ftp` / `--no-p2p` | 本次不启动对应服务 |
| `--p2p-connect IP:端口` | 连接对端组网后退出 |
| `--list-users` | 列出账号后退出 |
| `--add-user USER PWD PERM` | 添加或更新账号后退出 |
| `--del-user USER` | 删除账号后退出（至少保留一个有效账号） |

示例：

```bash
# 换端口并指定共享目录
python nas_server.py --http-port 9000 --dir D:\Share

# 添加一个只读账号
python nas_server.py --add-user reader 123456 ro

# 连接对端组网
python nas_server.py --p2p-connect 192.168.1.10:20250
```

---

## 📁 目录结构

```
小思超级多版本NAS 3/
├── README.md              # 项目总览（本文档）
├── LICENSE                # MIT 许可证
├── config.json            # 默认配置文件
├── start.bat              # Windows 根启动脚本
├── start.sh               # Linux / macOS 根启动脚本
└── python/
    ├── nas_server.py      # NAS 3 独立服务端实现
    ├── README.md          # Python 版本说明
    ├── requirements.txt   # 可选依赖说明
    ├── start.bat          # Windows 启动脚本
    └── start.sh           # Linux / macOS 启动脚本
```

运行后会自动创建：

- `nas_data/`：共享目录
- `tls/`：自签名证书目录（`nas3_cert.pem`、`nas3_key.pem`）

---

## 🛡️ 安全说明

- 所有写操作都会把路径解析到服务目录内，禁止通过 `../` 跳出目录
- HTTP / HTTPS 每次请求实时读取账号表，修改密码或权限后立即生效
- 密码比对使用 `secrets.compare_digest`，避免时序攻击
- 上传采用临时文件 + 原子替换，客户端中途断开不会破坏原文件
- HTTPS 证书 SAN 覆盖 `localhost`、`xiaosi-nas.local`、`127.0.0.1` 及当前绑定 IP
- 默认账号为 `admin / admin`，对外提供服务前请及时修改

---

## 📝 更新日志

### v3.0.0 (2026-12-20)

**第三代 NAS（NAS 3）首发：**

- ✨ HTTP / HTTPS / FTP 三类文件服务统一引擎
- ✨ 多账号 + 四档权限：读写 / 只读取 / 只写入 / 只查看
- ✨ HTTPS 自动生成 10 年有效期自签名证书
- ✨ 登录用户与来源 IP 访问记录（按 IP + 用户聚合）
- ✨ 外网组网（P2P）监听与连接
- ✨ `/_nas3/status` 状态查询接口
- ✨ 账号管理命令行：`--list-users` / `--add-user` / `--del-user`
- ✨ 全量服务日志

---

## 📄 许可证

MIT License - 详见 [LICENSE](LICENSE) 文件

---

<p align="center">
  用 ❤️ 和 ☕ 构建 | 小思超级多版本NAS 3（第三代NAS）v3.0
</p>
