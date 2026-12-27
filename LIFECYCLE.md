# 项目生命周期声明

## 当前状态

**Active / 活跃维护中**

小思分布式人工智能平台当前处于活跃开发与维护阶段，main 分支持续接收功能更新、缺陷修复与安全补丁。

| 项目 | 说明 |
| --- | --- |
| 生命周期状态 | Active（活跃维护） |
| 主分支 | `main` |
| 最新发行版 | v5.26.11.29 |
| 发布日期 | 2026-11-27 |
| 维护者 | [dirde12078fb5](https://gitcode.com/dirde12078fb5)（见 [MAINTAINERS.md](./MAINTAINERS.md)） |
| 安全策略 | 见 [SECURITY.md](./SECURITY.md) |
| 变更记录 | 见 [CHANGELOG.md](./CHANGELOG.md) |

## 维护承诺

- **功能更新**：按版本节奏持续发布新功能与体验改进。
- **缺陷修复**：通过 Issue 跟踪问题，确认后在后续版本修复。
- **安全更新**：安全漏洞按 [SECURITY.md](./SECURITY.md) 流程私下报告，确认后 30 天内发布修复。
- **版本支持**：仅最新发行版与 `main` 分支接收安全更新，历史版本不再单独维护。

## 生命周期阶段定义

| 阶段 | 状态 | 说明 |
| --- | --- | --- |
| Active | 活跃维护 | 持续开发、修复与发布 |
| Maintenance | 维护模式 | 仅修复缺陷与安全问题，不新增功能 |
| Archived | 归档 | 停止更新，仅保留代码与文档 |

## 状态变更

若项目进入 Maintenance 或 Archived 阶段，会提前在本文件与 [README.md](./README.md) 中更新状态说明，并在 [CHANGELOG.md](./CHANGELOG.md) 中记录变更日期。

## 版本与支持周期

- 当前版本系列：5.26.x（GEN 第五代架构自 4.26.4.24 起启用）
- 支持平台：Windows 10 / 11（x64、ARM64）、macOS、Linux（Ubuntu、CentOS、Fedora、RHEL、Rocky Linux、AlmaLinux、openSUSE、Debian）
- 支持周期：最新发行版发布后，上一版本提供 6 个月过渡支持，之后进入 End of Life（EOL）
