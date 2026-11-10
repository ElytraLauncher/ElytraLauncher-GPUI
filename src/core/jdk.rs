//! JDK 扫描：定位常见安装目录并解析 `java -version` 输出。

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::{LazyLock, Mutex};

use rust_i18n::t;
use serde::{Deserialize, Serialize};

/// 单个 Java 运行时。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JdkInfo {
    pub path: String,
    pub version: String,
    pub vendor: String,
    pub bits: u8,
}

struct CacheEntry {
    stamp: Option<(u64, u64)>,
    info: JdkInfo,
}

/// `java -version` 结果缓存：可执行文件大小与修改时间不变就不重复起子进程。
static INSPECT_CACHE: LazyLock<Mutex<HashMap<PathBuf, CacheEntry>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

/// 自动扫描本机 JDK；`runtime_root` 为启动器自管理运行时目录。
pub fn auto_scan(runtime_root: Option<&Path>) -> Vec<JdkInfo> {
    let mut found = Vec::new();
    let mut seen = HashSet::new();
    let mut dirs = candidate_dirs();
    if let Some(root) = runtime_root {
        dirs.push(root.to_string_lossy().into_owned());
    }
    for dir in dirs {
        let dir = Path::new(&dir);
        if dir.is_dir() {
            scan_recursive(dir, &mut found, &mut seen, 4);
        }
    }
    found
}

/// 扫描指定目录及其一级子目录。
pub fn scan_custom_dir(path: &str) -> Result<Vec<JdkInfo>, String> {
    let dir = Path::new(path);
    if !dir.is_dir() {
        return Err(t!("settings.jdk.dirMissing").to_string());
    }
    let mut found = Vec::new();
    let mut seen = HashSet::new();
    probe(dir, &mut found, &mut seen);
    if let Ok(entries) = std::fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                probe(&path, &mut found, &mut seen);
            }
        }
    }
    if found.is_empty() {
        return Err(t!("settings.jdk.noJavaFound").to_string());
    }
    Ok(found)
}

/// 打开系统文件夹选择框；取消或平台不支持时返回 None。
pub fn pick_folder() -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    {
        windows_pick_folder()
    }
    #[cfg(not(target_os = "windows"))]
    {
        None
    }
}

fn scan_recursive(dir: &Path, found: &mut Vec<JdkInfo>, seen: &mut HashSet<String>, depth: u8) {
    probe(dir, found, seen);
    if depth == 0 {
        return;
    }
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            scan_recursive(&path, found, seen, depth - 1);
        }
    }
}

fn probe(dir: &Path, found: &mut Vec<JdkInfo>, seen: &mut HashSet<String>) {
    let Ok(info) = inspect(dir) else {
        return;
    };
    if seen.insert(info.path.clone()) {
        found.push(info);
    }
}

fn inspect(home: &Path) -> Result<JdkInfo, String> {
    let java_bin = java_bin(home);
    if !java_bin.is_file() {
        return Err(t!("settings.jdk.javaNotFound").to_string());
    }
    let stamp = file_stamp(&java_bin);
    if let Some(stamp) = stamp {
        let cache = INSPECT_CACHE.lock().unwrap();
        if let Some(hit) = cache.get(&java_bin)
            && hit.stamp == Some(stamp)
        {
            return Ok(hit.info.clone());
        }
    }
    let mut cmd = std::process::Command::new(&java_bin);
    cmd.arg("-version");
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt as _;
        // CREATE_NO_WINDOW：运行期探版本不得弹出控制台
        cmd.creation_flags(0x0800_0000);
    }
    let output = cmd
        .output()
        .map_err(|error| format!("{}\n{error}", t!("settings.jdk.scanFailed")))?;
    let stderr = String::from_utf8_lossy(&output.stderr);
    let version = parse_version(&stderr)
        .ok_or_else(|| format!("{}\n{}", t!("settings.jdk.versionParse"), stderr.trim()))?;
    let info = JdkInfo {
        path: home.to_string_lossy().into_owned(),
        version,
        vendor: detect_vendor(&stderr),
        bits: if stderr.contains("64-Bit") { 64 } else { 32 },
    };
    if let Some(stamp) = stamp {
        let mut cache = INSPECT_CACHE.lock().unwrap();
        if cache.len() > 64 {
            cache.clear();
        }
        cache.insert(
            java_bin,
            CacheEntry {
                stamp: Some(stamp),
                info: info.clone(),
            },
        );
    }
    Ok(info)
}

fn java_bin(home: &Path) -> PathBuf {
    home.join("bin")
        .join(if cfg!(windows) { "java.exe" } else { "java" })
}

fn file_stamp(path: &Path) -> Option<(u64, u64)> {
    let meta = std::fs::metadata(path).ok()?;
    let mtime = meta
        .modified()
        .ok()?
        .duration_since(std::time::UNIX_EPOCH)
        .ok()?
        .as_secs();
    Some((mtime, meta.len()))
}

fn parse_version(output: &str) -> Option<String> {
    let start = output.find('"')?;
    let end = output[start + 1..].find('"')?;
    Some(output[start + 1..start + 1 + end].to_string())
}

fn detect_vendor(output: &str) -> String {
    if output.contains("GraalVM") {
        "GraalVM".into()
    } else if output.contains("Temurin") || output.contains("Adoptium") {
        "Eclipse Temurin".into()
    } else if output.contains("Java(TM)") {
        "Oracle".into()
    } else if output.contains("OpenJDK") {
        "OpenJDK".into()
    } else {
        "Unknown".into()
    }
}

#[cfg(target_os = "windows")]
fn candidate_dirs() -> Vec<String> {
    let mut dirs = Vec::new();
    let pf = std::env::var("ProgramFiles").ok();
    let pf86 = std::env::var("ProgramFiles(x86)").ok();
    let appdata = std::env::var("APPDATA").ok();
    let local = std::env::var("LOCALAPPDATA").ok();
    let user = std::env::var("USERPROFILE").ok();

    if let Some(p) = &pf {
        dirs.push(format!(r"{p}\Java"));
        dirs.push(format!(r"{p}\Eclipse Adoptium"));
        dirs.push(format!(r"{p}\Amazon Corretto"));
        dirs.push(format!(r"{p}\Zulu"));
        dirs.push(format!(r"{p}\Microsoft"));
    }
    if let Some(a) = &appdata {
        dirs.push(format!(r"{a}\.minecraft\runtime"));
        dirs.push(format!(r"{a}\.hmcl\java"));
        dirs.push(format!(r"{a}\ATLauncher\runtimes\minecraft"));
        dirs.push(format!(r"{a}\ModrinthApp\meta\java_versions"));
        dirs.push(format!(r"{a}\PrismLauncher\java"));
    }
    if let Some(l) = &local {
        dirs.push(format!(
            r"{l}\Packages\Microsoft.4297127D64EC6_8wekyb3d8bbwe\LocalCache\Local\runtime"
        ));
    }
    if let Some(p) = &pf86 {
        dirs.push(format!(r"{p}\Minecraft Launcher\runtime"));
        dirs.push(format!(r"{p}\Minecraft\runtime"));
    }
    if let Some(u) = &user {
        dirs.push(format!(r"{u}\.jdks"));
        dirs.push(format!(r"{u}\.jbr"));
        dirs.push(format!(r"{u}\curseforge\minecraft\Install\runtime"));
    }
    if let Ok(h) = std::env::var("JAVA_HOME") {
        dirs.push(h);
    }
    if let Ok(h) = std::env::var("JDK_HOME") {
        dirs.push(h);
    }
    dirs
}

#[cfg(target_os = "linux")]
fn candidate_dirs() -> Vec<String> {
    let mut dirs = vec!["/usr/lib/jvm".to_string()];
    if let Ok(home) = std::env::var("HOME") {
        dirs.push(format!("{home}/.sdkman/candidates/java"));
    }
    if let Ok(h) = std::env::var("JAVA_HOME") {
        dirs.push(h);
    }
    if let Ok(h) = std::env::var("JDK_HOME") {
        dirs.push(h);
    }
    dirs
}

#[cfg(target_os = "macos")]
fn candidate_dirs() -> Vec<String> {
    std::env::var("HOME")
        .map(|h| vec![format!("{h}/Library/Java/JavaVirtualMachines")])
        .unwrap_or_default()
}

#[cfg(not(any(target_os = "windows", target_os = "linux", target_os = "macos")))]
fn candidate_dirs() -> Vec<String> {
    Vec::new()
}

#[cfg(target_os = "windows")]
fn windows_pick_folder() -> Option<PathBuf> {
    use windows::Win32::System::Com::{
        CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx,
        CoTaskMemFree, CoUninitialize,
    };
    use windows::Win32::UI::Shell::{
        FOS_FORCEFILESYSTEM, FOS_PICKFOLDERS, FileOpenDialog, IFileOpenDialog, SIGDN_FILESYSPATH,
    };
    unsafe {
        let hr = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let initialized = hr.is_ok();
        let picked = (|| -> Option<PathBuf> {
            let dialog: IFileOpenDialog =
                CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER).ok()?;
            let options = dialog.GetOptions().ok()?;
            dialog
                .SetOptions(options | FOS_PICKFOLDERS | FOS_FORCEFILESYSTEM)
                .ok()?;
            dialog.Show(None).ok()?;
            let item = dialog.GetResult().ok()?;
            let wide = item.GetDisplayName(SIGDN_FILESYSPATH).ok()?;
            let text = wide.to_string().ok()?;
            CoTaskMemFree(Some(wide.0 as *const core::ffi::c_void));
            Some(PathBuf::from(text))
        })();
        if initialized {
            CoUninitialize();
        }
        picked
    }
}
