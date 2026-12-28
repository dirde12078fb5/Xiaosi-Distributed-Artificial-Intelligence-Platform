# 贡献指南

感谢你愿意为小思分布式人工智能平台做出贡献！无论是报告问题、提出建议、改进文档还是提交代码，都欢迎参与。

## 行为准则

参与本项目即表示你同意遵守 [行为准则](./CODE_OF_CONDUCT.md)。

## 报告问题

- 提交 Issue 前请先搜索是否已有相同问题。
- 使用仓库提供的 Issue 模板（Bug 反馈 / 功能建议），并尽量填写完整信息。
- 安全问题请勿公开提交 Issue，请按 [安全策略](./SECURITY.md) 私下报告。

## 提交代码

1. Fork 本仓库并克隆到本地。
2. 从 `main` 创建分支，例如 `fix/issue-123` 或 `feat/download-resume`。
3. 完成修改后本地验证：
   - Python 代码至少通过语法检查：`python -m compileall -q .`
   - 运行基础测试：`python -m unittest discover -s tests -v`
   - 运行 NAS Python / Go 共同接口检查（需要 Go 1.24）：`python tools/run_nas_contract_ci.py`
4. 提交时使用清晰的中文提交信息，说明改了什么、为什么改，例如 `README: 调整徽章排版`。
5. 发起 Pull Request 时关联对应 Issue，并填写 PR 模板中的检查项。

## 开发环境

- Python 3.14 与 pip；依赖见根目录三份 `requirements*.txt`。
- 一键安装与启动脚本位于 `快速搭建/`，详见 [README](./README.md#setup)。
- Rust 架构版位于 `Rust架构/xiaosi_platform/`，说明见 [Rust 架构说明](./Rust架构/README.md)。
- GEN 架构底座位于 `GEN架构/`，说明见 [GEN 架构说明](./GEN架构/README.md)。

## 编码约定

- 界面相关代码使用 `tkinter`，耗时任务（硬件检测、下载、扫描等）放到后台线程，避免阻塞主窗口。
- 新增第三方依赖时同步更新对应的 `requirements*.txt`，并固定到明确版本。
- 不要提交运行时生成的日志、缓存与构建产物（参考 `.gitignore`）。
- 第三方工具目录（如 `SecureCRT汉化版/`）请勿修改其版权声明。

## 许可证

提交的贡献默认以 [MIT 许可证](./LICENSE) 授权。第三方目录内容版权归原作者所有，不参与本项目分发。
