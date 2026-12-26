<a id="top" name="top"></a>

<p align="right">
  <b>简体中文</b> | <a href="README.en.md">English</a>
</p>

<h1 align="center">
  <video autoplay loop muted playsinline preload="metadata" poster="assets/xs-brand-cover.png" width="100%" aria-label="小思分布式人工智能平台品牌封面：XS 标志、一站式桌面 AI 工具箱与本地服务集合">
    <source src="assets/xs-boot-banner.mp4" type="video/mp4" />
    <a href="assets/xs-boot-banner.gif"><img src="assets/xs-boot-banner.gif" width="100%" alt="小思分布式人工智能平台品牌封面：XS 标志、一站式桌面 AI 工具箱与本地服务集合" /></a>
  </video>
</h1>

<p align="center">
  <a href="https://gitcode.com/dirde12078fb5/Xiaosi-Distributed-Artificial-Intelligence-Platform/releases"><strong>🚀 下载发行版</strong></a> ·
  <a href="#quick-start">快速开始</a> ·
  <a href="https://www.bilibili.com/video/BV1zV27B8EMH">观看演示</a>
</p>

<p align="center">
  <a href="#features">核心能力</a> ·
  <a href="#modules">模块</a> ·
  <a href="#architecture">架构</a> ·
  <a href="#languages">语言</a> ·
  <a href="#contact">社区</a>
</p>

<a id="platform-badges" name="platform-badges"></a>

<p align="center">
  <a href="https://www.python.org/"><img src="https://img.shields.io/badge/Python-3.14-306998?style=flat&amp;labelColor=555B67&amp;logo=python&amp;logoColor=FFD43B" alt="Python 3.14" /></a>&thinsp;
  <a href="https://www.microsoft.com/windows"><img src="https://img.shields.io/badge/Windows-0078D4?style=flat&amp;logo=windows&amp;logoColor=white" alt="Windows" /></a>&thinsp;
  <a href="https://www.apple.com/macos/"><img src="https://img.shields.io/badge/macOS-111111?style=flat&amp;logo=apple&amp;logoColor=white" alt="macOS" /></a>&thinsp;
  <a href="./LICENSE"><img src="https://img.shields.io/badge/License-MIT-2E7D32?style=flat&amp;labelColor=555B67" alt="MIT License" /></a>&thinsp;
  <a href="#languages"><img src="https://img.shields.io/badge/%E8%AF%AD%E8%A8%80-22-6F42C1?style=flat&amp;labelColor=555B67" alt="22 种语言" /></a>&thinsp;
  <a href="https://gitcode.com/dirde12078fb5/Xiaosi-Distributed-Artificial-Intelligence-Platform/releases"><img src="https://img.shields.io/badge/发行版-%E4%B8%8B%E8%BD%BD-0F766E?style=flat&amp;labelColor=555B67" alt="发行版" /></a><br />
  <a href="#linux-rpm"><img src="https://img.shields.io/badge/Linux-RPM-222222?style=flat&amp;labelColor=555B67&amp;logo=linux&amp;logoColor=FCC624" alt="Linux RPM" /></a>&thinsp;
  <a href="https://fedoraproject.org/"><img src="https://img.shields.io/badge/Fedora-294172?style=flat&amp;logo=fedora&amp;logoColor=51A2DA" alt="Fedora" /></a>&thinsp;
  <a href="https://www.redhat.com/en/technologies/linux-platforms/enterprise-linux"><img src="https://img.shields.io/badge/RHEL-CC0000?style=flat&amp;logo=redhat&amp;logoColor=white" alt="RHEL" /></a>&thinsp;
  <a href="https://rockylinux.org/"><img src="https://img.shields.io/badge/Rocky%20Linux-2F6F59?style=flat&amp;logo=rockylinux&amp;logoColor=10B981" alt="Rocky Linux" /></a>&thinsp;
  <a href="https://almalinux.org/"><img src="https://img.shields.io/badge/AlmaLinux-0F4266?style=flat&amp;logo=almalinux&amp;logoColor=FC7D37" alt="AlmaLinux" /></a>&thinsp;
  <a href="https://www.opensuse.org/"><img src="https://img.shields.io/badge/openSUSE-2D6A32?style=flat&amp;logo=opensuse&amp;logoColor=73BA25" alt="openSUSE" /></a><br />
  <a href="#setup"><img src="https://img.shields.io/badge/Linux-%E6%BA%90%E7%A0%81-222222?style=flat&amp;labelColor=555B67&amp;logo=linux&amp;logoColor=FCC624" alt="Linux 源码" /></a>&thinsp;
  <a href="https://ubuntu.com/"><img src="https://img.shields.io/badge/Ubuntu-C34116?style=flat&amp;logo=ubuntu&amp;logoColor=white" alt="Ubuntu" /></a>&thinsp;
  <a href="https://www.debian.org/"><img src="https://img.shields.io/badge/Debian-A80030?style=flat&amp;logo=debian&amp;logoColor=white" alt="Debian" /></a>&thinsp;
  <a href="https://www.centos.org/"><img src="https://img.shields.io/badge/CentOS-262577?style=flat&amp;logo=centos&amp;logoColor=white" alt="CentOS" /></a><br />
  <a href="https://www.rust-lang.org/"><img src="https://img.shields.io/badge/Rust-29.09%25-8C4B2C?style=flat&amp;labelColor=555B67&amp;logo=rust&amp;logoColor=DEA584" alt="Rust 29.09%" /></a>&thinsp;
  <a href="https://www.python.org/"><img src="https://img.shields.io/badge/Python-21.93%25-306998?style=flat&amp;labelColor=555B67&amp;logo=python&amp;logoColor=FFD43B" alt="Python 21.93%" /></a>&thinsp;
  <a href="https://go.dev/"><img src="https://img.shields.io/badge/Go-6.07%25-007D9C?style=flat&amp;labelColor=555B67&amp;logo=go&amp;logoColor=00ADD8" alt="Go 6.07%" /></a>&thinsp;
  <a href="https://developer.mozilla.org/en-US/docs/Web/JavaScript"><img src="https://img.shields.io/badge/JavaScript-4.24%25-323330?style=flat&amp;labelColor=555B67&amp;logo=javascript&amp;logoColor=F7DF1E" alt="JavaScript 4.24%" /></a>&thinsp;
  <a href="https://www.perl.org/"><img src="https://img.shields.io/badge/Perl-3.84%25-39457E?style=flat&amp;labelColor=555B67&amp;logo=perl&amp;logoColor=white" alt="Perl 3.84%" /></a>
</p>

<p align="center">把开发、运维与 AI 工具收进一个不卡顿的桌面平台。</p>

小思分布式人工智能平台是一个用 Python `tkinter` 构建的桌面平台。桌面工具箱、多线程下载器、硬件检测、系统监控，以及网络、视觉、服务与大模型管理，共用同一个窗口；检测与下载在后台线程执行，界面不会因为扫描硬件而卡住。

仓库还包含小思超级 PXE、小思超级多版本 NAS 与人工智能应用及漏洞管理。除主平台外，每个模块都有独立入口，可以单独运行，也可以组合使用。

<a id="features" name="features"></a>

## 核心能力

- **桌面工具箱** — 工具按分类收纳成网格，点开即用，不必在桌面十几个图标之间来回切换。

- **多线程下载** — 分块下载与断点续传，大文件断了可以接着下。

- **硬件检测** — 通过 NVML / PyCUDA 直读 GPU 架构、显存与温度，CPU / GPU 扫描在后台线程执行。

- **实时监控** — 与 Windows 任务管理器同源采集，仪表盘每秒刷新。

- **Agent 智能体** — 本地大模型工作台，支持 LM Studio / Ollama 与 OpenAI 兼容 API。

- **网络、视觉与服务管理** — WLAN、摄像头与服务管理各有独立入口，可单跑也可合用。

- **PXE 与 NAS** — 纯 Python 跨平台 PXE 装机；Go 与 20 种语言的同构 NAS 服务。

- **22 种编程语言** — 从 Python / Go 到 Rust / Elixir，仓库内都有可运行的实现。

- **中英文界面** — Rust 平台、NAS 服务、PXE 界面与根目录 Python 桌面工具均支持中文 / English 切换。

→ [查看更多功能与模块](#modules)

📌 界面实录：[哔哩哔哩演示](https://www.bilibili.com/video/BV1zV27B8EMH)，发行包见 [Releases](https://gitcode.com/dirde12078fb5/Xiaosi-Distributed-Artificial-Intelligence-Platform/releases)。

## 界面一览

<p align="right"><a href="assets/xs-boot-banner.gif">查看动态启动动画（GIF）</a></p>

<p align="center">小思分布式人工智能多功能平台 12 Ultra X3D RTX Spark（第十二代），首发搭载使用 Rust 与 Python 最新一代技术打造的 Generation 5 架构（第五代GEN架构）。</p>

<p align="center"><a href="assets/screenshots/core.gif"><img src="assets/screenshots/core.gif" width="100%" alt="小思分布式人工智能平台核心功能界面动图" /></a></p>

<table>
  <tr>
    <td width="50%" valign="top">
      <p align="center"><a href="assets/screenshots/hardware.gif"><img src="assets/screenshots/hardware.gif" width="100%" alt="硬件检测界面" /></a></p>
      <p align="center">硬件检测：内存、GPU 与 CPU 实时仪表盘</p>
    </td>
    <td width="50%" valign="top">
      <p align="center"><a href="assets/screenshots/monitor.gif"><img src="assets/screenshots/monitor.gif" width="100%" alt="实时监控界面" /></a></p>
      <p align="center">实时监控：与任务管理器同源采集，每秒刷新</p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <p align="center"><a href="assets/screenshots/agent.gif"><img src="assets/screenshots/agent.gif" width="100%" alt="Agent 智能体界面" /></a></p>
      <p align="center">Agent 智能体：本地大模型工作台</p>
    </td>
    <td width="50%" valign="top">
      <p align="center"><a href="assets/screenshots/network-pro.gif"><img src="assets/screenshots/network-pro.gif" width="100%" alt="超级网络 PRO 界面" /></a></p>
      <p align="center">超级网络 PRO：网络信息与 P2P / HTTP / HTTPS 服务</p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <p align="center"><a href="assets/screenshots/nas.gif"><img src="assets/screenshots/nas.gif" width="100%" alt="NAS 服务界面" /></a></p>
      <p align="center">NAS 服务：外网接口、HTTP / HTTPS / FTP 与组网</p>
    </td>
    <td width="50%" valign="top">
      <p align="center"><a href="assets/screenshots/files.gif"><img src="assets/screenshots/files.gif" width="100%" alt="文件管理界面" /></a></p>
      <p align="center">文件管理：本地目录浏览、复制、剪切与重命名</p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <p align="center"><a href="assets/screenshots/security.gif"><img src="assets/screenshots/security.gif" width="100%" alt="安全中心界面" /></a></p>
      <p align="center">安全中心：系统安全信息与 TCP 监听端口扫描</p>
    </td>
    <td width="50%" valign="top">
      <p align="center"><a href="assets/screenshots/dev-tools.gif"><img src="assets/screenshots/dev-tools.gif" width="100%" alt="开发工具界面" /></a></p>
      <p align="center">开发工具：JSON 格式化、Base64、Hash、正则</p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <p align="center"><a href="assets/screenshots/backup.gif"><img src="assets/screenshots/backup.gif" width="100%" alt="备份与还原界面" /></a></p>
      <p align="center">备份与还原：目录备份、还原与操作日志</p>
    </td>
    <td width="50%" valign="top">
      <p align="center"><a href="assets/screenshots/settings.gif"><img src="assets/screenshots/settings.gif" width="100%" alt="系统设置界面" /></a></p>
      <p align="center">系统设置：主题配色、CUDA 渲染加速与语言</p>
    </td>
  </tr>
</table>

<p align="center">点击任意动图可查看原始尺寸。</p>

## 😎 保持更新

点击[仓库首页](https://gitcode.com/dirde12078fb5/Xiaosi-Distributed-Artificial-Intelligence-Platform)右上角的 Star 与 Watch，获取版本更新与功能动态。

<p align="center">
  <a href="https://gitcode.com/dirde12078fb5/Xiaosi-Distributed-Artificial-Intelligence-Platform"><img src="https://gitcode.com/dirde12078fb5/Xiaosi-Distributed-Artificial-Intelligence-Platform/star/badge.svg" alt="Stars" /></a>
  <a href="https://gitcode.com/dirde12078fb5/Xiaosi-Distributed-Artificial-Intelligence-Platform"><img src="https://gitcode.com/dirde12078fb5/Xiaosi-Distributed-Artificial-Intelligence-Platform/star/new_badge.svg" alt="AtomGit G-Star" /></a>
  <a href="https://gitcode.com/dirde12078fb5/Xiaosi-Distributed-Artificial-Intelligence-Platform/releases"><img src="https://gitcode.com/dirde12078fb5/Xiaosi-Distributed-Artificial-Intelligence-Platform/download/badge.svg" alt="AtomGit Download" /></a>
</p>

<a id="quick-start" name="quick-start"></a>

## 快速开始

<a id="download" name="download"></a>

### 🚀 发行版（推荐）

发行版是打包好的可执行文件，双击运行，不需要配置 Python 环境。

| 平台 | 安装包 |
| :-- | :-- |
| Windows 10/11 (x86/x64)、Windows Server 2019/2022 | 发行版 `.exe`，即下即用 |
| Linux (Fedora / RHEL / Rocky / Alma / openSUSE) | 仓库内 RPM（`noarch`），见 [Linux RPM 安装](#linux-rpm) |
| Linux (Ubuntu / Debian)、macOS | 源码运行，见[从源码构建](#setup) |

<p align="center">
  <a href="https://gitcode.com/dirde12078fb5/Xiaosi-Distributed-Artificial-Intelligence-Platform/releases"><img src="https://raw.gitcode.com/user-images/assets/9293520/720ebf73-27c5-4720-93d8-a67094fdc239/docs_content_public_assets_download-buttons_download-buttons.windows.dark.zh-Hans.png" width="220" alt="Windows 下载" /></a>
  <a href="https://gitcode.com/dirde12078fb5/Xiaosi-Distributed-Artificial-Intelligence-Platform/releases"><img src="https://raw.gitcode.com/user-images/assets/9293520/9eba84b9-e9fe-487a-93ca-54a5f0e76064/docs_content_public_assets_download-buttons_download-buttons.linux.dark.zh-Hans.png" width="220" alt="Linux 下载" /></a>
</p>

<p align="center">
  <img src="def.png" width="760" alt="发行版可执行文件" />
</p>
<p align="center">发行版可执行文件。项目文件较大且会持续增大，建议用 7-Zip 解压：<a href="https://7-zip.org/download.html">英文站</a> / <a href="https://sparanoid.com/lab/7z/">中文站</a>。</p>

下载后：

1. 使用 7-Zip 解压。
2. 双击可执行文件启动，无需安装 Python。
3. 在工具箱的分类网格中选择要用的模块。

发行版与历史版本见 [GitCode Releases](https://gitcode.com/dirde12078fb5/Xiaosi-Distributed-Artificial-Intelligence-Platform/releases)，也提供[夸克网盘群](https://pan.quark.cn/g/8968af6533)与[哔哩哔哩演示](https://www.bilibili.com/video/BV1zV27B8EMH)。

<a id="linux-rpm" name="linux-rpm"></a>

### 🐧 Linux RPM（5.26.11.29-3）

仓库内附 Linux 版 RPM，纯 Python 源码、`noarch` 通用架构，安装后自带 `xiaosi` 启动器、桌面项与 CLI 子命令。

```bash
# Fedora / RHEL / Rocky / Alma / openSUSE（先装依赖，详见手册）
sudo dnf install -y ./软件本体/Linux/xiaosi-ai-platform-5.26.11.29-3.noarch.rpm

xiaosi            # 图形界面
xiaosi tui        # 无图形环境 / 纯 SSH 下的 ASCII 界面
xiaosi gpu-ls     # 命令行子命令：cpu-ls / mem-ls / disk-ls / net-ls / info ...
```

Ubuntu / Debian 可用 `alien -d` 转成 deb，或直接用源码运行。依赖清单、中文字体、NVIDIA 驱动与故障排除见 [Linux 安装与使用手册](软件本体/Linux/安装与使用手册.md)，重新打包见 [RPM 构建说明](软件本体/Linux/RPM构建说明.md)。

### ⚡ 一键脚本

需要 Python 3.14 与 pip。`快速搭建/` 里的脚本会把三份 requirements 一起装好。

| 平台 | 操作 |
| :-- | :-- |
| Windows | 双击 `快速搭建\一键安装.bat` 安装依赖；再双击 `快速搭建\一键启动.bat`，按编号选择模块。 |
| Linux / macOS | `bash 快速搭建/install.sh` 安装依赖；`bash 快速搭建/start.sh` 启动选单。 |

### 🐍 从源码运行

```bash
git clone https://gitcode.com/dirde12078fb5/Xiaosi-Distributed-Artificial-Intelligence-Platform.git
# 或 GitLab 镜像
git clone https://gitlab.com/xiaosi_distributed_artificial_intelligence_platform/xiaosi-distributed-artificial-intelligence-platform.git
cd Xiaosi-Distributed-Artificial-Intelligence-Platform
```

<a id="setup" name="setup"></a>

手动安装依赖：

```bash
pip install -r "requirements.txt"             # 基础 + 网络模块
pip install -r "requirements 视觉模块.txt"     # 视觉模块
pip install -r "requirements 服务管理.txt"     # 服务管理

python 小思分布式人工智能网络模块.py          # 网络模块
python 小思分布式视觉管理模块.py              # 视觉模块
python 内网通服.py && python 外网通服.py       # 服务管理
```

桌面工具支持 `--lang zh|en` 参数，也可点击界面右上角的语言按钮实时切换；语言偏好保存在 `语言配置.json`，亦可设置环境变量 `XIAOSI_LANG=zh|en` 临时覆盖。

**更多方式：** [模块单独运行](#modules) · [Linux RPM](#linux-rpm) · [Rust 架构版](#rust) · [GEN 架构说明](GEN架构/README.md)

<a id="modules" name="modules"></a>

## 模块

主桌面平台与各子模块都在同一个仓库里。除主平台外，每个模块都有独立入口，可以单独运行。

| 模块 | 能力 | 入口 | 依赖 |
| :-- | :-- | :-- | :-- |
| **主桌面平台（旗舰）** | 工具箱 + 多线程下载 + 硬件检测 + 系统监控 | 发行版 exe | 即下即用 |
| **网络管理 (WLAN)** | WiFi 扫描、网络工具 GUI | `小思分布式人工智能网络模块.py` | `requirements.txt` |
| **视觉管理** | 摄像头 / 图像处理 GUI | `小思分布式视觉管理模块.py` | `requirements 视觉模块.txt` |
| **服务管理** | 内网 / 外网通信服务 | `内网通服.py` / `外网通服.py` | `requirements 服务管理.txt` |
| **大模型管理** | OpenClaw + LM Studio 本地大模型 | [见下文](#llm) | Node.js / LM Studio |
| **小思超级 PXE** | 跨平台网络安装系统（DHCP / TFTP / HTTP） | `小思超级服务/小思超级PXE/gui.py` | Python 标准库，无额外依赖 |
| **小思超级多版本 NAS** | 多版本 NAS 服务（Go / 20 种语言） | `小思超级服务/小思超级多版本NAS 1/`、`小思超级服务/小思超级多版本NAS 2/` | Go 1.24+ / 各自语言工具链 |
| **人工智能应用及漏洞管理** | AI 应用与漏洞管理 | `小思人工智能应用及漏洞管理/` | 见子目录 README |

### 桌面工具箱与下载器

主桌面平台把工具箱、多线程下载、硬件检测与系统监控收进一个窗口。工具箱以分类网格呈现，点开即用；下载器支持多线程分块与断点续传。侧栏还集成 Agent 智能体、超级网络 PRO、NAS 服务、远程管理、文件管理、备份还原、安全中心、开发工具与系统设置。

### 硬件检测与系统监控

通过 NVML / PyCUDA 读取 GPU 架构、显存与温度；CPU / GPU 检测与系统监控在后台线程运行，检测过程不阻塞界面。

### 网络管理 (WLAN)

WiFi 扫描与网络工具图形界面，依赖 `requirements.txt`。

```bash
python 小思分布式人工智能网络模块.py
```

### 视觉管理

摄像头采集与图像处理图形界面，依赖 `requirements 视觉模块.txt`。

```bash
python 小思分布式视觉管理模块.py
```

### 服务管理

内网 / 外网通信服务，依赖 `requirements 服务管理.txt`。

```bash
python 内网通服.py && python 外网通服.py
```

### 小思超级 PXE

纯 Python 跨平台 PXE 网络安装系统（DHCP / TFTP / HTTP），自带 GUI，仅使用标准库，无额外依赖。

```bash
cd 小思超级服务/小思超级PXE
python gui.py          # 图形界面（推荐）
# 或
python cli.py server   # 命令行（需管理员 / root）
```

详见 [小思超级 PXE 文档](./小思超级服务/小思超级PXE/README.md)。

### 小思超级多版本 NAS

第一代以 Go 实现；第二代提供 20 种语言的同构实现，统一 API、配置互通，每个版本都可独立运行。

```bash
cd "小思超级服务/小思超级多版本NAS 1"
go run cmd/server/main.go
```

详见 [第一代 NAS 文档](./小思超级服务/小思超级多版本NAS%201/README.md) 与 [第二代 NAS 文档](./小思超级服务/小思超级多版本NAS%202/README.md)。

## 支持的平台

| 平台 | 状态 | 备注 |
| :-- | :--: | :-- |
| Windows 10 / 11 (x86/x64) | ✅ | 基础版、Pro Max X3D、Ultra X3D、NEXT |
| Windows Server 2019 / 2022 | ✅ | 基础版及以上 |
| Linux (Ubuntu / CentOS) | ✅ | Pro Max X3D、Ultra X3D；RPM 包 + 源码运行 |
| macOS | ✅ | Pro Max X3D、Ultra X3D（源码运行） |
| iOS | ✅ | Ultra X3D 远程访问 |

## 支持的大模型与集成

| 集成 | 类型 | 状态 / 说明 |
| :-- | :-- | :-- |
| [LM Studio](https://lmstudio.ai/) | 本地 LLM | ✅ OpenAI 兼容接口 |
| [Ollama](https://ollama.com/) | 本地 LLM | ✅ OpenAI 兼容接口 |
| OpenAI 兼容 API | 云端 / 本地 LLM | ✅ Agent 智能体接入 |
| OpenClaw | Agent 网关 | ✅ `ws://127.0.0.1:18789` |
| gpt-oss / Qwen3 / Gemma3 / DeepSeek | 模型 | ✅ 通过 LM Studio 本地私密运行 |
| NVML / PyCUDA | GPU | ✅ 硬件检测与 CUDA 渲染加速 |
| DHCP / TFTP / HTTP | 装机协议 | ✅ 小思超级 PXE |
| HTTP / HTTPS / FTP / P2P | 网络服务 | ✅ 超级网络 PRO 与 NAS |

## 为什么选择小思分布式人工智能平台？

| 使用场景 | 平台如何帮助 |
| :-- | :-- |
| **日常开发** | 工具箱收纳 JSON 格式化、Base64、Hash、正则等快捷工具，打开即用 |
| **桌面运维** | 硬件检测、系统监控、安全中心端口扫描、网络与 NAS 服务集中在一个窗口 |
| **本地 AI** | Agent 智能体接 LM Studio / Ollama / OpenAI 兼容 API，模型与数据留在本地 |
| **装机与文件共享** | PXE 网络装机 + 多版本 NAS，一套仓库覆盖装机、共享与组网 |
| **学习多语言** | NAS 2 提供 20 种语言同构实现，另附 Rust 平台重写版可对照阅读 |

<a id="llm" name="llm"></a>

## 为本地大模型而生 🤖

在本地私密运行 **gpt-oss、Qwen3、Gemma3、DeepSeek** 等模型，由 OpenClaw 联合 LM Studio 提供。

安装 LM Studio：

```bash
# macOS / Linux
curl -fsSL https://lmstudio.ai/install.sh | bash

# Windows (PowerShell)
irm https://lmstudio.ai/install.ps1 | iex
```

安装 OpenClaw：

```bash
npm install -g openclaw@latest
openclaw onboard --install-daemon
openclaw channels login
openclaw gateway --port 18789
```

本地默认控制台：<http://127.0.0.1:18789/>

架构：

```text
WhatsApp / Telegram / Slack / Discord / Feishu / LINE / Teams / Matrix ...
               │
               ▼
        ┌─────────────┐
        │   Gateway    │  ws://127.0.0.1:18789
        └──────┬───────┘
               ├─ Pi agent (RPC)
               ├─ CLI (openclaw …)
               ├─ WebChat UI
               ├─ macOS app
               └─ iOS / Android nodes
```

若 PowerShell 提示「禁止运行脚本」，请以管理员身份执行 `Set-ExecutionPolicy RemoteSigned`（输入 `Y` 或 `A`）。

<a id="languages" name="languages"></a>

## 技术栈与编程语言

主力代码是 Python 与 Go，工程脚本使用 Batch 与 Shell；`小思超级多版本NAS 2/` 用 20 种语言实现了同一套 NAS 服务，合计 22 种语言。

| # | 语言 | 分类 | 使用位置 / 用途 |
| :--: | :-- | :-- | :-- |
| 1 | [**Python**](https://www.python.org/) | 主力开发 | 桌面平台、网络 / 视觉 / 服务管理、PXE、NAS；根目录 `*.py`、`小思超级服务/小思超级PXE/` |
| 2 | [**Go**](https://go.dev/) | 主力开发 | 多版本 NAS 服务端；`小思超级服务/小思超级多版本NAS 1/` |
| 3 | [**Batch**](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/windows-commands) | 工程脚本 | Windows 一键安装 / 启动；`快速搭建/*.bat`、`小思超级服务/**/*.bat` |
| 4 | [**Shell**](https://www.gnu.org/software/bash/) | 工程脚本 | Linux / macOS 一键安装 / 启动；`快速搭建/*.sh`、`小思超级服务/**/*.sh` |
| 5 | [**JavaScript**](https://developer.mozilla.org/en-US/docs/Web/JavaScript) ([Node.js](https://nodejs.org/)) | NAS 2 | `nodejs/`，Express 服务 |
| 6 | [**TypeScript**](https://www.typescriptlang.org/) | NAS 2 | `typescript/` |
| 7 | [**Java**](https://dev.java/) | NAS 2 | `java/`，Spring Boot |
| 8 | [**Kotlin**](https://kotlinlang.org/) | NAS 2 | `kotlin/` |
| 9 | [**Scala**](https://www.scala-lang.org/) | NAS 2 | `scala/` |
| 10 | [**C#**](https://learn.microsoft.com/en-us/dotnet/csharp/) | NAS 2 | `csharp/`，.NET |
| 11 | [**F#**](https://dotnet.microsoft.com/en-us/languages/fsharp) | NAS 2 | `fsharp/`，.NET |
| 12 | [**C++**](https://isocpp.org/) | NAS 2 | `cpp/`，原生实现 |
| 13 | [**Rust**](https://www.rust-lang.org/) | NAS 2 · 平台重写 | `rust/`；平台 Rust 版 `Rust架构/` |
| 14 | [**Swift**](https://www.swift.org/) | NAS 2 | `swift/` |
| 15 | [**Dart**](https://dart.dev/) | NAS 2 | `dart/` |
| 16 | [**Ruby**](https://www.ruby-lang.org/en/) | NAS 2 | `ruby/`，Sinatra |
| 17 | [**PHP**](https://www.php.net/) | NAS 2 | `php/` |
| 18 | [**Perl**](https://www.perl.org/) | NAS 2 | `perl/` |
| 19 | [**Lua**](https://www.lua.org/) | NAS 2 | `lua/` |
| 20 | [**Crystal**](https://crystal-lang.org/) | NAS 2 | `crystal/` |
| 21 | [**Nim**](https://nim-lang.org/) | NAS 2 | `nim/` |
| 22 | [**Elixir**](https://elixir-lang.org/) | NAS 2 | `elixir/` |

`小思超级服务/小思超级多版本NAS 2/` 提供 20 种语言的同构实现——上表第 5～22 项，加上 Python 与 Go；仓库内 `SecureCRT汉化版/` 等第三方目录附带的 VBScript / Python 示例脚本不计入统计，版权归原作者所有。

<a id="rust" name="rust"></a>

### Rust 架构版

`Rust架构/xiaosi_platform/` 是平台的 Rust 重写版：基于 eframe / egui，把硬件检测、进程、网络服务、NAS 与 Agent 收进同一个原生窗口，构建与功能说明见 [Rust 架构说明](Rust架构/README.md)。

<a id="architecture" name="architecture"></a>

## 第五代架构（GEN）

本架构正式名称为 Generation 5 架构，简称第五代GEN架构（GEN = Generation），使用 Rust 与 Python 最新一代技术打造，而不是代码生成器。平台分为五层：界面只负责呈现，耗时任务交给线程池，数据与外部接口各自独立，因此扫描硬件、下载大文件或轮询监控时，主窗口仍然可以操作。

### 核心组成

| 层级 | 职责 | 组成 |
| :-- | :-- | :-- |
| 用户界面层 | 窗口、标签页与状态呈现 | 主窗口 `MainApplication`，硬件检测 / 核心功能 / 下载工具 / 实时监控 / 系统设置标签页，状态栏 |
| 功能模块层 | 组织各项能力 | 硬件检测、核心功能、下载工具、实时监控、系统设置模块 |
| 线程管理层 | 调度耗时任务 | 硬件检测线程、线程池 `ThreadPool`、下载线程、监控线程 |
| 数据处理层 | 配置、日志与数据模型 | 配置管理、日志系统、硬件信息数据类 |
| 外部接口层 | 访问系统与网络 | 浏览器接口、子进程调用、文件操作、HTTP 请求 |

### 关键机制

**渲染与计算分离。** 卡片玻璃质感、圆角抗锯齿与模糊等像素运算交给 GPU；CPU 专注硬件采样、端口探测与网络测速。CUDA 可用时使用 GPU 绘制，没有独显或驱动不支持时回退到纯 CPU 兼容模式。

**模块化装配。** 侧栏把 Agent 智能体、超级网络 PRO、NAS 服务、文件管理、备份还原、安全中心、开发工具、系统设置等模块装配进同一窗口，按需切换。

**线程池调度。** 硬件检测、下载与监控分别进入后台线程；线程池负责并发任务，界面线程只接收结果。这是检测硬件时界面不卡顿的原因。

完整的分层说明、线程模型、降级表与可运行的代码底座见 [GEN架构/README.md](GEN架构/README.md)；底座只提供契约与装配骨架，不包含核心实现。

### 性能与边界

实时监控每秒刷新，下载支持多线程分块与断点续传；GPU 负责像素运算，CPU 负责采样与探测，两者按负载分工。GPU 加速需要可用的 CUDA 环境；PXE 需要管理员 / root 权限，NAS 与网络服务需要对应端口可用。

<p align="center">
  <img src="image.png" width="860" alt="小思分布式人工智能平台分层架构图" />
</p>
<p align="center">第 一/二/三/四 代 GEN 架构</p>

<p align="center">
  <a href="https://raw.gitcode.com/user-images/assets/9293520/2e30d969-231e-49f6-9ff6-d26ba8c37be4/架构图-120帧-功能全开.gif"><img src="https://raw.gitcode.com/user-images/assets/9293520/2e30d969-231e-49f6-9ff6-d26ba8c37be4/架构图-120帧-功能全开.gif" width="860" alt="架构图（120 帧，功能全开）" /></a>
</p>
<p align="center">第五代GEN架构（Generation 5 架构）</p>

<a id="versions" name="versions"></a>

## 版本

Generation 5 架构（第五代GEN架构）已应用在 4.26.4.24 及后续版本；小思超级电脑管家于 2026 年 10 月发布。

| 版本 | 系列 | 定位 | 支持平台 | 核心优点 |
| :-- | :-- | :-- | :-- | :-- |
| **基础版** | 数字系列（11 系列） | 标准版，稳定够用 | Windows 10/11 (x86/x64)、Windows Server 2019/2022 | 界面简洁、启动快、占用低、依赖少 |
| **Pro Max X3D** | ULTRA 系列 | 进阶版，跨平台 + 多线程 | 上述 + Linux (Ubuntu/CentOS)、macOS | 线程池并发、多线程下载、监控日志缓存、UI 美化 |
| **Ultra X3D** | ULTRA 系列（11 ULTRA X3D） | 旗舰版，功能最全 | 上述 + iOS | 硬件检测深度、断点续传、iOS 远程访问 |
| **NEXT** | NEXT 系列（NEXT 1 2025） | 非正式版本 | Windows 11 / Windows 11 专业版 | 安装包一体性 |

### 功能对照

| 功能 | 基础版 | Pro Max X3D | Ultra X3D | NEXT |
| :-- | :---: | :---: | :---: | :---: |
| 一站式工具箱 | ✅ | ✅ | ✅ | ✅ |
| 多线程下载 | 基础 | 线程池并发 | 断点续传 | ✅ |
| 硬件检测（CPU / GPU） | 基础 | 深度 | 深度+ | ✅ |
| 系统监控仪表盘 | ✅ | ✅ | ✅ | ✅ |
| 监控日志缓存 | — | ✅ | ✅ | ✅ |
| UI 美化 | 基础 | ✅ | ✅ | ✅ |
| 跨平台（Linux / macOS） | — | ✅ | ✅ | — |
| iOS 远程访问 | — | — | ✅ | — |
| 一体化安装包 | ✅ | ✅ | ✅ | ✅ |

选型建议：日常 Windows 使用选 **基础版**；需要跨平台 + 多线程选 **Pro Max X3D**；需要 iOS 远程 + 全功能选 **Ultra X3D**；追求一体化安装包选 **NEXT**。各版本详细发布记录与下载见 [Release 页面](https://gitcode.com/dirde12078fb5/Xiaosi-Distributed-Artificial-Intelligence-Platform/releases)。

## 安全、合规与免责

- 本平台**核心功能**（桌面工具箱、下载器、硬件检测、网络 / 视觉 / 服务 / 大模型 / PXE / NAS 等模块）均为本项目自有代码，遵循 **MIT** 许可证。
- 仓库内 `SecureCRT汉化版/`、`Windows 激活/`、`Windows 更新延迟/` 等目录下的**第三方工具版权归原作者所有**，仅作学习与便利性集成，**不参与发行版商业分发**；商业使用请购买正版。若你是权利方且要求移除，请通过下方联系方式告知，我们将即时处理。
- 使用任何激活 / 破解类工具的风险由使用者自行承担，请遵守当地法律法规。

<a id="contact" name="contact"></a>

## 社区

| 渠道 | 联系方式 |
| :-- | :-- |
| 微信 | `szx20050719` |
| 邮箱 | [dirde12078904@163.com](mailto:dirde12078904@163.com) |
| 哔哩哔哩 | [BV1zV27B8EMH](https://www.bilibili.com/video/BV1zV27B8EMH) |
| 夸克网盘群 | [点击加入](https://pan.quark.cn/g/8968af6533) |

欢迎加入项目，让更多开源软件接入进来：

- 参与者邀请（有效期至 2027-02-01）：[点击加入](https://gitcode.com/invite/link/cdd051b1807242f69dfc)
- 开发者邀请（有效期至 2027-06-30）：[点击加入](https://gitcode.com/invite/link/d53b72e65ce9453ab9d3)

### GitLab 社区纪念卡

[![小思 GitLab 社区纪念卡](assets/gitlab-artisan-showcase.zh.png)](https://gitlab.com/xiaosi_distributed_artificial_intelligence_platform/xiaosi-distributed-artificial-intelligence-platform)

<p align="center">
  <a href="https://gitcode.com/dirde12078fb5/Xiaosi-Distributed-Artificial-Intelligence-Platform"><img src="https://gitcode.com/dirde12078fb5/Xiaosi-Distributed-Artificial-Intelligence-Platform/starcharts.svg?variant=light" width="760" alt="Star 趋势" /></a>
</p>
<p align="center">Star 趋势。如果这个项目对你有帮助，欢迎点一个 Star。</p>

## 许可证

本项目核心功能以 [MIT 许可证](./LICENSE) 开源。

## 社会贡献及版权证书

<div align="center">
  <img src="https://raw.gitcode.com/user-images/assets/9293520/ce1a5477-94c3-4e26-a53a-dc77a98ea5d6/屏幕截图_2026-10-13_212553.png" width="400" alt="社会贡献及版权证书 1" />
  <img src="https://raw.gitcode.com/user-images/assets/9293520/4dd721cd-0613-45b2-91b8-a124498c0f36/屏幕截图_2026-11-07_191549.png" width="400" alt="社会贡献及版权证书 2" />

  <br/><br/>

  <p>小思分布式人工智能平台 · MIT License</p>
  <p><a href="#top">回到顶部</a></p>
</div>
