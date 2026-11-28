# Repository Guidelines

## Project Overview

elytra-gpui — Elytra 启动器的 GPUI 重写。目标平台为 Windows、macOS、Linux；当前在 Windows 上验证渲染、IME、系统集成与性能，逐步承接旧仓库 `Elytra` 的 Rust 领域层。

技术栈：Rust 2024 + GPUI Kit（gpui-pre）+ image。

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
- **导入**：`crate::` 路径必须在模块顶部 `use`，禁止写进方法体或表达式内联
- **UI 字符串**：统一 `t!("key")`（rust-i18n），禁止裸中文；文案在 `locales/`
- **视觉 token**：颜色/间距对齐旧仓库 `src/App.vue` 的 Grass 主题
- **探针代码**：标注“临时”，正式化前删除；`scripts/` 为临时辅助脚本
- **系统集成**：子进程无窗口（沿用旧仓库约定）；单实例互斥名固定；Win32 只能出现在 `cfg(windows)` 分支，macOS/Linux 不得依赖假实现冒充可用能力
- **提交**：中文 Conventional Commits，内容多时补 body

## Layout

| 路径 | 职责 |
|---|---|
| `src/main.rs` | 入口、i18n、单实例、窗口与 GPUI 根节点 |
| `src/app/` | GPUI 应用状态、Settings、安装/启动适配、账号与页面状态 |
| `src/platform/` | 原生系统集成：单实例、窗口激活、系统文件对话框 |
| `src/tools/` | 工具箱纯逻辑与静态数据（指令、NBT、MOTD 等，无 domain 对应） |
| `src/ui/` | 页面、组件、主题、平移/过渡与皮肤软渲染 |
| `locales/` | rust-i18n 文案（zh-CN / en-US） |
| `assets/` | 皮肤样本等资源 |
| `elytra-domain` | Git 依赖的领域层：账号、下载、版本、Loader、任务、持久化 |

## Migration Notes

- 领域逻辑统一走 `elytra-domain`，本地不再保留 `src/core` 副本或转发模块
- GPUI 专属能力放在 `src/app` / `src/ui` / `src/platform`，不反向污染领域层
- 旧仓库的 `@i18n:key` 错误协议沿用 `elytra-domain::error::CoreError`
- 皮肤光栅器对应旧仓库 `src/store/skin/skinRender.ts` 的软件 z-buffer 路径
