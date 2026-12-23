# Repository Guidelines

## Project Overview

elytra-gpui — Elytra 启动器的 GPUI 重写。目标平台为 Windows、macOS、Linux；当前在 Windows 上验证渲染、IME、系统集成与性能，逐步承接旧仓库 `Elytra` 的 Rust 领域层。

技术栈：Rust 2024 + GPUI Kit 1.1（官方 GPUI 0.3）+ image。只启用 `gpui-kit` 的 `assets` / `gpui-pre` / `x11`（`base` 随门面提供），不引入 `gpui-component` 预制视觉层。

领域实现不在本仓库，而在 sibling `elytra-core` Cargo workspace：

- `elytra-domain`：账号、配置、下载器、游戏/版本/Loader、任务、持久化、JDK、启动、工具下载
- `elytra-map` / `elytra-seedmap` / `elytra-online`：地图、种子预览、联机
- 本仓库通过 `Cargo.toml` 的 git tag 引用，禁止 path 依赖 sibling；改 core 必须先在其仓库提交、打 tag，再同步本仓库依赖 tag 与 `Cargo.lock`

GPUI 专属能力只放 `src/app` / `src/ui` / `src/platform`，不反向污染领域层。

## Architecture & Data Flow

```
GPUI Shell（src/app/shell 根状态）
  ├─ 页面状态 / Settings / 账号 / 启动适配
  ├─ install/task_bridge：领域 TaskManager 事件 → 任务中心 UI
  └─ src/ui（根入口 src/ui/root.rs）：页面、组件、主题、动画、皮肤软渲染
        │
        ▼
elytra-domain：下载 / 版本 / Loader / 整合包 / 任务 / 持久化
```

- **任务桥接**：领域任务在后台线程执行，GPUI 通过 `EventSink` 接收事件并轮询 `DomainTaskUi`（约 200ms）更新任务卡；不要从任务线程直接操作 UI。
- **任务目标**：`TaskTarget` 记录任务提交时已存在的版本目录；失败、取消、暂停后放弃只清理任务新建的目录，任务前已有实例一律保留。
- **整合包命名**：目录名由领域 `inspect_pack` / `assemble_plan` 决定；商业包名优先，冲突统一 `_1`、`_2`。本地导入先匹配同源/同名/同 MC+loader 实例，再由用户选择更新或新建；不要在 GPUI 里另写一套命名逻辑。
- **配置联动**：提交下载/安装任务前调用 `download::sync(&self.game_dir)`，把当前游戏目录同步给领域层。
- **锁**：领域层统一 `parking_lot`，锁序 inner→progress；大目录删除/rename 必须后台执行，禁止在任务线程或 UI 线程同步 `remove_dir_all`。
- **错误协议**：`CoreError` 的 `Display` 保持 `@i18n:key` 协议；UI 统一走 `format_error_text` / `t!`。
- **子进程无窗口**：沿用旧仓库铁律，所有 Windows spawn 必须经 `util::process::NoWindow`，不得覆盖 `creation_flags`。

## Commands

```bash
cargo fmt                                      # 格式化；提交前必须零差异
cargo check                                    # 编译检查
cargo clippy --all-targets -- -D warnings      # lint，保持零警告
cargo test                                     # 单元测试（含裸中文门禁）
cargo run                                      # 运行（debug）
cargo build --release                          # 性能测量必须用 release
```

core 改动在 `elytra-core` 仓库执行：

```bash
cargo fmt --all --check
cargo clippy --workspace -- -D warnings
cargo test --workspace --lib -- --test-threads=1
cargo test -p elytra-domain --test tool_download
cargo test -p elytra-dto --test shape
```

## Conventions

### Rust

- **格式化**：rustfmt 默认 4 空格、`max_width = 100`；改 Rust 后跑 `cargo fmt`
- **注释**：只写代码读不出来的约束（不变量、边界、平台差异、协议、必须同步的位置），不写回归叙事；单条 ≤3 行，模块头 ≤6 行
- **导入**：`crate::` 路径必须在模块顶部 `use`，禁止写进方法体或表达式内联；分组 `std` → 外部 crate → `crate::`，组内字母序
- **模块组织**：`mod.rs` 只允许子模块声明 / `pub use` / 模块文档 / `#[cfg(test)]`，实现放同级命名文件
- **参数收敛**：超过 7 个参数抽上下文结构体，禁止 `#[allow(clippy::too_many_arguments)]`
- **异步/阻塞**：网络与重 IO 走领域 async；GPUI 主线程禁止阻塞式文件对话框、目录扫描、大目录删除
- **路径安全**：外部输入落盘前过 `safe_relative_path`；版本目录冲突统一 `_{n}`，优先用领域 `resolve_version_dir` / `unique_child_dir`
- **serde_json**：探测字段用 `get`/`get_mut`，禁止用索引读取（会给老 JSON 插入 `null`）；只有赋值才用索引
- **零字节对象**：sha1 等于 `SHA1_EMPTY` 时 200 空响应按 0 字节文件处理并通过校验；未声明空响应仍判失败
- **进度口径**：同步单步任务 `steps[0].progress` 与总进度，避免总 99%、步骤 0%
- **平台隔离**：Win32 只能出现在 `cfg(windows)` 分支；macOS/Linux 不得依赖假实现冒充可用能力
- **错误消息**：`CoreError` 首行中文短文案 + `\n` + 技术细节；用户可见文案走 `@i18n` key
- **探针代码**：标注“临时”，正式化前删除；`scripts/` 为临时辅助脚本

### UI / GPUI

- **UI 字符串**：统一 `t!("key")`（rust-i18n），禁止裸中文；文案在 `locales/` 的 zh-CN / en-US 同步
- **依赖边界**：`gpui-kit` 只启用 `assets` / `gpui-pre` / `x11`（`base` 随门面提供）；禁止 `gpui_kit::component`。控件外观统一在 `src/ui/ds` 组合 Base 行为
- **视觉 token**：颜色/间距对齐旧仓库 `src/App.vue` 的 Grass 主题；组件样式优先复用 `theme`
- **状态**：Shell 字段为单一事实源；页面直接读 `Shell`，不要新增全局可变单例
- **对话框**：
  - 遮罩必须 `.occlude()` 并拦截鼠标按下/滚动冒泡，避免点到下层页面
  - 打开/关闭动画的 `with_animation` 不要直接包在 `deferred` 根节点上；动画层放 `deferred` 内部的遮罩/卡片上
  - 关闭先置 closing 状态并等动画结束再移除；选择框在收起后再提交动作
  - Escape、点击遮罩、取消按钮走同一条关闭路径
- **动画 ID**：同一元素需要重新播放时把应用状态（generation / open 状态）纳入动画 ID；不要每帧变化，也不要永久复用已完成的一次性 ID
- **文件对话框**：统一异步 `prompt_for_paths`，避免阻塞 GPUI 主线程
- **任务中心**：新任务必须挂 `TaskTarget`，保证任务完成前禁止启动对应实例；取消/失败/暂停放弃复用统一清理逻辑

### 提交

- 中文 Conventional Commits；内容多时补 body
- 提交前跑 `cargo fmt`、`cargo clippy --all-targets -- -D warnings`、`cargo test`

## Layout

| 路径 | 职责 |
|---|---|
| `src/main.rs` | 进程入口：host、日志、i18n、单实例与窗口创建 |
| `src/assets.rs` | 编译期嵌入的应用资源 |
| `src/app/` | 应用状态与行为模块；`mod.rs` 只做索引与 re-export，`Shell` 按功能组合子状态 |
| `src/app/shell/` | `Shell` 根状态、初始化（`boot/`）、导航、浮层、对话框 |
| `src/app/install/` | 领域任务桥接、任务状态/作用域、版本/整合包/Loader 安装 |
| `src/app/instance/` | 实例状态、详情、文件/Mod、服务器、日志、启动参数、自动任务、升级 |
| `src/app/community/` | 社区状态、分类搜索、详情与下载编排 |
| `src/app/update/` | 启动器更新状态、检查与下载 |
| `src/app/online/` | 联机会话与节点探测 |
| `src/app/download/` | 下载页状态 |
| `src/app/model/` | 版本、资源、JDK 等轻量页面模型 |
| `src/app/settings/` | 设置持久化、配置默认值、自动任务转换、目录管理与下载配置 |
| `src/app/launch/` | 启动状态、参数、进程事件、内存范围与失败提示 |
| `src/ui/root.rs` | UI 根入口：`impl Render for Shell` 与顶层对话框挂载 |
| `src/ui/` | 页面、组件、主题、动画与皮肤软渲染 |
| `src/ui/ds/` | 基于 `gpui_kit::base` 的设计系统原语与外观 |
| `src/ui/components/dialog.rs` | 通用模态对话框（遮罩、动画、按钮） |
| `src/platform/` | 原生系统集成：单实例、窗口激活、系统文件对话框 |
| `src/mc/` | Minecraft 纯逻辑与静态数据（指令、NBT、MOTD 等，无 domain 对应） |
| `locales/` | rust-i18n 文案（zh-CN / en-US） |
| `assets/` | 皮肤样本等资源 |
| `elytra-domain` / `elytra-map` / `elytra-seedmap` / `elytra-online` | Git tag 引用的领域层 |

## Testing & QA

- **禁止硬编码绝对路径**：测试不得用 `C:\...`、`/home/...`、盘符、用户名定位夹具；夹具一律 `tempfile::tempdir()` / `std::env::temp_dir()`，外部夹具用 `std::env::var_os` 门控，缺失时跳过
- **平台差异用编译期开关**：`cfg!(target_os = ...)` / `#[cfg(target_os = ...)]`；测试数据跟随当前平台，不硬编码 Windows 形态
- **网络测试**：真实外网用例必须 `#[ignore]` 或环境变量门控，CI 不依赖外网稳定性
- **测试位置**：与实现同文件 `#[cfg(test)] mod tests`，不建单独 `tests.rs`；共用辅助放被测模块的 `#[cfg(test)] pub(super)` 区
- **断言风格**：`assert_eq!` 精确值为主要；行为不变量用 `assert!` + 中文 message
- **core CI**：Linux job 跑 `cargo fmt --check` + `cargo clippy --workspace -- -D warnings` + `cargo test --workspace --lib -- --test-threads=1`；并行测试会因共享配置与网络抖动偶发失败
- **clippy 红线**：本仓库 `--all-targets`，core `--workspace`，零警告
- **发布/性能**：性能测量必须 `cargo build --release`；debug 只用于功能验证

## Runtime / Tooling

- **Rust 2024 + Windows MSVC**；`elytra-seedmap` 的 cubiomes 在 Windows MSVC 下使用 clang-cl（上游含 VLA，cl.exe 不兼容），从 `LIBCLANG_PATH` / `C:\Program Files\LLVM\bin` / PATH 查找
- **EasyTier 构建依赖**：libclang、`7z`、`protoc`；`kcp` feature 需要 libclang
- **全局单实例**：互斥名固定，不得随意修改；第二实例只负责激活已有窗口
- **窗口状态**：尺寸/位置/最大化经 `src/platform/window_state` 持久化；窗口标题固定 `Elytra`
- **敏感信息**：token/client secret 不硬编码、不打印日志、不提交 git

## Migration Notes

- 领域逻辑统一走 `elytra-domain`，本地不再保留 `src/core` 副本或转发模块
- 旧仓库的 `@i18n:key` 错误协议沿用 `elytra-domain::error::CoreError`
- 皮肤光栅器对应旧仓库 `src/store/skin/skinRender.ts` 的软件 z-buffer 路径
- 整合包命名/更新选择由领域层负责；GPUI 只做导入前检查、选择框和任务桥接
- Fabric/Quilt + OptiFine 依赖 OptiFabric 桥接，上游维护缓慢；UI 标注“不推荐”，优先 Sodium + Iris 或 Forge + OptiFine
- 地图调色数据由客户端素材派生，仅本地着色用；公开分发前确认许可并保留来源
- 种子预览只覆盖正式版参数族；快照/基岩版禁用，结构为候选结果
