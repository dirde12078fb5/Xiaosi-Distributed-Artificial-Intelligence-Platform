<a id="top" name="top"></a>

<div align="center">

  <p>
    <a href="#what">简介</a> ·
    <a href="#features">功能</a> ·
    <a href="#architecture">架构</a> ·
    <a href="#quickstart">快速开始</a> ·
    <a href="#layout">目录</a> ·
    <a href="#status">进度</a>
  </p>

  <h1>小思分布式人工智能™ 多功能平台 · Rust 版</h1>

  <p>把硬件检测、性能监控、网络服务、NAS、Agent 与运维工具收进同一个原生窗口。</p>

  <p>
    <img src="https://img.shields.io/badge/Rust-2021-dea584?style=flat&logo=rust&logoColor=white" alt="Rust 2021" />
    <img src="https://img.shields.io/badge/eframe%20%2F%20egui-0.29-8b5cf6?style=flat" alt="eframe / egui 0.29" />
    <img src="https://img.shields.io/badge/平台-Windows%2010%20%2F%2011-0078D6?style=flat&logo=windows&logoColor=white" alt="Windows 10 / 11" />
    <a href="../LICENSE"><img src="https://img.shields.io/badge/License-MIT-3da639?style=flat" alt="MIT License" /></a>
  </p>

</div>

<a id="what" name="what"></a>

## 这是什么

`Rust架构/xiaosi_platform` 是「小思分布式人工智能™ 多功能平台 12 Ultra X3D RTX Spark」的 Rust 重写版。界面用 `eframe` / `egui` 以即时模式绘制，硬件采集、进程枚举、网络服务与文件操作全部由 Rust 原生代码完成，不再依赖 Python 解释器与 pip 依赖包。

程序是一个约 1360 × 868 的桌面窗口：左侧是 19 个功能页的导航，右侧是当前页面，顶部常驻一条实时指标带。所有页面共用同一份每秒采样数据，硬件检测、端口扫描、文件复制、备份打包等耗时操作都在后台线程执行，主窗口保持响应。

Python 版仍在仓库根目录维护，两版共用同一套界面风格与数据口径：CPU、内存、磁盘、网络读数与 Windows 任务管理器同源，GPU 读数直接查询 `nvidia-smi`。Rust 版优先完成「常用且高频」的模块，尚未移植的部分在「关于」页标注为移植中或规划中。

**给谁用。** 希望双击即可运行、不想为工具链装一整套 Python 环境的开发者与运维人员；也适合想阅读一个完整 `egui` 桌面应用实现的人。

<a id="features" name="features"></a>

## 功能

| 页面 | 能做什么 |
| :-- | :-- |
| **硬件检测** | CPU 型号 / 频率 / 每核负载、内存与交换分区、磁盘容量、网卡收发、GPU 利用率 / 显存 / 温度 / 功耗 / 风扇 / 驱动版本与计算进程、开机时长与系统版本。 |
| **核心功能** | GPU 监控卡片，以及 35 个工具入口：外部便携工具（SecureCRT、LM Studio、图吧工具箱、FastCopy、mRemoteNG 等）、官方链接、内置系统清理 / 性能测试 / 计算机检测 / GPU 窗口，和页面跳转。 |
| **Agent 智能体** | 11 个 OpenAI 兼容服务预设（LM Studio、Ollama、OpenAI、DeepSeek、小米 MiMo、Kimi、智谱 GLM、硅基流动、阿里云百炼、自定义），支持平台运维 / 分布式推理 / 网络安全 / 代码审查助手模板、同服务多模型并行对比、流式对话与独立思考区；本地模型扫描 / 导入 / 下载 / 加载，以及局域网 OpenAI 兼容分发代理（客户端密钥、聚合模式、请求计数）。 |
| **超级网络PRO** | 内外网 IP 与公网出口查询；内网、外网两套 HTTP / HTTPS / FTP / P2P 服务的启动、停止与端口配置，运行日志实时滚动。 |
| **性能** | CPU、内存、磁盘、网络四条 30fps 连续波形，外加每核负载条；数据来自每秒一次的采样线程。 |
| **进程** | 每秒刷新的进程快照，按 CPU 占用排序，支持搜索、列表 / 网格切换、从 exe 提取真实图标，可结束进程或进程树。 |
| **服务** | 一次 PowerShell CIM 查询枚举 Windows 服务，搜索、查看启动类型与状态，执行启动 / 停止。 |
| **启动** | 汇总注册表 Run 键（当前用户 / 所有用户 / 32 位）与用户、公共启动文件夹，查看来源与命令行，打开所在位置。 |
| **连接** | 通过 `GetExtendedTcpTable` / `GetExtendedUdpTable` 读取 TCP / UDP（IPv4 + IPv6）连接，关联进程名并按 PID 结束进程。 |
| **历史** | 保留最近 15 分钟、共 900 个采样点，可切换最近 1 / 5 / 15 分钟曲线。 |
| **NAS服务** | HTTP 文件共享、HTTPS（首次启动自动生成 10 年自签名证书）、FTP（被动模式）；四档权限（读写 / 只读 / 只写 / 只查看）、需手动创建账号与实时访问记录。 |
| **远程管理** | 服务器列表持久化，TCP 连通性与延迟检测；基于 SSH 密钥或 `plink` 密码执行命令，一键查看 `uname` / `uptime` / 内存 / 磁盘指标，或打开独立 SSH 终端。 |
| **文件管理** | 本地目录浏览、搜索、新建文件夹，复制 / 剪切 / 粘贴 / 重命名 / 删除 / 用系统程序打开。 |
| **备份还原** | 目录打包为 `目录名_年月日_时分秒.zip` 并输出日志与体积；从 ZIP 还原到指定目录。 |
| **安全中心** | 读取域 / 专用 / 公用三套防火墙配置，枚举本机 TCP 监听端口并标注本程序登记的服务；监听表不可用时回退为常见端口连通性探测。 |
| **开发工具** | 16 个即输即用的小工具：JSON 格式化、Base64、进制转换、文本对比、URL 编解码、哈希、正则、时间戳、UUID、密码生成、颜色、JWT 解析、命名风格、行处理、文本统计、URL 解析。 |
| **组件** | 分组配置托盘 / 浮窗 / 任务栏要显示的读数（CPU、内存、GPU、磁盘、网卡等），以及偏高 / 严重阈值与持续时间。 |
| **设置** | 16 套主题（含节日橙金、二次元星云、跟随系统、纯白与多种深色配色）、中英双语、曲线动画档位、渲染后端（自动 / CUDA / CPU），修改即保存。 |
| **关于** | 版本信息、技术栈、逐模块移植进度与数据采集口径。 |

<a id="architecture" name="architecture"></a>

## 技术架构

| 层级 | 职责 | 组成 |
| :-- | :-- | :-- |
| 界面层 | 窗口、导航、卡片与图表 | `eframe` / `egui` 0.29，自绘控件、波形图、进程图标 |
| 采集层 | 每秒系统快照 | `sysinfo`（CPU / 内存 / 磁盘 / 网络 / 进程）+ `nvidia-smi`（GPU） |
| 后台任务层 | 耗时操作不阻塞界面 | `std::thread` + `mpsc` 通道，`WorkerMsg` 统一回传结果 |
| 服务层 | 内嵌网络服务 | 自研 TCP 服务；`rustls` + `rcgen` 提供 HTTPS；FTP 被动模式 |
| 系统集成层 | 读写 Windows 能力 | Win32 API（进程、连接表、图标）、PowerShell CIM、`tar.exe` |
| 配置层 | 设置与数据持久化 | `serde` + `serde_json`，写入 `%LOCALAPPDATA%\XiaosiPlatform` |

**采样与渲染分离。** 采样线程每秒刷新一次系统数据，通过通道把 `Snapshot` 交给界面；性能页再以 30fps 重绘波形。采集和绘制互不等待，扫描进程或切换页面时读数不会卡住。

**通道驱动的后台任务。** 服务启停、远程命令、备份打包、端口扫描、Agent 对话等操作都在独立线程执行，完成后以 `WorkerMsg` 回到主线程更新状态，界面线程从不直接做阻塞调用。

**渲染后端可选。** `auto` 走 egui 默认的「优先硬件加速」，`cuda` 强制要求 GPU 加速，`cpu` 允许软件回退；启动时通过 `.def` 与 `NvOptimusEnablement` 通知 NVIDIA 驱动优先使用高性能独显。切换后重启生效。

**数据口径与任务管理器一致。** 进程 CPU 占用按逻辑核心数归一化到整机占比；GPU 数据来自 `nvidia-smi --query-gpu`，显存按 MB 换算；所有读数只在本机采集，不上传任何数据。

<a id="quickstart" name="quickstart"></a>

## 快速开始

### 环境要求

- Windows 10 / 11（系统集成部分依赖 Win32 API、PowerShell 与 `tar.exe`）。
- Rust 稳定版工具链；仓库内 [rust-toolchain.toml](xiaosi_platform/rust-toolchain.toml) 已固定为 `stable-x86_64-pc-windows-gnu`。
- NVIDIA 显卡可选：没有 `nvidia-smi` 时 GPU 卡片自动留空，其余功能不受影响。

### 运行

```bash
cd Rust架构/xiaosi_platform
cargo run --release
```

首次构建会编译 `eframe` 与依赖，耗时取决于机器。开发调试可直接 `cargo run`；`Cargo.toml` 已为 dev 构建开启 `opt-level = 1`、依赖 `opt-level = 2`，保证界面与采集线程的帧率。

### 构建

```bash
cargo build --release
```

产物位于 `target/release/xiaosi_platform.exe`，复制即可运行，不需要 Python 环境与额外运行库。

### 测试

```bash
cargo test
```

目前覆盖渲染后端到硬件加速模式的映射等纯逻辑单元；采集、服务与界面部分以手工验证为主。

### 工具链说明

`rust-toolchain.toml` 指向 `stable-x86_64-pc-windows-gnu`，与现有构建产物保持一致。如本机只安装了 MSVC 工具链，可临时覆盖：

```bash
rustup run stable-x86_64-pc-windows-msvc cargo run --release
```

<a id="layout" name="layout"></a>

## 目录结构

```
Rust架构/xiaosi_platform/
├─ Cargo.toml              # 包信息与依赖，dev 构建优化档位
├─ rust-toolchain.toml     # 固定 GNU 稳定版工具链
├─ build.rs                # 导出 NvOptimusEnablement，请求独显
├─ assets/xiao-si.ico      # 窗口图标
└─ src/
   ├─ main.rs              # 入口、窗口与渲染加速选项
   ├─ app.rs               # 应用状态、导航、顶部指标带、消息分发
   ├─ config.rs            # 设置模型与 %LOCALAPPDATA% 持久化
   ├─ theme.rs             # 16 套主题与颜色工具
   ├─ i18n.rs              # 中英双语文案
   ├─ monitor.rs           # sysinfo + nvidia-smi 每秒采样
   ├─ agent.rs             # OpenAI 兼容对话、本地模型、分发代理
   ├─ netpro.rs            # 超级网络 PRO：HTTP / HTTPS / FTP / P2P
   ├─ nas.rs / ftp.rs      # NAS 服务、账号权限、被动模式 FTP
   ├─ remote.rs            # SSH 服务器列表、命令执行与指标
   ├─ security.rs          # 防火墙状态、监听端口与端口探测
   ├─ services.rs          # Windows 服务枚举与启停
   ├─ startup.rs           # 注册表与启动文件夹
   ├─ connections.rs       # TCP / UDP 连接表
   ├─ file_manager.rs      # 目录浏览与文件操作
   ├─ backup.rs            # ZIP 备份与还原
   ├─ devtools.rs          # 16 个文本 / 编码 / 哈希工具
   ├─ components.rs        # 组件读数、阈值与偏好
   ├─ ui/                  # 自绘控件、图表、进程图标
   └─ pages/               # 19 个页面，一页一文件
```

<a id="data" name="data"></a>

## 配置与数据

所有持久化文件都放在 `%LOCALAPPDATA%\XiaosiPlatform`，删除目录即可恢复默认：

| 文件 / 目录 | 内容 |
| :-- | :-- |
| `config.json` | 主题、语言、动画档位、渲染后端、侧栏状态、Agent 连接信息、历史区间、组件偏好等，修改后自动保存 |
| `network_pro.json` | 超级网络 PRO 的地址与端口配置 |
| `nas_accounts.json` | NAS 账号与四档权限 |
| `remote_servers.json` | 远程服务器列表（地址、端口、用户名；密码以明文保存，请自行评估风险） |
| `Agent/models/` | 本地模型的默认存放目录 |

<a id="status" name="status"></a>

## 移植进度

| 状态 | 模块 |
| :-- | :-- |
| 已完成 | 界面骨架与主题系统、实时指标带、硬件检测、性能曲线、进程列表、核心功能 35 个入口、Agent 企业角色模板 / 多模型并行对比 / 本地模型、超级网络 PRO 四类服务、服务管理、启动项、连接管理、历史曲线、NAS 服务、远程管理、文件管理、备份还原、安全中心、开发工具、设置持久化与中英双语、渲染后端切换 |
| 进行中 | 组件页与 Windows 托盘 / 桌面浮窗 / 任务栏读数的实际挂载、Agent 多模态图片消息 |
| 规划中 | 安装包与命令行入口 |

移植遵循「界面 1:1、数据口径 1:1」的原则：页面布局、配色与交互向 Python 原版对齐，未完成的能力会在界面上显式标注，不静默降级。

## 安全与边界

- NAS 不再创建默认账号。首次使用请先在「账号管理」中添加账号；账号为空时 HTTP 与 FTP 会拒绝所有登录。升级时检测到旧版内置的 `admin / admin` 账号会自动移除。HTTPS 使用本机生成的自签名证书，浏览器会提示不受信任，属预期行为。
- 超级网络 PRO 与 NAS 会把文件服务暴露到所绑定的网卡，请只在可信网络中启用，并确认防火墙规则。
- 远程管理的密码保存在本机 JSON 中，且密码认证依赖 `plink.exe`；更安全的做法是配置 SSH 密钥。
- 安全中心与端口探测只针对本机与手工填写的目标，不主动扫描外部网段；程序不收集、不上传任何遥测数据。

<a id="contact" name="contact"></a>

## 相关链接

- 项目主页与发行版：<https://gitcode.com/dirde12078fb5/Xiaosi-Distributed-Artificial-Intelligence-Platform>
- Python 版说明：[仓库根目录 README](../README.md)
- 许可证：[MIT](../LICENSE)
