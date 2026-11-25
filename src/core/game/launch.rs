#![allow(dead_code)]
//! 启动链路：版本 JSON 解析、继承合并、命令行构建。

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use rust_i18n::t;
use serde::Deserialize;

#[derive(Debug, Clone, Deserialize, Default)]
pub struct VersionJson {
    pub id: String,
    #[serde(rename = "inheritsFrom")]
    pub inherits_from: Option<String>,
    #[serde(rename = "mainClass")]
    pub main_class: Option<String>,
    #[serde(rename = "assetIndex")]
    pub asset_index: Option<AssetIndex>,
    pub assets: Option<String>,
    pub libraries: Option<Vec<Library>>,
    pub arguments: Option<Arguments>,
    #[serde(rename = "minecraftArguments")]
    pub minecraft_arguments: Option<String>,
    #[serde(rename = "javaVersion")]
    pub java_version: Option<JavaVersion>,
    #[serde(rename = "type")]
    pub version_type: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct AssetIndex {
    pub id: String,
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct JavaVersion {
    #[serde(rename = "majorVersion")]
    pub major_version: Option<u32>,
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct Library {
    pub name: String,
    pub downloads: Option<Downloads>,
    pub rules: Option<Vec<Rule>>,
    pub natives: Option<HashMap<String, String>>,
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct Downloads {
    pub artifact: Option<Artifact>,
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct Artifact {
    pub path: Option<String>,
    pub url: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct Arguments {
    pub game: Option<Vec<serde_json::Value>>,
    pub jvm: Option<Vec<serde_json::Value>>,
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct Rule {
    pub action: String,
    pub os: Option<OsRule>,
    pub features: Option<HashMap<String, bool>>,
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct OsRule {
    pub name: Option<String>,
    pub arch: Option<String>,
}

#[derive(Debug, Clone, Default)]
pub struct MergedVersion {
    pub id: String,
    pub main_class: String,
    pub asset_index: String,
    pub libraries: Vec<Library>,
    pub jvm_args: Vec<serde_json::Value>,
    pub game_args: Vec<serde_json::Value>,
    pub minecraft_arguments: Option<String>,
    pub java_major: Option<u32>,
    pub version_type: Option<String>,
    pub jar_id: String,
}

fn version_dir(game_dir: &Path, id: &str) -> PathBuf {
    game_dir.join("versions").join(id)
}

fn read_version_json(game_dir: &Path, id: &str) -> Result<VersionJson, String> {
    let dir = version_dir(game_dir, id);
    // 目录内 json 文件名可能 ≠ 目录名：扫描兜底
    let mut candidates = vec![dir.join(format!("{id}.json"))];
    if let Ok(entries) = std::fs::read_dir(&dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|ext| ext.to_str()) == Some("json") {
                candidates.push(path);
            }
        }
    }
    for path in candidates {
        if let Ok(text) = std::fs::read_to_string(&path)
            && let Ok(json) = serde_json::from_str::<VersionJson>(&text)
        {
            let mut json = json;
            if json.id.is_empty() {
                json.id = id.to_string();
            }
            return Ok(json);
        }
    }
    Err(t!("errors.launch.readVersion", id = id.to_string()).to_string())
}

fn os_name() -> &'static str {
    if cfg!(target_os = "windows") {
        "windows"
    } else if cfg!(target_os = "macos") {
        "osx"
    } else {
        "linux"
    }
}

fn arch_name() -> &'static str {
    if cfg!(target_arch = "x86_64") {
        "x86_64"
    } else if cfg!(target_arch = "aarch64") {
        "arm64"
    } else {
        "x86"
    }
}

/// rules 是否允许（默认允许；features 全视为 false）。
pub fn rules_allow(rules: &[Rule]) -> bool {
    if rules.is_empty() {
        return true;
    }
    let mut allowed = false;
    for rule in rules {
        let applies = rule
            .os
            .as_ref()
            .map(|os| {
                os.name
                    .as_deref()
                    .map(|name| name == os_name())
                    .unwrap_or(true)
                    && os
                        .arch
                        .as_deref()
                        .map(|arch| arch == arch_name())
                        .unwrap_or(true)
            })
            .unwrap_or(true)
            && rule
                .features
                .as_ref()
                .map(|features| features.values().all(|value| !*value))
                .unwrap_or(true);
        if applies {
            allowed = rule.action == "allow";
        }
    }
    allowed
}

/// 递归合并 inheritsFrom（父在前，子覆盖）。
pub fn resolve_version(game_dir: &Path, id: &str) -> Result<MergedVersion, String> {
    let mut chain = Vec::new();
    let mut current = id.to_string();
    for _ in 0..8 {
        let json = read_version_json(game_dir, &current)?;
        let parent = json.inherits_from.clone();
        chain.push(json);
        match parent {
            Some(parent) => current = parent,
            None => break,
        }
    }
    let mut merged = MergedVersion {
        id: id.to_string(),
        jar_id: id.to_string(),
        ..Default::default()
    };
    let mut libraries: Vec<Library> = Vec::new();
    let mut jvm_args: Vec<serde_json::Value> = Vec::new();
    let mut game_args: Vec<serde_json::Value> = Vec::new();
    for json in chain.iter().rev() {
        if let Some(main_class) = &json.main_class {
            merged.main_class = main_class.clone();
        }
        if let Some(asset_index) = &json.asset_index {
            merged.asset_index = asset_index.id.clone();
        }
        if let Some(java) = &json.java_version
            && let Some(major) = java.major_version
        {
            merged.java_major = Some(major);
        }
        if json.version_type.is_some() {
            merged.version_type = json.version_type.clone();
        }
        if let Some(args) = &json.arguments {
            if let Some(jvm) = &args.jvm {
                jvm_args.extend(jvm.clone());
            }
            if let Some(game) = &args.game {
                game_args.extend(game.clone());
            }
        }
        if let Some(minecraft_args) = &json.minecraft_arguments {
            merged.minecraft_arguments = Some(minecraft_args.clone());
        }
        if let Some(libs) = &json.libraries {
            for lib in libs {
                // 同名库由子版本覆盖
                libraries.retain(|existing| existing.name != lib.name);
                libraries.push(lib.clone());
            }
        }
    }
    merged.libraries = libraries;
    merged.jvm_args = jvm_args;
    merged.game_args = game_args;
    if merged.jar_id.is_empty() {
        merged.jar_id = id.to_string();
    }
    Ok(merged)
}

/// 版本 jar 路径（目录内文件名可能 ≠ 目录名）。
pub fn version_jar(game_dir: &Path, id: &str) -> Option<PathBuf> {
    let dir = version_dir(game_dir, id);
    let candidates = [
        dir.join(format!("{id}.jar")),
        dir.join(format!("{}.jar", dir.file_name()?.to_string_lossy())),
    ];
    for path in candidates {
        if path.is_file() {
            return Some(path);
        }
    }
    if let Ok(entries) = std::fs::read_dir(&dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|ext| ext.to_str()) == Some("jar") {
                return Some(path);
            }
        }
    }
    None
}

/// 支持库 classpath 条目（跳过 rules 不匹配与缺失文件）。
pub fn library_classpath(game_dir: &Path, libraries: &[Library]) -> Vec<PathBuf> {
    let libraries_dir = game_dir.join("libraries");
    let mut paths = Vec::new();
    for library in libraries {
        if let Some(rules) = &library.rules
            && !rules_allow(rules)
        {
            continue;
        }
        let Some(downloads) = &library.downloads else {
            continue;
        };
        let Some(artifact) = &downloads.artifact else {
            continue;
        };
        let Some(path) = &artifact.path else {
            continue;
        };
        let full = libraries_dir.join(path);
        if full.is_file() {
            paths.push(full);
        }
    }
    paths
}

fn substitute(template: &str, values: &HashMap<&str, String>) -> String {
    let mut out = template.to_string();
    for (key, value) in values {
        out = out.replace(&format!("${{{key}}}"), value);
    }
    out
}

pub struct LaunchRequest {
    pub game_dir: PathBuf,
    pub version_id: String,
    pub java: PathBuf,
    pub username: String,
    pub uuid: String,
    pub access_token: String,
    pub user_type: String,
    pub jvm_args: Vec<String>,
    pub game_args: Vec<String>,
    pub window_w: u32,
    pub window_h: u32,
    pub max_memory_mb: u32,
    pub min_memory_mb: u32,
    pub gc_args: Vec<String>,
    pub window_title: Option<String>,
    pub game_lang: String,
}

/// 构建完整命令行（java 可执行文件 + 参数 + 主类 + 游戏参数）。
pub fn gc_args(gc: &str) -> Vec<String> {
    let args: &[&str] = match gc {
        "tuned_g1" => &[
            "-XX:+UseG1GC",
            "-XX:+ParallelRefProcEnabled",
            "-XX:MaxGCPauseMillis=200",
            "-XX:+UnlockExperimentalVMOptions",
            "-XX:+DisableExplicitGC",
            "-XX:+AlwaysPreTouch",
            "-XX:G1NewSizePercent=30",
            "-XX:G1MaxNewSizePercent=40",
            "-XX:G1HeapRegionSize=8M",
            "-XX:G1ReservePercent=20",
            "-XX:G1HeapWastePercent=5",
            "-XX:G1MixedGCCountTarget=4",
            "-XX:InitiatingHeapOccupancyPercent=15",
            "-XX:G1MixedGCLiveThresholdPercent=90",
            "-XX:G1RSetUpdatingPauseTimePercent=5",
            "-XX:SurvivorRatio=32",
            "-XX:+PerfDisableSharedMem",
            "-XX:MaxTenuringThreshold=1",
        ],
        "g1" => &["-XX:+UseG1GC"],
        "zgc" => &["-XX:+UseZGC"],
        "parallel" => &["-XX:+UseParallelGC"],
        "serial" => &["-XX:+UseSerialGC"],
        _ => &[],
    };
    args.iter().map(|arg| arg.to_string()).collect()
}

pub fn build_command(request: &LaunchRequest) -> Result<Vec<String>, String> {
    let merged = resolve_version(&request.game_dir, &request.version_id)?;
    if merged.main_class.is_empty() {
        return Err(t!("errors.launch.missingMainClass").to_string());
    }
    let jar = version_jar(&request.game_dir, &request.version_id);
    let mut classpath = library_classpath(&request.game_dir, &merged.libraries);
    if let Some(jar) = &jar {
        classpath.push(jar.clone());
    }
    let classpath_str = classpath
        .iter()
        .map(|path| path.display().to_string())
        .collect::<Vec<_>>()
        .join(";");
    let natives_dir = request.game_dir.join("natives").join(&request.version_id);
    let _ = std::fs::create_dir_all(&natives_dir);
    let mut values: HashMap<&str, String> = HashMap::new();
    values.insert("auth_player_name", request.username.clone());
    values.insert("auth_uuid", request.uuid.replace('-', ""));
    values.insert("auth_access_token", request.access_token.clone());
    values.insert("auth_session", request.access_token.clone());
    values.insert("user_type", request.user_type.clone());
    values.insert("version_name", request.version_id.clone());
    values.insert("game_directory", request.game_dir.display().to_string());
    values.insert(
        "assets_root",
        request.game_dir.join("assets").display().to_string(),
    );
    values.insert(
        "game_assets",
        request.game_dir.join("assets").display().to_string(),
    );
    values.insert("assets_index_name", merged.asset_index.clone());
    values.insert("classpath", classpath_str);
    values.insert("natives_directory", natives_dir.display().to_string());
    values.insert(
        "library_directory",
        request.game_dir.join("libraries").display().to_string(),
    );
    values.insert("launcher_name", "Elytra".to_string());
    values.insert("launcher_version", "1.1.0".to_string());
    values.insert("resolution_width", request.window_w.to_string());
    values.insert("resolution_height", request.window_h.to_string());

    let mut args: Vec<String> = vec![
        format!("-Xmx{}M", request.max_memory_mb.max(512)),
        format!("-Xms{}M", request.min_memory_mb.max(256)),
        format!("-Djava.library.path={}", natives_dir.display()),
        "-Dfile.encoding=UTF-8".to_string(),
    ];
    if let Some(title) = &request.window_title
        && !title.trim().is_empty()
    {
        args.push(format!("-Dminecraft.launcher.brand={}", title.trim()));
    }
    args.extend(request.gc_args.iter().cloned());
    for value in &merged.jvm_args {
        match value {
            serde_json::Value::String(template) => {
                args.push(substitute(template, &values));
            }
            serde_json::Value::Object(map) => {
                if let Some(rules) = map.get("rules").and_then(|rules| rules.as_array()) {
                    let parsed: Vec<Rule> =
                        serde_json::from_value(serde_json::Value::Array(rules.clone()))
                            .unwrap_or_default();
                    if !rules_allow(&parsed) {
                        continue;
                    }
                }
                if let Some(template) = map.get("value").and_then(|value| value.as_str()) {
                    args.push(substitute(template, &values));
                }
            }
            _ => {}
        }
    }
    args.push("-cp".to_string());
    args.push(substitute("${classpath}", &values));
    args.push(merged.main_class.clone());
    if let Some(minecraft_args) = &merged.minecraft_arguments {
        for template in minecraft_args.split_whitespace() {
            args.push(substitute(template, &values));
        }
    } else {
        for value in &merged.game_args {
            match value {
                serde_json::Value::String(template) => {
                    args.push(substitute(template, &values));
                }
                serde_json::Value::Object(map) => {
                    if let Some(rules) = map.get("rules").and_then(|rules| rules.as_array()) {
                        let parsed: Vec<Rule> =
                            serde_json::from_value(serde_json::Value::Array(rules.clone()))
                                .unwrap_or_default();
                        if !rules_allow(&parsed) {
                            continue;
                        }
                    }
                    match map.get("value") {
                        Some(serde_json::Value::String(template)) => {
                            args.push(substitute(template, &values))
                        }
                        Some(serde_json::Value::Array(items)) => {
                            for item in items {
                                if let Some(template) = item.as_str() {
                                    args.push(substitute(template, &values));
                                }
                            }
                        }
                        _ => {}
                    }
                }
                _ => {}
            }
        }
    }
    if request.game_lang != "auto" {
        args.push("--lang".to_string());
        args.push(request.game_lang.clone());
    }
    args.extend(request.game_args.iter().cloned());
    let mut command = vec![request.java.display().to_string()];
    command.extend(args);
    Ok(command)
}

/// 前台可执行文件（java）存在性检查。
pub fn java_exists(path: &Path) -> bool {
    path.is_file()
}

/// 启动 Java 进程：stdout/stderr 追加到 `logs/elytra-launch.log`，退出码经回调返回。
pub fn spawn_game(
    command: Vec<String>,
    game_dir: &Path,
    priority: &str,
    on_exit: impl FnOnce(i32) + Send + 'static,
) -> Result<u32, String> {
    if command.is_empty() {
        return Err(t!("errors.launch.emptyCommand").to_string());
    }
    let mut cmd = std::process::Command::new(&command[0]);
    cmd.args(&command[1..]).current_dir(game_dir);
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt as _;
        // CREATE_NO_WINDOW 与优先级位可组合（0x0800_0000 | PRIORITY_CLASS）。
        let priority_flag: u32 = match priority {
            "low" => 0x0000_0040,
            "below" => 0x0000_4000,
            "high" => 0x0000_0080,
            "realtime" => 0x0000_0100,
            _ => 0,
        };
        cmd.creation_flags(0x0800_0000 | priority_flag);
    }
    let log_dir = game_dir.join("logs");
    let _ = std::fs::create_dir_all(&log_dir);
    if let Ok(log) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(log_dir.join("elytra-launch.log"))
        && let Ok(stderr) = log.try_clone()
    {
        cmd.stdout(log).stderr(stderr);
    }
    let mut child = cmd
        .spawn()
        .map_err(|error| format!("{}\n{error}", t!("errors.launch.spawn")))?;
    let pid = child.id();
    std::thread::spawn(move || {
        let code = child
            .wait()
            .ok()
            .and_then(|status| status.code())
            .unwrap_or(-1);
        on_exit(code);
    });
    Ok(pid)
}

/// 离线账号 UUID（按用户名派生，合法 UUID 格式）。
pub fn offline_uuid(name: &str) -> String {
    let mut hash: u128 = 0;
    for (index, byte) in name.bytes().enumerate() {
        hash ^= (byte as u128) << ((index % 16) * 8);
        hash = hash.wrapping_mul(0x100000001b3);
    }
    format!(
        "{:08x}-{:04x}-4{:03x}-{:04x}-{:012x}",
        (hash >> 96) as u32,
        (hash >> 80) as u16,
        (hash >> 68) as u16 & 0xfff,
        (hash >> 48) as u16 & 0x3fff | 0x8000,
        hash as u64 & 0xffffffffffff
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn build_command_resolves_arguments_and_classpath() {
        let dir = std::env::temp_dir().join("elytra-gpui-launch-test");
        let _ = std::fs::remove_dir_all(&dir);
        let version_dir = dir.join("versions").join("1.21-test");
        std::fs::create_dir_all(&version_dir).unwrap();
        std::fs::write(
            version_dir.join("1.21-test.json"),
            r#"{
                "id": "1.21-test",
                "mainClass": "net.minecraft.client.main.Main",
                "assetIndex": {"id": "17"},
                "arguments": {
                    "jvm": ["-Dfoo=${version_name}"],
                    "game": ["--username", "${auth_player_name}", "--width", "${resolution_width}"]
                },
                "libraries": []
            }"#,
        )
        .unwrap();
        let request = LaunchRequest {
            game_dir: dir.clone(),
            version_id: "1.21-test".to_string(),
            java: PathBuf::from("java"),
            username: "Player".to_string(),
            uuid: "00000000-0000-0000-0000-000000000000".to_string(),
            access_token: "0".to_string(),
            user_type: "legacy".to_string(),
            jvm_args: Vec::new(),
            game_args: Vec::new(),
            window_w: 854,
            window_h: 480,
            max_memory_mb: 2048,
            min_memory_mb: 1024,
            gc_args: Vec::new(),
            window_title: None,
            game_lang: "auto".to_string(),
        };
        let command = build_command(&request).unwrap();
        assert!(
            command
                .iter()
                .any(|arg| arg == "net.minecraft.client.main.Main")
        );
        assert!(command.iter().any(|arg| arg == "--username"));
        assert!(command.iter().any(|arg| arg == "Player"));
        assert!(command.iter().any(|arg| arg == "-Dfoo=1.21-test"));
        let _ = std::fs::remove_dir_all(&dir);
    }
}

#[cfg(test)]
mod gc_tests {
    use super::*;

    #[test]
    fn gc_args_match_preset() {
        assert!(gc_args("zgc").iter().any(|arg| arg == "-XX:+UseZGC"));
        assert!(gc_args("custom").is_empty());
        assert!(gc_args("tuned_g1").len() > 10);
    }
}
