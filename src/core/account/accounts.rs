//! 离线账号历史：本地用户名列表（最近使用升序，末尾为当前）。
//! 持久化沿用旧仓库的语义（输入即存、同名移到末尾），存储改为独立 JSON。

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct OfflineAccounts {
    pub accounts: Vec<String>,
}

fn path() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|p| p.to_path_buf()))
        .unwrap_or_default()
        .join("offline-accounts.json")
}

impl OfflineAccounts {
    pub fn load() -> Self {
        std::fs::read_to_string(path())
            .ok()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default()
    }

    pub fn save(&self) {
        if let Ok(text) = serde_json::to_string_pretty(self) {
            let _ = std::fs::write(path(), text);
        }
    }

    pub fn last(&self) -> Option<&String> {
        self.accounts.last()
    }

    /// 同名先去重再追加，维持“最近使用升序、末尾为当前”。
    pub fn upsert(&mut self, name: &str) {
        let name = name.trim();
        if name.is_empty() {
            return;
        }
        self.accounts.retain(|n| n != name);
        self.accounts.push(name.to_string());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn upsert_moves_existing_to_tail() {
        let mut list = OfflineAccounts {
            accounts: vec!["a".into(), "b".into(), "c".into()],
        };
        list.upsert("b");
        assert_eq!(list.accounts, ["a", "c", "b"]);

        list.upsert("d");
        assert_eq!(list.accounts, ["a", "c", "b", "d"]);
    }

    #[test]
    fn upsert_ignores_blank() {
        let mut list = OfflineAccounts::default();
        list.upsert("  ");
        assert!(list.accounts.is_empty());
    }
}
