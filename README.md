<p align="center">
  <a href="#zh-cn"><img src="assets/xs-logo-mark.png" width="150" height="150" alt="小思平台 XS logo"></a>
</p>

<p align="center">
  <a href="#zh-cn">简体中文</a> · <a href="#en">English</a> ·
  <a href="#screenshots">界面 / Screenshots</a>
</p>

<p align="center">
  <a href="https://gitcode.com/dirde12078fb5/Xiaosi-Distributed-Artificial-Intelligence-Platform/releases"><img src="https://img.shields.io/badge/发行版-下载-ef5b2a" alt="Download releases"></a>
  <img src="https://img.shields.io/badge/Python-3776AB?logo=python&logoColor=white" alt="Python">
  <img src="https://img.shields.io/badge/Rust-8C4B2D?logo=rust&logoColor=white" alt="Rust">
  <img src="https://img.shields.io/badge/Go-00ADD8?logo=go&logoColor=white" alt="Go">
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-MIT-2E7D32" alt="MIT"></a>
</p>

# 小思分布式人工智能平台

*Xiaosi Distributed Artificial Intelligence Platform*

小思平台将桌面工具、硬件监测、本地模型工作台和视觉工具整理在同一仓库中，并提供独立的文件服务、网络装机项目与架构演示。

The Xiaosi repository brings together desktop utilities, hardware monitoring, a local model workspace and vision tools. It also contains independent file-service and network-installation projects and an architecture demo.

<p align="center">
  <a href="https://gitcode.com/dirde12078fb5/Xiaosi-Distributed-Artificial-Intelligence-Platform/releases">下载发行版 / Releases</a> ·
  <a href="#quick-start-zh">快速开始</a> · <a href="#quick-start-en">Quick start</a> ·
  <a href="#project-guides-zh">项目文档</a> · <a href="#project-guides-en">Project guides</a>
</p>

<a id="screenshots"></a>

## 界面一览 · Screenshots

**核心功能 · Core features** — 桌面工具与 GPU 指标 / Desktop tools and GPU metrics

<p align="center"><img src="assets/screenshots/core.png" width="850" alt="核心功能与 GPU 指标 / Core features and GPU metrics"></p>

**Agent 工作台 · Agent workspace** — 模型对话与本地模型状态 / Model conversations and local model status

<p align="center"><img src="assets/screenshots/agent.png" width="850" alt="Agent 工作台 / Agent workspace"></p>

**实时监控 · Live monitoring** — CPU、内存、磁盘与 GPU 指标 / CPU, memory, disk and GPU metrics

<p align="center"><img src="assets/screenshots/monitor.png" width="850" alt="实时监控 / Live monitoring"></p>

<a id="zh-cn"></a>

## 简体中文

### 核心功能

#### 模型与 Agent

- Rust 桌面应用的 Agent 模块提供模型对话工作台。
- 内置 LM Studio、Ollama 等 OpenAI 兼容服务预设，具体可用能力取决于服务配置。

#### 桌面工具与硬件监测

- 桌面页面包含硬件与系统指标展示、文件管理和开发工具。
- Rust 应用使用 `eframe` 和 `egui` 构建界面，通过 Cargo 管理依赖。

#### 视觉处理

- Python 视觉模块使用 OpenCV 采集、处理并显示摄像头画面。
- 模块有独立入口和依赖文件，使用时需要可用的摄像头。

#### 独立服务与架构

- NAS 子项目提供不同代际的文件服务实现。
- PXE 子项目面向网络启动与系统安装。
- Generation 5 底座演示页面装配、采样和消息传递。完整设计目标见 [GEN 架构说明](GEN架构/README.md)。

<a id="quick-start-zh"></a>

### 快速开始

#### 获取发行版

从 [GitCode Releases](https://gitcode.com/dirde12078fb5/Xiaosi-Distributed-Artificial-Intelligence-Platform/releases) 查看发行版。仓库也包含 [Windows 安装文件](软件本体/Windows/) 和 [Linux RPM 与手册](软件本体/Linux/)。Linux 安装步骤见[安装与使用手册](软件本体/Linux/安装与使用手册.md)。

#### 运行 Python 视觉工具

在仓库根目录使用 Windows PowerShell 创建虚拟环境并安装依赖。

```powershell
python -m venv .venv
.\.venv\Scripts\python.exe -m pip install -r "requirements 视觉模块.txt"
.\.venv\Scripts\python.exe "小思分布式视觉管理模块.py"
```

Linux 和 macOS 可使用虚拟环境中的 `.venv/bin/python`。设备兼容性取决于系统、摄像头和 OpenCV 环境。

#### 体验 Generation 5 演示

进入 `GEN架构` 目录，使用 Python 和 Tk 运行图形演示。

```bash
cd GEN架构
python -m gen_base.demo
```

无窗口自检可运行 `python -m gen_base.demo --headless`。使用 `--lang zh` 或 `--lang en` 选择界面语言。

#### 构建 Rust 应用

Rust 项目位于 `Rust架构/xiaosi_platform`。工具链要求、运行和构建步骤见 [Rust 架构文档](Rust架构/README.md)。

<a id="project-guides-zh"></a>

### 项目文档

| 文档 | 内容 |
| --- | --- |
| [Rust 架构](Rust架构/README.md) | 桌面应用源码、构建与目录结构 |
| [GEN 架构](GEN架构/README.md) | Generation 5 设计与演示底座 |
| [Linux 使用手册](软件本体/Linux/安装与使用手册.md) | RPM 安装与使用 |
| [PXE](<小思超级服务/小思超级PXE/README.md>) | 网络装机子项目 |
| [NAS 第一代](<小思超级服务/小思超级多版本NAS 1/README.md>) | 第一代文件服务 |
| [NAS 第二代](<小思超级服务/小思超级多版本NAS 2/README.md>) | 多语言文件服务实现 |
| [NAS 第三代](<小思超级服务/小思超级多版本NAS 3/README.md>) | 第三代文件服务 |
| [实践实验](实践实验/README.md) | 学习资料与实验文档 |

各子项目的依赖和运行环境以对应文档为准。

### 仓库结构

```text
.
├── assets/                 品牌图片与界面素材
├── GEN架构/                Generation 5 说明与演示
├── Rust架构/               Rust 桌面应用
├── 小思超级服务/           PXE 与 NAS 子项目
├── 快速搭建/               安装和启动脚本
├── 软件本体/               安装文件与手册
├── 实践实验/               学习资料
└── 小思分布式视觉管理模块.py  视觉工具入口
```

### 参与贡献

欢迎通过 [GitLab Issues](https://gitlab.com/xiaosi_distributed_artificial_intelligence_platform/xiaosi-distributed-artificial-intelligence-platform/-/issues) 反馈问题或建议。提交修改时，请说明涉及的模块、变更内容和验证方式，并通过合并请求提交。

### 许可证

仓库许可证见 [LICENSE](LICENSE)。随附的第三方软件、安装包和资料可能有各自的许可条款，请查看其原始许可。

<a id="en"></a>

## English

### Key features

#### Models and agents

- The Rust desktop application's Agent module provides a model conversation workspace.
- Presets include OpenAI-compatible services such as LM Studio and Ollama. Availability depends on the service configuration.

#### Desktop tools and hardware monitoring

- Desktop pages cover hardware and system metrics, file management and developer utilities.
- The Rust application uses `eframe` and `egui` for its interface and Cargo for dependencies.

#### Vision processing

- The Python vision module uses OpenCV to capture, process and display camera frames.
- It has its own entry point and dependency file and requires an available camera.

#### Independent services and architecture

- NAS projects provide several generations of file-service implementations.
- The PXE project covers network boot and operating-system installation.
- The Generation 5 demo illustrates page assembly, sampling and message passing. See the [GEN architecture guide](GEN架构/README.md) for the design.

<a id="quick-start-en"></a>

### Quick start

#### Get a packaged build

See [GitCode Releases](https://gitcode.com/dirde12078fb5/Xiaosi-Distributed-Artificial-Intelligence-Platform/releases) for releases. The repository also contains [Windows installers](软件本体/Windows/) and a [Linux RPM and manual](软件本体/Linux/). See the [Linux manual](软件本体/Linux/安装与使用手册.md) for installation instructions.

#### Run the Python vision utility

From the repository root, create a virtual environment and install the dependencies in Windows PowerShell.

```powershell
python -m venv .venv
.\.venv\Scripts\python.exe -m pip install -r "requirements 视觉模块.txt"
.\.venv\Scripts\python.exe "小思分布式视觉管理模块.py"
```

On Linux or macOS, use `.venv/bin/python` from the virtual environment. Device compatibility depends on the operating system, camera and OpenCV environment.

#### Try the Generation 5 demo

From the `GEN架构` directory, use Python and Tk to open the graphical demo.

```bash
cd GEN架构
python -m gen_base.demo
```

For a headless check, run `python -m gen_base.demo --headless`. Use `--lang zh` or `--lang en` to select the interface language.

#### Build the Rust application

The Rust project is in `Rust架构/xiaosi_platform`. See the [Rust architecture guide](Rust架构/README.md) for toolchain requirements and build instructions.

<a id="project-guides-en"></a>

### Project guides

| Guide | Contents |
| --- | --- |
| [Rust architecture](Rust架构/README.md) | Desktop source, build instructions and layout |
| [GEN architecture](GEN架构/README.md) | Generation 5 design and demo |
| [Linux manual](软件本体/Linux/安装与使用手册.md) | RPM installation and usage |
| [PXE](<小思超级服务/小思超级PXE/README.md>) | Network installation project |
| [NAS generation 1](<小思超级服务/小思超级多版本NAS 1/README.md>) | First-generation file service |
| [NAS generation 2](<小思超级服务/小思超级多版本NAS 2/README.md>) | File services in multiple languages |
| [NAS generation 3](<小思超级服务/小思超级多版本NAS 3/README.md>) | Third-generation file service |
| [Practice materials](实践实验/README.md) | Learning and lab documents |

Consult each guide for its own dependencies and runtime requirements. Most project guides are in Chinese.

### Repository layout

```text
.
├── assets/                 Brand and interface assets
├── GEN架构/                Generation 5 guide and demo
├── Rust架构/               Rust desktop application
├── 小思超级服务/           PXE and NAS projects
├── 快速搭建/               Installation and launch scripts
├── 软件本体/               Installers and manuals
├── 实践实验/               Learning materials
└── 小思分布式视觉管理模块.py  Vision utility entry point
```

### Contributing

Use [GitLab Issues](https://gitlab.com/xiaosi_distributed_artificial_intelligence_platform/xiaosi-distributed-artificial-intelligence-platform/-/issues) to share issues or suggestions. When submitting a merge request, describe the affected component, the change and how it was verified.

### License

See [LICENSE](LICENSE) for the repository license. Bundled third-party software, installers and materials may have separate terms. Review their original licenses.
