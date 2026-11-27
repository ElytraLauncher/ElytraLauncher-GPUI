use std::path::Path;

/// 构建期读取 `.env` 的可选配置；只把已知变量注入 rustc，避免整份环境进入二进制。
fn inject_build_env() {
    println!("cargo:rerun-if-changed=.env");
    println!("cargo:rerun-if-env-changed=ELYTRA_CURSEFORGE_API_KEY");

    let value = std::env::var("ELYTRA_CURSEFORGE_API_KEY")
        .ok()
        .filter(|value| !value.trim().is_empty())
        .or_else(|| dotenv_value("ELYTRA_CURSEFORGE_API_KEY"));
    if let Some(value) = value {
        println!("cargo:rustc-env=ELYTRA_CURSEFORGE_API_KEY={value}");
    }
}

fn dotenv_value(name: &str) -> Option<String> {
    let path = Path::new(".env");
    let content = std::fs::read_to_string(path).ok()?;
    content.lines().find_map(|line| {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            return None;
        }
        let line = line.strip_prefix("export ").unwrap_or(line);
        let (key, value) = line.split_once('=')?;
        if key.trim() != name {
            return None;
        }
        let value = value.trim();
        let value = value
            .strip_prefix('"')
            .and_then(|value| value.strip_suffix('"'))
            .or_else(|| {
                value
                    .strip_prefix('\'')
                    .and_then(|value| value.strip_suffix('\''))
            })
            .unwrap_or(value);
        let value = value.trim();
        (!value.is_empty()).then(|| value.to_string())
    })
}

fn main() {
    inject_build_env();

    #[cfg(windows)]
    {
        // 任务栏/资源管理器图标来自 exe 资源；WindowOptions.icon 在 Windows 上不生效。
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/icon.ico");
        res.set("ProductName", "Elytra");
        res.set("FileDescription", "Elytra Launcher");
        if let Err(error) = res.compile() {
            println!("cargo:warning=failed to embed windows resources: {error}");
        }
    }
}
