use super::*;

use std::path::Path;

impl Settings {
    pub fn ensure_dir(&mut self, path: &str) {
        if self.game_dirs.iter().any(|d| d.path == path) {
            return;
        }
        let name = Path::new(path)
            .file_name()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_else(|| path.to_string());
        self.game_dirs.push(GameDir {
            name,
            path: path.to_string(),
        });
        if self.active_dir.is_none() {
            self.active_dir = Some(path.to_string());
        }
    }

    pub fn add_dir(&mut self, name: &str, path: &str) -> Result<(), String> {
        let name = name.trim();
        if name.is_empty() {
            return Err(t!("errors.input.nameEmpty").to_string());
        }
        if self.game_dirs.iter().any(|d| d.name == name) {
            return Err(t!("errors.gamedirs.nameExists", name = name).to_string());
        }
        if self.game_dirs.iter().any(|d| d.path == path) {
            return Err(t!("errors.gamedirs.pathDuplicated").to_string());
        }
        self.game_dirs.push(GameDir {
            name: name.to_string(),
            path: path.to_string(),
        });
        Ok(())
    }

    pub fn activate_dir(&mut self, path: &str) {
        self.active_dir = Some(path.to_string());
    }

    /// 把历史配置里的相对目录统一解析成绝对路径；加载后调用一次，避免 UI 与领域层各按一套基准解析。
    pub(crate) fn normalize_game_dir_paths(&mut self) {
        for dir in &mut self.game_dirs {
            dir.path = elytra_domain::util::resolve_game_dir(Path::new(&dir.path))
                .display()
                .to_string();
        }
        if let Some(active) = self.active_dir.as_mut() {
            *active = elytra_domain::util::resolve_game_dir(Path::new(active))
                .display()
                .to_string();
        }
    }

    pub fn dir_name_of(&self, path: &str) -> Option<&str> {
        self.game_dirs
            .iter()
            .find(|d| d.path == path)
            .map(|d| d.name.as_str())
    }

    pub fn rename_dir(&mut self, path: &str, name: &str) -> Result<(), String> {
        let name = name.trim();
        if name.is_empty() {
            return Err(t!("errors.input.nameEmpty").to_string());
        }
        let idx = self
            .game_dirs
            .iter()
            .position(|d| d.path == path)
            .ok_or_else(|| t!("errors.gamedirs.dirMissing").to_string())?;
        if self
            .game_dirs
            .iter()
            .enumerate()
            .any(|(i, d)| i != idx && d.name == name)
        {
            return Err(t!("errors.gamedirs.nameExists", name = name).to_string());
        }
        self.game_dirs[idx].name = name.to_string();
        Ok(())
    }

    pub fn remove_dir(&mut self, path: &str) {
        self.game_dirs.retain(|d| d.path != path);
        if self.active_dir.as_deref() == Some(path) {
            self.active_dir = self.game_dirs.first().map(|d| d.path.clone());
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::app::settings::Settings;
    use std::path::Path;

    #[test]
    fn add_dir_appends_instead_of_replacing() {
        let mut settings = Settings::default();
        settings.add_dir("first", "dir-one").unwrap();
        settings.add_dir("second", "dir-two").unwrap();
        assert_eq!(settings.game_dirs.len(), 2);
        assert_eq!(settings.game_dirs[0].name, "first");
        assert_eq!(settings.game_dirs[1].name, "second");
    }

    #[test]
    fn add_dir_rejects_duplicate_name_or_path() {
        let mut settings = Settings::default();
        settings.add_dir("first", "dir-one").unwrap();
        assert!(settings.add_dir("first", "dir-two").is_err());
        assert!(settings.add_dir("second", "dir-one").is_err());
        assert_eq!(settings.game_dirs.len(), 1);
    }

    #[test]
    fn activate_dir_points_at_selected_folder() {
        let mut settings = Settings::default();
        settings.add_dir("first", "dir-one").unwrap();
        settings.add_dir("second", "dir-two").unwrap();
        settings.activate_dir("dir-two");
        assert_eq!(settings.active_dir.as_deref(), Some("dir-two"));
    }

    #[test]
    fn relative_game_dirs_are_resolved_before_use() {
        let mut settings = Settings::default();
        settings.game_dirs.push(crate::app::settings::GameDir {
            name: "legacy".into(),
            path: ".minecraft".into(),
        });
        settings.active_dir = Some(".minecraft".into());

        settings.normalize_game_dir_paths();

        assert!(
            Path::new(&settings.game_dirs[0].path).is_absolute(),
            "相对路径必须解析成绝对路径"
        );
        assert_eq!(
            settings.active_dir.as_deref(),
            Some(settings.game_dirs[0].path.as_str()),
            "激活目录应与列表条目保持一致"
        );
    }
}
