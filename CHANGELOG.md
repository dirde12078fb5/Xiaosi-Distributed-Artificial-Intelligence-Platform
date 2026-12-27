# 更新日志

本文件记录小思分布式人工智能平台的主要变更。格式参考 [Keep a Changelog](https://keepachangelog.com/zh-CN/1.1.0/)。

## [未发布]

### 文档

- 新增贡献指南、安全策略、行为准则与更新日志
- 新增 GitCode Issue / Pull Request 模板与 CI 流水线
- 固定 Python 依赖版本，便于复现环境
- 新增构建与打包指南（docs/BUILD.md）、API 文档（docs/API.md）、维护者列表（MAINTAINERS.md）与生命周期声明（LIFECYCLE.md）
- 新增 CycloneDX 软件物料清单（sbom.cdx.json）与 README.OpenSource 元数据
- 为主要源码文件补充 SPDX 许可头与版权声明
- 新增网络模块单元测试，完善测试覆盖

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
