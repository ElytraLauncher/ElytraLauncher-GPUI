# 贡献指南

**简体中文** · [English](CONTRIBUTING-en-US.md)

感谢有兴趣参与 Elytra Launcher 的 GPUI 重写！提交代码前请先阅读本指南；架构分层与编码约定见 [AGENTS.md](AGENTS.md)。

## 开发环境

- **工具链**：Rust stable（2024 edition）；Windows 使用 **MSVC** 工具链
- **protoc**：`prost-wkt-types` 的构建依赖，需在 PATH 中
- **LLVM / clang-cl**：`elytra-seedmap` 的 cubiomes 在 Windows MSVC 下使用 clang-cl（上游含 VLA，cl.exe 不兼容）；从 `LIBCLANG_PATH`、`C:\Program Files\LLVM\bin` 或 PATH 查找
- **EasyTier 构建依赖**：libclang、`7z`、`protoc`（`kcp` feature 需要 libclang）
- **Linux 系统依赖**：GPUI 编译期需要 `libxkbcommon`、`libwayland`、`libx11-xcb`、`fontconfig`、`freetype`、`libzstd`、`libssl`、`libegl`、`libvulkan` 等，完整列表见 [`.github/workflows/check.yml`](.github/workflows/check.yml)
- **构建期可选配置**：复制 [`.env.example`](.env.example) 为 `.env`（已被 gitignore），按需填写 CurseForge API Key；留空不影响编译，仅 CurseForge 来源不可用。微软 OAuth Client ID 已内置公开常量，无需配置

## 常用命令

提交前请确保以下检查全部通过：

```bash
cargo fmt                                       # 改 Rust 后必跑；CI 用 --check
cargo check                                     # 编译检查
cargo clippy --all-targets -- -D warnings       # lint，保持零警告
cargo test                                      # 单元测试（CI 串行 --test-threads=1）
```

运行与发布构建：

```bash
cargo run                                       # debug 运行
cargo build --release                           # 性能测量必须用 release
```

CI（[`.github/workflows/ci.yml`](.github/workflows/ci.yml)）在 push / PR 到 `develop` 时复用 [`.github/workflows/check.yml`](.github/workflows/check.yml)：`cargo fmt --check`、依赖 tag 一致性，以及 Windows 全量 clippy + test、Linux clippy + test、macOS clippy。

## 领域层改动（elytra-core）

本仓库通过 `Cargo.toml` 的 **git tag** 引用 sibling 仓库 [`elytra-core`](https://github.com/ElytraLauncher/elytra-core)（`elytra-domain` / `elytra-map` / `elytra-online` / `elytra-seedmap`），禁止 path 依赖。

修改领域实现须在 `elytra-core` 仓库提交、打 tag，再同步本仓库的依赖 tag 与 `Cargo.lock`；四个 `elytra-*` 依赖的 tag 必须一致（CI 会校验）。领域层的 fmt / clippy / test 在 core 仓库 CI 跑。

## 分支与提交

- 集成分支为 `develop`；`feature/xxx` / `fix/xxx` 分支保持短生命周期，完成后向 `develop` 提 PR
- 提交信息遵循 [Conventional Commits](https://www.conventionalcommits.org/)，使用中文描述；内容较多时补充 body
- 改动尽量小而聚焦；较大的改动建议先开 Issue 讨论

## 开发注意

- **UI 文案**：统一走 `t!("key")`（rust-i18n），禁止裸中文；文案在 `locales/` 的 zh-CN / en-US 同步
- **平台隔离**：Win32 只能出现在 `cfg(windows)` 分支；macOS / Linux 不得用假实现冒充可用能力
- **异步/阻塞**：GPUI 主线程禁止阻塞式文件对话框、目录扫描与大目录删除；网络与重 IO 走领域 async
- **测试位置**：与实现同文件 `#[cfg(test)] mod tests`；不建单独 `tests.rs`
- **路径安全**：外部输入落盘前过 `safe_relative_path`；版本目录冲突统一 `_{n}`
- **依赖边界**：`gpui-kit` 只启用 `base` / `assets`；禁止 `gpui_kit::component`
- **安全问题**：请勿公开提交，报告方式见 [SECURITY.md](SECURITY.md)

## 发布新版本

发布由 [`.github/workflows/release.yml`](.github/workflows/release.yml) 在推送 `v*` tag 时自动完成：

1. 确认 `Cargo.toml` 的版本号与 tag 一致（`v1.0.0` ↔ `version = "1.0.0"`）
2. 推送 tag：`git tag v1.0.0 && git push origin v1.0.0`
3. 工作流依次执行：验证门（复用 check.yml）→ 创建草稿 Release → 三平台并行构建（Windows zip、Linux tar.gz / deb / rpm / AppImage、macOS universal dmg）→ 全部通过后把草稿转正；任一失败则停在草稿
4. `workflow_dispatch` 仅出 Actions artifacts，不创建 / 发布 Release

同版本重跑：`git tag -f v1.0.0 <新提交> && git push -f origin v1.0.0`。

构建期密钥（CurseForge API Key）走 GitHub Secrets `ELYTRA_CURSEFORGE_API_KEY`；缺失时发布工作流直接失败。
