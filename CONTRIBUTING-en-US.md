# Contributing

**English** · [简体中文](CONTRIBUTING.md)

Thanks for your interest in the GPUI rewrite of Elytra Launcher! Read this guide before submitting code. Architecture layering and coding conventions are in [AGENTS.md](AGENTS.md).

## Development environment

- **Toolchain**: Rust stable (2024 edition); use the **MSVC** toolchain on Windows
- **protoc**: build dependency of `prost-wkt-types`; must be on PATH
- **LLVM / clang-cl**: `elytra-seedmap`'s cubiomes uses clang-cl on Windows MSVC (upstream uses VLAs, incompatible with cl.exe); looked up from `LIBCLANG_PATH`, `C:\Program Files\LLVM\bin`, or PATH
- **EasyTier build dependencies**: libclang, `7z`, `protoc` (the `kcp` feature needs libclang)
- **Linux system packages**: GPUI needs `libxkbcommon`, `libwayland`, `libx11-xcb`, fontconfig, freetype, `libzstd`, `libssl`, `libegl`, `libvulkan` and friends; see [`.github/workflows/check.yml`](.github/workflows/check.yml) for the full list
- **Optional build-time config**: copy [`.env.example`](.env.example) to `.env` (gitignored) and fill in the CurseForge API key as needed; leaving it empty does not affect compilation, only the CurseForge source is disabled. The Microsoft OAuth client ID is a built-in public constant and needs no configuration

## Common commands

Before submitting, make sure the following checks pass:

```bash
cargo fmt                                       # required after Rust changes; CI checks with --check
cargo check                                     # compile check
cargo clippy --all-targets -- -D warnings       # keep zero warnings
cargo test                                      # unit tests (CI runs serially with --test-threads=1)
```

Run and release builds:

```bash
cargo run                                       # debug run
cargo build --release                           # performance measurement must use release
```

CI ([`.github/workflows/ci.yml`](.github/workflows/ci.yml)) reuses [`.github/workflows/check.yml`](.github/workflows/check.yml) on pushes / PRs to `develop`: `cargo fmt --check`, dependency tag consistency, plus Windows clippy + test, Linux clippy + test, and macOS clippy.

## Domain layer changes (elytra-core)

This repository references the sibling [`elytra-core`](https://github.com/ElytraLauncher/elytra-core) repository through **git tags** in `Cargo.toml` (`elytra-domain` / `elytra-map` / `elytra-online` / `elytra-seedmap`); path dependencies are forbidden.

Domain changes must be committed and tagged in the `elytra-core` repository first, then the dependency tag and `Cargo.lock` are synced here. All four `elytra-*` dependencies must use the same tag (CI enforces this). The domain layer's fmt / clippy / test run in the core repository's CI.

## Branches and commits

- `develop` is the integration branch; keep `feature/xxx` / `fix/xxx` branches short-lived and open PRs against `develop`
- Commit messages follow [Conventional Commits](https://www.conventionalcommits.org/), written in Chinese; add a body for larger changes
- Keep changes small and focused; open an issue to discuss larger changes first

## Development notes

- **UI strings**: always use `t!("key")` (rust-i18n); raw Chinese literals are forbidden. Keep `locales/` zh-CN / en-US in sync
- **Platform isolation**: Win32 code belongs in `cfg(windows)` branches only; macOS / Linux must not fake capabilities they do not have
- **Async / blocking**: never block the GPUI main thread with file dialogs, directory scans, or large deletions; network and heavy IO go through the domain's async APIs
- **Test location**: tests live in the same file as the implementation (`#[cfg(test)] mod tests`), not in a separate `tests.rs`
- **Path safety**: run external input through `safe_relative_path` before writing to disk; version-directory conflicts use the `_{n}` suffix
- **Dependency boundary**: `gpui-kit` enables `base` / `assets` only; `gpui_kit::component` is forbidden
- **Security issues**: do not open a public issue; see [SECURITY.md](SECURITY.md)

## Releasing

Releases are automated by [`.github/workflows/release.yml`](.github/workflows/release.yml) when a `v*` tag is pushed:

1. Make sure the `Cargo.toml` version matches the tag (`v1.0.0` ↔ `version = "1.0.0"`)
2. Push the tag: `git tag v1.0.0 && git push origin v1.0.0`
3. The workflow runs the verification gate (reusing check.yml) → creates a draft release → builds all three platforms in parallel (Windows zip, Linux tar.gz / deb / rpm / AppImage, macOS universal dmg) → publishes the draft only if everything passes; any failure leaves it in draft
4. `workflow_dispatch` only produces Actions artifacts and never creates / publishes a release

To rerun the same version: `git tag -f v1.0.0 <new-commit> && git push -f origin v1.0.0`.

The build-time key (CurseForge API key) comes from the GitHub Secret `ELYTRA_CURSEFORGE_API_KEY`; the release workflow fails without it.
