# 构建与打包指南

本文档完整介绍小思分布式人工智能平台的编译、构建与打包流程，覆盖 Python 主平台、GEN 架构底座、Rust 架构重写版、小思超级多版本 NAS 与小思超级 PXE，以及发行版打包与发布步骤。

## 1. 环境要求

| 组件 | 版本要求 | 用途 |
| --- | --- | --- |
| Python | 3.14 及以上 | 主桌面平台、网络 / 视觉 / 服务管理、PXE、NAS Python 版 |
| pip | 25.x 及以上 | 安装 Python 依赖 |
| Rust | stable（见 `Rust架构/xiaosi_platform/rust-toolchain.toml`） | Rust 架构重写版、NAS Rust 版 |
| Go | 1.24 及以上 | 小思超级多版本 NAS 第一代与第二代 Go 版 |
| Node.js | 20 LTS 及以上 | 大模型管理（OpenClaw）、NAS Node.js / TypeScript 版 |
| JDK | 17 及以上 | NAS Java / Kotlin / Scala 版 |
| .NET SDK | 8.0 及以上 | NAS C# / F# 版 |
| 7-Zip | 最新版 | 解压与打包发行版压缩包 |

操作系统支持：Windows 10 / 11（x64、ARM64）、Windows Server 2019 / 2022、macOS、Linux（Ubuntu、Debian、CentOS、Fedora、RHEL、Rocky Linux、AlmaLinux、openSUSE）。

## 2. 获取源码

```bash
git clone https://gitcode.com/dirde12078fb5/Xiaosi-Distributed-Artificial-Intelligence-Platform.git
cd Xiaosi-Distributed-Artificial-Intelligence-Platform
```

仓库体积较大，建议使用浅克隆：

```bash
git clone --depth 1 https://gitcode.com/dirde12078fb5/Xiaosi-Distributed-Artificial-Intelligence-Platform.git
```

## 3. 安装 Python 依赖

三份 requirements 文件分别对应不同模块，依赖版本已用 `==` 固定：

```bash
# 基础依赖 + 网络模块
pip install -r requirements.txt

# 视觉管理模块
pip install -r "requirements 视觉模块.txt"

# 服务管理模块
pip install -r "requirements 服务管理.txt"
```

Windows 可直接双击 `快速搭建\一键安装.bat`，Linux / macOS 执行 `bash 快速搭建/install.sh` 一键安装全部依赖。

## 4. 运行与构建各模块

### 4.1 主桌面平台（Python）

```bash
python 小思分布式人工智能网络模块.py     # 网络管理 (WLAN)
python 小思分布式视觉管理模块.py         # 视觉管理
python 内网通服.py && python 外网通服.py  # 服务管理
```

### 4.2 GEN 架构底座（Python）

```bash
cd GEN架构
python gen_base/demo.py      # 运行最小可运行底座演示
# Windows 也可双击 运行底座.bat
```

### 4.3 Rust 架构重写版（Cargo 构建）

```bash
cd Rust架构/xiaosi_platform

# 调试运行
cargo run

# 编译发布版（优化构建）
cargo build --release

# 编译产物位置
# Windows: target/release/xiaosi_platform.exe
# Linux / macOS: target/release/xiaosi_platform
```

依赖已锁定在 `Cargo.lock`，工具链版本由 `rust-toolchain.toml` 指定，构建脚本为 `build.rs`（用于嵌入 Windows 图标资源）。跨平台打包可在目标平台分别执行 `cargo build --release`，或使用 `cargo build --release --target x86_64-pc-windows-gnu` 交叉编译。

### 4.4 小思超级多版本 NAS

第一代（Go）：

```bash
cd "小思超级服务/小思超级多版本NAS 1"
go build -o nas-server ./cmd/server
./nas-server
```

第二代（20 种语言，统一 API 与配置）：

```bash
cd "小思超级服务/小思超级多版本NAS 2"

# Go 版
cd go && go build -o nas_go . && ./nas_go

# Rust 版
cd rust && cargo build --release

# Python 版（零依赖）
cd python && python nas_server.py

# Node.js / TypeScript 版
cd nodejs && npm install && npm start

# Java 版（Spring Boot）
cd java && mvn clean package && java -jar target/*.jar

# C++ 版
cd cpp && g++ -O2 -std=c++17 main.cpp -o nas_server

# 其他语言（Kotlin / Scala / C# / F# / Swift / Dart / Ruby / PHP / Perl / Lua / Crystal / Nim / Elixir）
# 各自目录内均提供 start.bat / start.sh 一键构建启动脚本
```

### 4.5 小思超级 PXE（纯标准库）

```bash
cd 小思超级服务/小思超级PXE
python gui.py            # 图形界面
python cli.py server     # 命令行服务（需管理员 / root）
```

## 5. 打包发行版

### 5.1 主平台打包为可执行文件

使用 PyInstaller 将主平台入口打包为单文件可执行程序：

```bash
pip install pyinstaller
pyinstaller --noconfirm --onefile --windowed --icon xiaosi.ico ^
  --name "XiaosiPlatform" ^
  小思分布式人工智能网络模块.py
```

Linux / macOS 将 `^` 换为 `\` 续行符，并把输出后缀改为对应平台格式。

### 5.2 源码归档打包

```bash
# 生成版本压缩包（排除 .git 与缓存）
git archive --format=zip --prefix=xiaosi-platform-5.26.11.29/ -o xiaosi-platform-5.26.11.29.zip HEAD

# 生成校验和
certutil -hashfile xiaosi-platform-5.26.11.29.zip SHA256   # Windows
sha256sum xiaosi-platform-5.26.11.29.zip                    # Linux / macOS
```

### 5.3 发布检查清单

1. 更新 [CHANGELOG.md](../CHANGELOG.md) 的版本说明（Release Notes）。
2. 确认仓库根目录包含最新 [sbom.cdx.json](../sbom.cdx.json)（CycloneDX SBOM）。
3. 运行全部检查与测试：`python -m compileall -q .` 与 `python -m unittest discover -s tests -v`。
4. 打标签并推送：`git tag v5.26.11.29 && git push origin v5.26.11.29`。
5. 在 GitCode Releases 页面创建发行版，上传压缩包、校验和、SBOM 与 Release Notes。
6. 使用 GPG 对归档文件签名并上传 `.asc` 签名文件：

```bash
gpg --armor --detach-sign xiaosi-platform-5.26.11.29.zip
```

### 5.4 持续集成

仓库内置 `.gitcode/workflows/ci.yml`，在 push 与 pull request 时自动执行 Python 语法检查与单元测试；打包前确保 CI 全部通过。

## 6. 常见问题

- **PowerShell 禁止运行脚本**：以管理员身份执行 `Set-ExecutionPolicy RemoteSigned`。
- **依赖安装缓慢**：可加 `-i https://pypi.tuna.tsinghua.edu.cn/simple` 使用镜像源。
- **Rust 编译缺少图标资源**：确认 `Rust架构/xiaosi_platform/assets/xiao-si.ico` 存在，且 Windows 已安装 MSVC 构建工具。
- **Linux 缺少 tkinter**：执行 `sudo apt install python3-tk`（Debian / Ubuntu）或 `sudo dnf install python3-tkinter`（Fedora / RHEL）。
