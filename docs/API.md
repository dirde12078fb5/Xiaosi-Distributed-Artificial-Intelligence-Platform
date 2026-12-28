# API 与接口文档

本文档介绍小思分布式人工智能平台对外提供的入口、Python 模块接口、小思超级多版本 NAS 的 REST API、小思超级 PXE 命令行接口以及调用示例。

## 1. 入口概览

| 入口 | 类型 | 启动方式 | 说明 |
| --- | --- | --- | --- |
| 主桌面平台 | 发行版 exe | 双击 `小思分布式人工智能™ 多功能平台` | 工具箱、下载器、硬件检测、系统监控 |
| 网络管理 (WLAN) | Python GUI | `python 小思分布式人工智能网络模块.py` | WiFi 扫描与网络工具 |
| 视觉管理 | Python GUI | `python 小思分布式视觉管理模块.py` | 摄像头采集与图像处理 |
| 服务管理 | Python GUI | `python 内网通服.py` / `python 外网通服.py` | P2P / HTTP / HTTPS / FTP 服务 |
| 小思超级 PXE | Python CLI / GUI | `python cli.py server` / `python gui.py` | DHCP / TFTP / HTTP 网络安装 |
| 小思超级多版本 NAS | HTTP REST 服务 | 见各语言 `start.*` 脚本 | 默认端口 8080～8099 |
| Rust 架构版 | 原生桌面程序 | `cargo run` 或 `target/release/xiaosi_platform` | eframe / egui 原生窗口 |

## 2. Python 模块接口

### 2.1 服务管理模块（内网通服.py / 外网通服.py）

```python
from 内网通服 import NetworkLayer, VPNEngine

# 获取本机局域网 IP 列表（排除 127.* 回环地址）
ips = NetworkLayer.get_local_ips()      # -> list[str]

# 引擎层：管理服务状态与日志
engine = VPNEngine()
engine.web_dir = "D:/www"                # HTTP / HTTPS 静态目录
engine.web_port = 8080                   # HTTP 端口
engine.ftp_dir = "D:/ftp"                # FTP 目录
engine.ftp_port = 2121                   # FTP 端口
engine.ftp_user = "user"                 # FTP 用户名
engine.ftp_pwd = "123456"                # FTP 密码

engine.refresh_ips()                     # 重新获取本机 IP
engine.log("服务启动")                    # 写入带时间戳的日志（最多保留 200 条）
```

| 类 / 方法 | 说明 |
| --- | --- |
| `NetworkLayer.get_local_ips()` | 返回去重后的非回环本机 IP 列表，优先包含默认路由出口 IP |
| `VPNEngine.refresh_ips()` | 刷新 `local_ips` |
| `VPNEngine.log(msg)` | 追加 `[HH:MM:SS] msg` 日志，超过 200 条自动淘汰最早记录 |
| `VPNGui(engine)` | tkinter 图形界面，提供 HTTP / HTTPS / FTP 启停与日志查看 |

### 2.2 网络管理模块（小思分布式人工智能网络模块.py）

```python
import tkinter as tk
from 小思分布式人工智能网络模块 import WiFiScannerPro

root = tk.Tk()
app = WiFiScannerPro(root)      # 构建 WiFi 扫描界面（扫描在后台线程执行）
root.mainloop()
```

### 2.3 视觉管理模块（小思分布式视觉管理模块.py）

```python
import tkinter as tk
from 小思分布式视觉管理模块 import MotionCaptureGUI

root = tk.Tk()
app = MotionCaptureGUI(root)    # 摄像头采集与运动捕捉界面
root.mainloop()
```

### 2.4 GEN 架构底座（GEN架构/gen_base）

| 模块 | 职责 |
| --- | --- |
| `contracts.py` | 模块契约、快照数据结构定义 |
| `bus.py` | 消息总线：发布 / 订阅不可变快照 |
| `runtime.py` | 运行时：模块注册、线程池、异常守护 |
| `storage.py` | 配置与缓存存储 |
| `adapters.py` | 演示适配器 |
| `ui_shell.py` | 最小界面外壳 |
| `demo.py` | 可运行演示入口：`python gen_base/demo.py` |

## 3. 小思超级多版本 NAS REST API

第二代 NAS 的 20 种语言实现提供完全一致的 REST API，默认监听 `0.0.0.0`，各语言默认端口：

| 语言 | 端口 | 语言 | 端口 | 语言 | 端口 | 语言 | 端口 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Python | 8080 | Node.js | 8081 | Go | 8082 | Java | 8083 |
| Rust | 8084 | C# | 8085 | C++ | 8086 | Ruby | 8087 |
| PHP | 8088 | Swift | 8089 | Kotlin | 8090 | TypeScript | 8091 |
| Dart | 8092 | Scala | 8093 | Lua | 8094 | Perl | 8095 |
| Crystal | 8096 | Nim | 8097 | Elixir | 8098 | F# | 8099 |

### 3.1 接口列表

| 方法 | 路径 | 说明 |
| --- | --- | --- |
| GET | `/api/storage/volumes` | 获取存储卷列表 |
| POST | `/api/storage/volumes` | 创建存储卷（`name`、`path`、`quota_gb`） |
| POST | `/api/storage/volumes/delete` | 删除存储卷（`name`） |
| GET | `/api/users` | 获取用户列表 |
| POST | `/api/users` | 创建用户（`username`、`password`、`role`） |
| POST | `/api/users/delete` | 删除用户（`username`） |
| GET | `/api/smb/shares` | 获取 SMB 共享列表 |
| POST | `/api/smb/shares` | 创建共享（`name`、`path`、`readonly`） |
| POST | `/api/smb/shares/delete` | 删除共享（`name`） |
| GET | `/api/ip/local` | 获取本机 IP 列表 |
| GET | `/api/ip/scan?port=8080` | 扫描局域网设备（可选端口参数） |
| GET | `/api/push/targets` | 获取推送目标列表 |
| POST | `/api/push/targets` | 添加推送目标（`name`、`host`、`port`） |
| POST | `/api/push/folder` | 推送文件夹到目标（`target`、`folder`） |
| GET | `/api/push/status` | 获取推送状态与历史 |
| POST | `/api/push/receive` | 接收推送文件（multipart/form-data） |
| GET | `/api/i18n/?lang=zh_CN` | 获取指定语言翻译文案 |

### 3.1.1 共同接口契约检查

CI 会启动第二代 NAS 的 Python 与 Go 实现，并对双方共同提供的三个只读列表接口检查 HTTP 状态、JSON 响应及列表字段：存储卷、用户和 SMB 共享。运行入口为 `python tools/run_nas_contract_ci.py`，需要 Python 3.14 和 Go 1.24。

这组检查覆盖共同接口的可用性与基本响应形状，不代表 20 种实现的全部接口已经逐项对齐；其他实现和写操作仍需逐步纳入契约测试。

### 3.2 请求与响应示例

```bash
# 获取存储卷列表
curl http://127.0.0.1:8080/api/storage/volumes

# 创建存储卷
curl -X POST http://127.0.0.1:8080/api/storage/volumes \
  -H "Content-Type: application/json" \
  -d '{"name":"data","path":"/mnt/data","quota_gb":1000}'

# 扫描局域网设备
curl "http://127.0.0.1:8080/api/ip/scan?port=8080"

# 获取中文翻译
curl "http://127.0.0.1:8080/api/i18n/?lang=zh_CN"
```

成功响应示例：

```json
{
  "code": 0,
  "message": "success",
  "data": [
    { "name": "data", "path": "/mnt/data", "quota_gb": 1000 }
  ]
}
```

文件推送使用 HTTP `multipart/form-data` 协议：

```bash
curl -X POST http://127.0.0.1:8080/api/push/receive \
  -F "folder=共享目录" \
  -F "filepath=子目录/example.txt" \
  -F "file=@example.txt"
```

### 3.3 配置文件

所有语言版本共享同一份 `config.json`：

```json
{
  "server": { "host": "0.0.0.0", "port": 8080, "language": "zh_CN" },
  "storage": { "volumes": [{ "name": "data", "path": "/mnt/data", "quota_gb": 1000 }] },
  "smb": { "enabled": true, "port": 445, "workgroup": "WORKGROUP" },
  "push": { "targets": [] },
  "data_dir": "nas_data",
  "receive_dir": "nas_data/received"
}
```

## 4. 小思超级 PXE 接口

| 命令 | 说明 |
| --- | --- |
| `python cli.py server` | 启动 DHCP / TFTP / HTTP 服务（需管理员 / root 权限） |
| `python gui.py` | 启动图形界面配置与监控 |
| `python cli.py --help` | 查看全部命令行参数 |

## 5. 调用注意事项

- 所有 GUI 模块需在图形环境中运行；耗时任务（硬件检测、下载、扫描）在后台线程执行，不阻塞主窗口。
- NAS 接口默认无鉴权，请仅在可信局域网使用，并通过防火墙限制访问来源。
- HTTP / HTTPS / FTP 服务需保证端口未被占用，并在防火墙放行对应端口。
- 详细模块说明见 [README](../README.md)、[小思超级多版本 NAS 文档](../小思超级服务/小思超级多版本NAS%202/README.md) 与 [GEN 架构说明](../GEN架构/README.md)。
