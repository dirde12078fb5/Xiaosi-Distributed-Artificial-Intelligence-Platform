<p align="center">
  <a href="assets/xs-header-loop.mp4"><img src="assets/xs-header-loop.gif" width="800" alt="Xiaosi crystal card loop"></a>
</p>

<p align="center">
  <a href="README.md">简体中文</a> |
  <b>English</b> |
  <a href="#project-guides">Project guides</a> |
  <a href="GEN架构/README.md">Architecture</a> |
  <a href="https://gitlab.com/xiaosi_distributed_artificial_intelligence_platform/xiaosi-distributed-artificial-intelligence-platform/-/issues">Feedback</a>
</p>

<h1 align="center">Xiaosi Distributed Artificial Intelligence Platform</h1>

<p align="center">Desktop utilities, camera processing and a local model workspace, alongside independent architecture demos and services.</p>

<p align="center">
  <a href="https://gitcode.com/dirde12078fb5/Xiaosi-Distributed-Artificial-Intelligence-Platform/releases"><strong>Download releases</strong></a> ·
  <a href="#quick-start"><strong>Quick start</strong></a>
</p>

## Project overview

The repository includes a Python vision utility, a Rust desktop application, a Generation 5 architecture demo, and file-service and network-installation projects. Each component has its own entry point and dependencies.

## What is included

- **Desktop application** pages cover hardware and system metrics, file management and developer utilities. The Rust source uses `eframe` and `egui`.
- **Model workspace** features in the Rust Agent module include presets for OpenAI-compatible services such as LM Studio and Ollama.
- **Vision utility** uses Python and OpenCV to capture, process and display camera frames.
- **Architecture demo** illustrates page assembly, sampling and message passing for readers of the Generation 5 design.
- **Independent projects** include NAS file services and PXE network installation, each with its own entry points and documentation.

## Where to start

| Goal | Entry point | Notes |
| --- | --- | --- |
| Find packaged builds | [Windows files](软件本体/Windows/) · [Linux files](软件本体/Linux/) | The repository includes installers and an RPM. See the [Linux manual](软件本体/Linux/安装与使用手册.md). |
| Run the vision utility | [Vision module](小思分布式视觉管理模块.py) | A Python GUI for capturing and displaying camera frames. |
| Explore the desktop source | [Rust architecture](Rust架构/README.md) | A desktop application built with `eframe` and `egui`. |
| Try the architecture demo | [GEN architecture](GEN架构/README.md) | A runnable demo of pages, runtime components and a sampling adapter. |
| Find independent services | [Service projects](小思超级服务/) | Each project has its own documentation and runtime requirements. |

<a id="quick-start"></a>

## Quick start

### Python vision utility

From the repository root, create a virtual environment and install the vision dependencies. Camera access requires a working device and the appropriate system permissions.

```powershell
python -m venv .venv
.\.venv\Scripts\python.exe -m pip install -r "requirements 视觉模块.txt"
.\.venv\Scripts\python.exe "小思分布式视觉管理模块.py"
```

These commands are for Windows PowerShell. On Linux or macOS, use `.venv/bin/python` from the virtual environment. Device compatibility depends on the operating system, camera and OpenCV environment.

### Generation 5 demo

The demo uses Python and Tk. From the `GEN架构` directory, run the GUI or perform a headless demo check.

```bash
cd GEN架构
python -m gen_base.demo
python -m gen_base.demo --headless
```

Use `--lang zh` or `--lang en` to select the interface language. The demo uses a sample adapter. See the [GEN architecture guide](GEN架构/README.md) for the design.

### Rust desktop application

The Rust project lives in `Rust架构/xiaosi_platform` and uses Cargo for dependencies. See the [Rust architecture guide](Rust架构/README.md) for prerequisites, build and test instructions. This documentation update did not include compilation or cross-platform runtime testing.

## Repository layout

```text
.
├── assets/                 Brand and interface assets
├── GEN架构/                Generation 5 guide and Python demo
├── Rust架构/               Rust desktop application
├── 小思超级服务/           PXE and NAS projects
├── 快速搭建/               Windows and shell setup scripts
├── 软件本体/               Windows installers, Linux RPM and manual
├── 实践实验/               Learning and lab materials
└── 小思分布式视觉管理模块.py  Python vision entry point
```

<a id="project-guides"></a>

## Project guides

- [PXE project](<小思超级服务/小思超级PXE/README.md>)
- [NAS generation 1](<小思超级服务/小思超级多版本NAS 1/README.md>)
- [NAS generation 2](<小思超级服务/小思超级多版本NAS 2/README.md>)
- [NAS generation 3](<小思超级服务/小思超级多版本NAS 3/README.md>)
- [Practice materials](实践实验/README.md)

Consult each project guide for its dependencies, supported environments and entry points. Architecture descriptions also cover design goals. Check the corresponding source and demo for the implemented scope.

## License

See [LICENSE](LICENSE) for the repository license. Bundled third-party software, installers and materials may have separate terms. Review their original licenses before use.