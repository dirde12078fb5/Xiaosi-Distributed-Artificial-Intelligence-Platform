# 小思 NAS 第三代 · Python 实现

本目录提供第三代 NAS 的 Python 独立实现。下文介绍文件结构、运行方式与配置。

## 文件结构

```
小思超级多版本NAS 3/
├── config.json            # 配置文件
├── start.bat / start.sh   # 根启动脚本
└── python/
    ├── nas_server.py      # 主程序文件
    ├── requirements.txt   # 可选依赖说明
    ├── start.bat          # Windows 启动脚本
    ├── start.sh           # Unix 启动脚本
    └── README.md          # 本说明文件
```

## 快速启动

### Windows 系统

1. 双击运行 `start.bat`
2. 或在命令行中执行：

```
cd python
python nas_server.py
```

### Linux / macOS 系统

1. 执行启动脚本：

```bash
cd python
chmod +x start.sh
./start.sh
```

2. 或直接运行：

```bash
python3 nas_server.py
```

### 常用参数

```bash
# 指定配置文件
python nas_server.py --config ../config.json

# 只启动 HTTP，换端口与共享目录
python nas_server.py --no-https --no-ftp --http-port 9000 --dir D:\Share

# 账号管理
python nas_server.py --list-users
python nas_server.py --add-user reader 123456 ro
python nas_server.py --del-user reader

# 连接对端组网
python nas_server.py --p2p-connect 192.168.1.10:20250
```

## 可选依赖

```bash
pip install cryptography   # HTTPS 自签名证书（未安装时回退系统 openssl）
pip install pyftpdlib      # FTP 文件服务（未安装时跳过 FTP）
```

## 权限说明

| 权限 | 浏览目录 | 下载 | 上传 / 新建目录 | 删除 |
|------|----------|------|-----------------|------|
| rw 读写 | ✅ | ✅ | ✅ | ✅ |
| ro 只读取 | ✅ | ✅ | ❌ | ❌ |
| wo 只写入 | 仅上传页 | ❌ | ✅ | ❌ |
| vo 只查看 | ✅（无下载链接） | ❌ | ❌ | ❌ |

## HTTP 接口

| 方法 | 路径 | 说明 |
|------|------|------|
| GET / HEAD | `/`、`/目录/` | 目录浏览 |
| GET / HEAD | `/文件` | 文件下载 |
| PUT | `/文件` | 上传或覆盖文件 |
| DELETE | `/文件`、`/空目录` | 删除文件或空目录 |
| MKCOL | `/目录` | 新建目录 |
| GET | `/_nas3/status` | 服务状态 JSON（需 rw 权限） |

## 配置

默认读取上级目录的 `config.json`，也可用 `--config` 指定。相对路径以配置文件所在目录为基准，字段说明见项目根目录的 `README.md`。

## 注意事项

- 默认账号密码为 `admin / admin`，对外提供服务前请修改 `config.json` 中的 `accounts`
- 首次访问 HTTPS 会提示自签名证书不受信任，选择「继续访问」即可
- 服务日志同时输出到终端与 `/_nas3/status` 接口（保留最近 500 条）
- 按 `Ctrl+C` 会依次停止 HTTP / HTTPS / FTP / P2P 服务并退出
