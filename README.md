# Elytra Launcher

Elytra 启动器的 GPUI 重写：Rust 2024 + GPUI Kit 1.1（官方 GPUI 0.3）。领域实现位于独立仓库 [`elytra-core`](https://github.com/ElytraLauncher/elytra-core)，本仓库负责 GPUI 外壳、页面与平台集成。

> 当前在 Windows 上验证渲染、IME、系统集成与性能；功能随迁移持续承接旧仓库实现。

## 功能

- **启动**：版本启动、启动进度与失败提示；微软 OAuth 与离线账号
- **下载**：原版游戏版本安装、社区资源搜索与下载（Modrinth / CurseForge 双源）
- **实例**：版本列表与设置、版本目录监听、局域网联机（EasyTier）
- **皮肤**：皮肤衣柜与逐像素皮肤绘制
- **任务中心**：下载 / 安装任务进度、暂停、取消与终态清理
- **工具箱**：指令生成、实体 NBT、give 物品、种子预览、世界预览、皮肤绘制
- **设置**：外观、下载、启动、JDK、联机、日志、更新检查、自动任务

## 技术栈

| 层 | 实现 |
|---|---|
| UI | GPUI Kit（`base` / `assets`）、自绘设计系统 `src/ui/ds` |
| 应用层 | `src/app`：页面状态、启动适配、安装任务桥接 |
| 领域层 | `elytra-core`（git tag 引用）：账号、下载、版本、Loader、任务、持久化、JDK、联机、地图、种子预览 |

领域层通过 `Cargo.toml` 的 git tag 引用，禁止 path 依赖；修改 core 需在其仓库提交、打 tag，再同步依赖 tag 与 `Cargo.lock`。

## 构建

### 前置依赖

- Rust stable（2024 edition），Windows 使用 **MSVC** 工具链
- `protoc`（`prost-wkt-types` 构建依赖）
- LLVM / clang-cl（`elytra-seedmap` 的 cubiomes），设置 `LIBCLANG_PATH`
- libclang、`7z`、`protoc`（EasyTier 构建依赖）
- Linux 另需 GPUI 系统依赖，完整列表见 [`.github/workflows/check.yml`](.github/workflows/check.yml)
- 可选：复制 [`.env.example`](.env.example) 为 `.env` 并填写 CurseForge API Key；留空仅禁用 CurseForge 来源

### 命令

```bash
cargo fmt                                       # 格式化；提交前零差异
cargo check                                     # 编译检查
cargo clippy --all-targets -- -D warnings       # lint，保持零警告
cargo test                                      # 单元测试
cargo run                                       # debug 运行
cargo build --release                           # 发布 / 性能测量
```

## 目录

| 路径 | 职责 |
|---|---|
| `src/main.rs` | 进程入口：host、i18n、单实例与窗口创建 |
| `src/app/` | 应用状态与功能模块；根状态在 `app/shell/` |
| `src/app/install/` | 领域任务桥接、版本 / 整合包 / Loader 安装 |
| `src/app/instance/` | 实例状态、详情、文件 / Mod、服务器、日志与升级 |
| `src/app/community/` | 社区状态、搜索、详情与下载编排 |
| `src/app/update/` | 启动器更新状态、检查与下载 |
| `src/app/online/` | 联机会话与节点探测 |
| `src/app/download/` | 下载页状态 |
| `src/ui/root.rs` | UI 根入口（`impl Render for Shell`） |
| `src/ui/` | 页面、组件、主题、动画与皮肤软渲染 |
| `src/ui/ds/` | 基于 `gpui_kit::base` 的设计系统原语 |
| `src/platform/` | 单实例、窗口激活、系统文件对话框 |
| `src/mc/` | Minecraft 纯逻辑与静态数据 |
| `locales/` | rust-i18n 文案（zh-CN / en-US） |
| `assets/` | 图标、皮肤样本与静态资源 |

## 平台与发布

- Windows：完整验证（渲染、IME、系统集成、性能）
- Linux：CI 在 `ubuntu-22.04` 构建（锁定 glibc 2.35 下限），产物为 tar.gz / deb / rpm / AppImage
- macOS：universal（arm64 + x86_64）dmg，ad-hoc 签名
- 发布由推 `v*` tag 触发，详见 [CONTRIBUTING.md](CONTRIBUTING.md#发布新版本)

## 贡献、安全与许可证

- 贡献指南：[CONTRIBUTING.md](CONTRIBUTING.md) · [English](CONTRIBUTING-en-US.md)
- 安全问题请走私密报告：[SECURITY.md](SECURITY.md)
- 许可证：[GPL-3.0-only](LICENSE)；版权与无担保声明见 [NOTICE](NOTICE)
- 第三方内容与数据声明见 [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md)
- 本项目与 Mojang Studios / Microsoft 无关联
