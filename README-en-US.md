# Elytra Launcher

The GPUI rewrite of Elytra Launcher: Rust 2024 + GPUI Kit 1.1 (official GPUI 0.3). Domain implementations live in the separate [`elytra-core`](https://github.com/ElytraLauncher/elytra-core) repository; this repository owns the GPUI shell, pages, and platform integration.

> Rendering, IME, system integration, and performance are currently verified on Windows; features are migrated from the previous repository incrementally.

## Features

- **Launch**: version launch, progress and failure reporting; Microsoft OAuth and offline accounts
- **Download**: vanilla game installation, community resource search and download (Modrinth / CurseForge)
- **Instances**: version list and settings, version-directory watching, LAN play (EasyTier)
- **Skins**: skin wardrobe and pixel-level skin painter
- **Task center**: download / install progress, pause, cancel, and terminal cleanup
- **Tools**: command generator, entity NBT, give items, seed preview, world preview, skin painter
- **Settings**: appearance, download, launch, JDK, online, logs, update check, auto tasks

## Tech stack

| Layer | Implementation |
|---|---|
| UI | GPUI Kit (`base` / `assets`), in-house design system under `src/ui/ds` |
| App | `src/app`: page state, launch adaptation, install task bridge |
| Domain | `elytra-core` (referenced by git tag): accounts, downloads, versions, loaders, tasks, persistence, JDK, online, maps, seed preview |

The domain layer is referenced through git tags in `Cargo.toml`; path dependencies are forbidden. Core changes must be committed and tagged in its own repository, then the dependency tag and `Cargo.lock` are synced here.

## Building

### Prerequisites

- Rust stable (2024 edition); use the **MSVC** toolchain on Windows
- `protoc` (build dependency of `prost-wkt-types`)
- LLVM / clang-cl (cubiomes in `elytra-seedmap`); set `LIBCLANG_PATH`
- libclang, `7z`, `protoc` (EasyTier build dependencies)
- Linux additionally needs GPUI system packages; see [`.github/workflows/check.yml`](.github/workflows/check.yml) for the full list
- Optional: copy [`.env.example`](.env.example) to `.env` and fill in the CurseForge API key; an empty value only disables the CurseForge source

### Commands

```bash
cargo fmt                                       # formatting; zero diff before committing
cargo check                                     # compile check
cargo clippy --all-targets -- -D warnings       # keep zero warnings
cargo test                                      # unit tests
cargo run                                       # debug run
cargo build --release                           # release / performance measurement
```

## Layout

| Path | Responsibility |
|---|---|
| `src/main.rs` | Process entry: host, i18n, single instance and window creation |
| `src/app/` | App state and feature modules; root state lives in `app/shell/` |
| `src/app/install/` | Domain task bridge, version / modpack / loader installs |
| `src/app/instance/` | Instance state, details, files / mods, server, logs and upgrades |
| `src/app/community/` | Community state, search, details and download orchestration |
| `src/app/update/` | Launcher update state, checks and downloads |
| `src/app/online/` | Online sessions and node probing |
| `src/app/download/` | Download page state |
| `src/ui/root.rs` | UI root entry (`impl Render for Shell`) |
| `src/ui/` | Pages, components, theme, animations and software skin rendering |
| `src/ui/ds/` | Design-system primitives on top of `gpui_kit::base` |
| `src/platform/` | Single instance, window activation, system file dialogs |
| `src/mc/` | Minecraft pure logic and static data |
| `locales/` | rust-i18n strings (zh-CN / en-US) |
| `assets/` | Icons, skin samples and static resources |

## Platforms and releases

- Windows: fully verified (rendering, IME, system integration, performance)
- Linux: built on `ubuntu-22.04` (glibc 2.35 floor); artifacts are tar.gz / deb / rpm / AppImage
- macOS: universal (arm64 + x86_64) dmg with ad-hoc signing
- Releases are triggered by pushing a `v*` tag; see [CONTRIBUTING-en-US.md](CONTRIBUTING-en-US.md#releasing)

## Contributing, security and license

- Contributing: [CONTRIBUTING-en-US.md](CONTRIBUTING-en-US.md) · [简体中文](CONTRIBUTING.md)
- Report security issues privately: [SECURITY.md](SECURITY.md)
- License: [GPL-3.0-only](LICENSE); copyright and warranty notice in [NOTICE](NOTICE)
- Third-party content and data: [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md)
- This project is not affiliated with Mojang Studios or Microsoft
