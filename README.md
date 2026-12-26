<p align="center">
  <a href="assets/xs-header-loop.mp4"><img src="assets/xs-header-loop.gif" width="800" alt="小思平台水晶卡循环展示"></a>
</p>

<p align="center">
  <b>简体中文</b> |
  <a href="README.en.md">English</a> |
  <a href="#project-guides">项目文档</a> |
  <a href="GEN架构/README.md">架构说明</a> |
  <a href="https://gitlab.com/xiaosi_distributed_artificial_intelligence_platform/xiaosi-distributed-artificial-intelligence-platform/-/issues">反馈</a>
</p>

<h1 align="center">小思分布式人工智能平台</h1>

<p align="center">桌面工具、视觉处理与本地模型工作台，配合独立的架构演示与服务项目。</p>

<p align="center">
  <a href="https://gitcode.com/dirde12078fb5/Xiaosi-Distributed-Artificial-Intelligence-Platform/releases"><strong>下载发行版</strong></a> ·
  <a href="#quick-start"><strong>快速开始</strong></a>
</p>

## 项目简介

本仓库包含 Python 视觉工具、Rust 桌面应用源码、Generation 5 架构演示底座，以及文件服务和网络装机子项目。各部分有不同的入口和依赖，使用前请先选择需要的模块。

## 主要内容

- **桌面应用**提供硬件与系统指标展示、文件管理和开发工具等页面。Rust 版源码使用 `eframe` / `egui`，具体功能见其文档。
- **大模型工作台**位于 Rust 应用的 Agent 模块，包含 LM Studio、Ollama 等 OpenAI 兼容服务预设。
- **视觉工具**使用 Python 和 OpenCV 采集、处理并显示摄像头画面。
- **架构演示**展示页面装配、采样和消息传递，供阅读 Generation 5 设计时参考。
- **独立项目**包含 NAS 文件服务与 PXE 网络装机，分别维护各自的入口和文档。

## 从哪里开始

| 目标 | 入口 | 说明 |
| --- | --- | --- |
| 获取打包程序 | [Windows 文件](软件本体/Windows/) · [Linux 文件](软件本体/Linux/) | 仓库内提供安装包和 RPM。Linux 使用说明见[安装与使用手册](软件本体/Linux/安装与使用手册.md)。 |
| 运行视觉工具 | [视觉管理模块](小思分布式视觉管理模块.py) | Python 图形界面，用于摄像头画面采集与显示。 |
| 阅读桌面应用源码 | [Rust 架构](Rust架构/README.md) | 基于 `eframe` / `egui` 的桌面应用。 |
| 体验架构演示 | [GEN 架构](GEN架构/README.md) | 包含可运行的演示底座，用于展示页面、运行时和采样适配器的组合。 |
| 查找独立服务 | [小思超级服务](小思超级服务/) | 各子项目有各自的说明和运行环境。 |

<a id="quick-start"></a>

## 快速开始

### Python 视觉工具

在仓库根目录创建虚拟环境并安装视觉模块依赖。摄像头需要可用的设备和系统权限。

```powershell
python -m venv .venv
.\.venv\Scripts\python.exe -m pip install -r "requirements 视觉模块.txt"
.\.venv\Scripts\python.exe "小思分布式视觉管理模块.py"
```

以上命令适用于 Windows PowerShell。Linux 或 macOS 可使用虚拟环境中的 `.venv/bin/python`。具体设备兼容性取决于系统、摄像头与 OpenCV 环境。

### Generation 5 演示

演示位于 `GEN架构`，使用 Python 和 Tk。进入该目录后运行图形演示，或用无窗口模式进行一次演示自检。

```bash
cd GEN架构
python -m gen_base.demo
python -m gen_base.demo --headless
```

可通过 `--lang zh` 或 `--lang en` 指定界面语言。演示使用示例采样器，完整设计说明见 [GEN 架构文档](GEN架构/README.md)。

### Rust 桌面应用

Rust 项目位于 `Rust架构/xiaosi_platform`，使用 Cargo 管理依赖。环境要求、构建和测试步骤见 [Rust 架构文档](Rust架构/README.md)。本次文档整理未执行编译或跨平台运行测试。

## 仓库结构

```text
.
├── assets/                 品牌图片与界面素材
├── GEN架构/                Generation 5 说明与 Python 演示底座
├── Rust架构/               Rust 桌面应用
├── 小思超级服务/           PXE 与各代 NAS 子项目
├── 快速搭建/               Windows 和 Shell 安装、启动脚本
├── 软件本体/               Windows 安装包、Linux RPM 与手册
├── 实践实验/               学习资料与实验文档
└── 小思分布式视觉管理模块.py  Python 视觉工具入口
```

<a id="project-guides"></a>

## 子项目文档

- [PXE 子项目](<小思超级服务/小思超级PXE/README.md>)
- [NAS 第一代](<小思超级服务/小思超级多版本NAS 1/README.md>)
- [NAS 第二代](<小思超级服务/小思超级多版本NAS 2/README.md>)
- [NAS 第三代](<小思超级服务/小思超级多版本NAS 3/README.md>)
- [实践实验资料](实践实验/README.md)

各子项目的依赖、支持环境和启动方式以对应文档为准。仓库中的架构说明包含设计目标，实际实现范围应结合对应源码和演示确认。

## 许可证

仓库许可证见 [LICENSE](LICENSE)。随附的第三方软件、安装包和资料可能有各自的许可条款，使用前请查看其原始许可。