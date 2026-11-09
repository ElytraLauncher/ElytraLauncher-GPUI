# Repository Guidelines

## Project Overview

elytra-gpui — Elytra 启动器的 GPUI 重写。当前处于探针/骨架阶段：验证 GPUI Kit 在 Windows 下的渲染、IME、系统集成与性能，逐步承接旧仓库 `Elytra` 的 Rust 领域层。

技术栈：Rust 2024 + GPUI Kit 0.9.0（gpui-pre 0.3.11）+ image。

## Commands

```bash
cargo fmt                                      # 格式化；提交前必须零差异
cargo check                                    # 编译检查
cargo clippy --all-targets -- -D warnings      # lint，保持零警告
cargo test                                     # 单元测试
cargo run                                      # 运行（debug）
cargo build --release                          # 性能测量必须用 release
```

## Conventions

- **格式化**：rustfmt 默认 4 空格、`max_width = 100`；改 Rust 后跑 `cargo fmt`
- **注释**：只写代码读不出来的约束（不变量、边界、平台差异、协议），不写回归叙事
- **UI 字符串**：统一 `t!("key")`（rust-i18n），禁止裸中文；文案在 `locales/`
- **视觉 token**：颜色/间距对齐旧仓库 `src/App.vue` 的 Grass 主题
- **探针代码**：标注“临时”，正式化前删除；`scripts/` 为临时辅助脚本
- **系统集成**：子进程无窗口（沿用旧仓库约定）；单实例互斥名固定
- **提交**：中文 Conventional Commits，内容多时补 body

## Layout

| 路径 | 职责 |
|---|---|
| `src/main.rs` | 窗口、Shell、导航与页面骨架 |
| `src/versions.rs` | 版本目录扫描与命名解析 |
| `src/system.rs` | 单实例互斥与已有窗口激活 |
| `src/skin.rs` | 皮肤软件光栅器（探针，暂未接入主界面） |
| `locales/` | rust-i18n 文案（zh-CN / en-US） |
| `assets/` | 皮肤样本等资源 |

## Migration Notes

- 领域层从旧仓库 `Elytra` 迁移，只保留 `commands/` 之外的模块
- 旧仓库的 `@i18n:key` 错误协议在迁移领域层时复用
- 皮肤光栅器对应旧仓库 `src/store/skin/skinRender.ts` 的软件 z-buffer 路径
