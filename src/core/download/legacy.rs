#![allow(dead_code)]
//! 传输层：HTTP 下载、SHA-1 校验、镜像重写与取消。

use std::io::{Read, Write};

use rust_i18n::t;
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU32, Ordering};

pub const UA: &str = "ElytraLauncher/1.1.0 (epoch; +https://github.com/nefelibetas/ElytraLauncher)";

/// 流式 SHA-1。
pub fn sha1_hex(data: &[u8]) -> String {
    let mut hash: [u32; 5] = [0x67452301, 0xEFCDAB89, 0x98BADCFE, 0x10325476, 0xC3D2E1F0];
    let bit_len = (data.len() as u64).wrapping_mul(8);
    let mut message = data.to_vec();
    message.push(0x80);
    while message.len() % 64 != 56 {
        message.push(0);
    }
    message.extend_from_slice(&bit_len.to_be_bytes());
    for chunk in message.chunks(64) {
        let mut words = [0u32; 80];
        for index in 0..16 {
            words[index] = u32::from_be_bytes([
                chunk[index * 4],
                chunk[index * 4 + 1],
                chunk[index * 4 + 2],
                chunk[index * 4 + 3],
            ]);
        }
        for index in 16..80 {
            words[index] =
                (words[index - 3] ^ words[index - 8] ^ words[index - 14] ^ words[index - 16])
                    .rotate_left(1);
        }
        let (mut a, mut b, mut c, mut d, mut e) = (hash[0], hash[1], hash[2], hash[3], hash[4]);
        #[allow(clippy::needless_range_loop)]
        for index in 0..80 {
            let (f, k) = match index {
                0..=19 => ((b & c) | ((!b) & d), 0x5A82_7999),
                20..=39 => (b ^ c ^ d, 0x6ED9_EBA1),
                40..=59 => ((b & c) | (b & d) | (c & d), 0x8F1B_BCDC),
                _ => (b ^ c ^ d, 0xCA62_C1D6),
            };
            let temp = a
                .rotate_left(5)
                .wrapping_add(f)
                .wrapping_add(e)
                .wrapping_add(k)
                .wrapping_add(words[index]);
            e = d;
            d = c;
            c = b.rotate_left(30);
            b = a;
            a = temp;
        }
        hash[0] = hash[0].wrapping_add(a);
        hash[1] = hash[1].wrapping_add(b);
        hash[2] = hash[2].wrapping_add(c);
        hash[3] = hash[3].wrapping_add(d);
        hash[4] = hash[4].wrapping_add(e);
    }
    hash.iter().map(|value| format!("{value:08x}")).collect()
}

pub fn sha1_file(path: &Path) -> Option<String> {
    let data = std::fs::read(path).ok()?;
    Some(sha1_hex(&data))
}

/// 官方 URL + BMCLAPI 镜像（镜像仅在不同时追加）。
static SPEED_LIMIT_KB: AtomicU32 = AtomicU32::new(0);
static SOURCE_MODE: AtomicU8 = AtomicU8::new(0);

/// 设置全局下载限速（KB/s，0 = 不限）。
pub fn set_speed_limit(kb: u32) {
    SPEED_LIMIT_KB.store(kb, Ordering::Relaxed);
}

/// 设置下载源模式：auto（官方优先 + 镜像回退）/ official / mirror。
pub fn set_source_mode(mode: &str) {
    let value = match mode {
        "official_only" => 1,
        "mirror_only" => 2,
        _ => 0,
    };
    SOURCE_MODE.store(value, Ordering::Relaxed);
}

pub fn mirror_urls(url: &str) -> Vec<String> {
    let mut urls = vec![url.to_string()];
    let mirrored = url
        .replace(
            "https://launchermeta.mojang.com",
            "https://bmclapi2.bangbang93.com",
        )
        .replace(
            "https://piston-meta.mojang.com",
            "https://bmclapi2.bangbang93.com",
        )
        .replace(
            "https://piston-data.mojang.com",
            "https://bmclapi2.bangbang93.com",
        )
        .replace(
            "https://libraries.minecraft.net",
            "https://bmclapi2.bangbang93.com/maven",
        )
        .replace(
            "https://resources.download.minecraft.net",
            "https://bmclapi2.bangbang93.com/assets",
        );
    if mirrored != url {
        urls.push(mirrored);
    }
    match SOURCE_MODE.load(Ordering::Relaxed) {
        1 => urls.into_iter().take(1).collect(),
        2 => urls.into_iter().skip(1).collect(),
        _ => urls,
    }
}

pub fn fetch_text(url: &str) -> Result<String, String> {
    let mut last_error = String::new();
    for candidate in mirror_urls(url) {
        match ureq::get(&candidate)
            .header("User-Agent", UA)
            .call()
            .and_then(|mut response| response.body_mut().read_to_string())
        {
            Ok(text) => return Ok(text),
            Err(error) => last_error = error.to_string(),
        }
    }
    Err(format!("{}\n{last_error}", t!("errors.download.request")))
}

pub fn fetch_bytes(url: &str) -> Result<Vec<u8>, String> {
    let mut last_error = String::new();
    for candidate in mirror_urls(url) {
        match ureq::get(&candidate)
            .header("User-Agent", UA)
            .call()
            .and_then(|mut response| response.body_mut().read_to_vec())
        {
            Ok(bytes) => return Ok(bytes),
            Err(error) => last_error = error.to_string(),
        }
    }
    Err(format!("{}\n{last_error}", t!("errors.download.request")))
}

/// 下载到文件：多源回退、临时文件原子替换、SHA-1 校验与取消。
pub fn download(
    url: &str,
    dest: &Path,
    expected_sha1: Option<&str>,
    progress: &mut dyn FnMut(u64, u64),
    cancel: &AtomicBool,
) -> Result<(), String> {
    if let Some(parent) = dest.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|error| format!("{}\n{error}", t!("errors.download.createDir")))?;
    }
    let temp = dest.with_extension("part");
    let mut last_error = String::new();
    for candidate in mirror_urls(url) {
        if cancel.load(Ordering::Relaxed) {
            return Err(t!("errors.download.cancelled").to_string());
        }
        match download_single(&candidate, &temp, expected_sha1, progress, cancel) {
            Ok(()) => {
                std::fs::rename(&temp, dest)
                    .map_err(|error| format!("{}\n{error}", t!("errors.download.write")))?;
                return Ok(());
            }
            Err(error) => {
                let _ = std::fs::remove_file(&temp);
                last_error = error;
            }
        }
    }
    Err(last_error)
}

fn download_single(
    url: &str,
    temp: &Path,
    expected_sha1: Option<&str>,
    progress: &mut dyn FnMut(u64, u64),
    cancel: &AtomicBool,
) -> Result<(), String> {
    let mut response = ureq::get(url)
        .header("User-Agent", UA)
        .call()
        .map_err(|error| format!("{}\n{error}", t!("errors.download.request")))?;
    let total = response.body().content_length().unwrap_or(0);
    let mut reader = response.body_mut().as_reader();
    let mut file = std::fs::File::create(temp)
        .map_err(|error| format!("{}\n{error}", t!("errors.download.createFile")))?;
    let mut buffer = vec![0u8; 64 * 1024];
    let mut downloaded = 0u64;
    let started = std::time::Instant::now();
    loop {
        if cancel.load(Ordering::Relaxed) {
            return Err(t!("errors.download.cancelled").to_string());
        }
        let read = reader
            .read(&mut buffer)
            .map_err(|error| format!("{}\n{error}", t!("errors.download.read")))?;
        if read == 0 {
            break;
        }
        file.write_all(&buffer[..read])
            .map_err(|error| format!("{}\n{error}", t!("errors.download.write")))?;
        downloaded += read as u64;
        progress(downloaded, total);
        let limit = SPEED_LIMIT_KB.load(Ordering::Relaxed);
        if limit > 0 {
            let allowed = limit as f64 * 1024.0 * started.elapsed().as_secs_f64();
            if downloaded as f64 > allowed {
                std::thread::sleep(std::time::Duration::from_millis(40));
            }
        }
    }
    drop(file);
    if let Some(expected) = expected_sha1
        && !expected.is_empty()
    {
        let actual = sha1_file(temp).unwrap_or_default();
        if !actual.eq_ignore_ascii_case(expected) {
            return Err(format!(
                "{}\n{expected} != {actual}",
                t!("errors.download.sha1")
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sha1_matches_reference_vectors() {
        assert_eq!(sha1_hex(b""), "da39a3ee5e6b4b0d3255bfef95601890afd80709");
        assert_eq!(sha1_hex(b"abc"), "a9993e364706816aba3e25717850c26c9cd0d89d");
        assert_eq!(
            sha1_hex(b"The quick brown fox jumps over the lazy dog"),
            "2fd4e1c67a2d28fced849ee1bb76e7391b93eb12"
        );
    }

    #[test]
    fn mirror_urls_rewrite_mojang_hosts() {
        let urls = mirror_urls("https://libraries.minecraft.net/com/example/lib.jar");
        assert_eq!(urls.len(), 2);
        assert!(urls[1].starts_with("https://bmclapi2.bangbang93.com/maven/"));
        assert_eq!(mirror_urls("https://example.com/a").len(), 1);
    }
}
