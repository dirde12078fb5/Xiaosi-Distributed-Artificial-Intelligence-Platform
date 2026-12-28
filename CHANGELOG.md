# 更新日志

本文件记录小思分布式人工智能平台的主要变更。格式参考 [Keep a Changelog](https://keepachangelog.com/zh-CN/1.1.0/)。

## [Unreleased]

### 新增

- NAS Python / Go 共同只读接口契约检查与本地运行器
- NAS API 顺序响应延迟基线工具及使用说明

### 修复

- README 许可证徽章与 MIT 许可文件保持一致
- README.OpenSource 与 SBOM 版本号同步到 v5.27.1.1

## [v5.27.1.1] - 2026-12-27

### 新增

- 社区健康文件：贡献指南、安全策略、行为准则、更新日志、维护者列表与生命周期声明
- GitCode Issue / Pull Request 模板与 CI 流水线（语法检查 + 单元测试）
- 构建与打包指南（docs/BUILD.md）、API 文档（docs/API.md）
- CycloneDX 软件物料清单（sbom.cdx.json）与 README.OpenSource 元数据
- 网络模块单元测试（NetworkLayer / VPNEngine）
- README 项目健康度动态徽章（绑定 OSS Compass 评估接口）与语言占比动态徽章

### 变更

- 优化 README 介绍文案与结构，精简重复内容、保留核心信息
- Python 依赖版本固定为 `==`，便于复现环境
- 为全部自有源码补充 SPDX 许可头与版权声明

### 修复

- 压缩启动横幅 xs-boot-banner.gif，修复 GitCode 页面无法显示的问题

## [v5.26.11.29] - 2026-11-27

### 新增

- 小思分布式人工智能平台桌面端：工具箱、多线程下载器、硬件检测、系统监控
- 网络管理 (WLAN)、视觉管理、服务管理模块
- 小思超级 PXE 与小思超级多版本 NAS（第一代 Go / 第二代 20 种语言）
- 人工智能应用及漏洞管理模块

## 版本说明

- 第五代 GEN 架构自 4.26.4.24 及后续版本启用，分层说明见 [GEN架构/README.md](./GEN架构/README.md)。
- 小思超级电脑管家于 2026 年 10 月发布。
- 更完整的功能对照与版本定位见 [README](./README.md#versions)。
