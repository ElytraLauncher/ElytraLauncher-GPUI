use super::*;

impl Settings {
    pub fn theme_kind(&self) -> ThemeKind {
        if let Some(theme) = self.custom_theme_id().and_then(|id| self.custom_theme(id)) {
            return theme.kind();
        }
        self.theme
            .as_deref()
            .map(ThemeKind::from_key)
            .unwrap_or(ThemeKind::Grass)
    }

    pub fn theme_palette(&self, mode: ThemeMode) -> Palette {
        if let Some(theme) = self.custom_theme_id().and_then(|id| self.custom_theme(id)) {
            return theme.palette(mode);
        }
        *self.theme_kind().palette(mode)
    }

    pub fn set_theme(&mut self, kind: ThemeKind) {
        self.theme = Some(kind.key().to_string());
    }

    pub fn custom_theme_id(&self) -> Option<&str> {
        self.theme
            .as_deref()
            .filter(|id| id.starts_with(CUSTOM_THEME_PREFIX))
    }

    pub fn custom_theme(&self, id: &str) -> Option<&CustomTheme> {
        self.custom_themes.iter().find(|theme| theme.id == id)
    }

    pub fn set_custom_theme(&mut self, id: &str) {
        self.theme = Some(id.to_string());
    }

    pub fn next_custom_theme_id(&self) -> String {
        let mut n = self
            .custom_themes
            .iter()
            .filter_map(|theme| theme.id.strip_prefix(CUSTOM_THEME_PREFIX))
            .filter_map(|suffix| suffix.parse::<usize>().ok())
            .max()
            .unwrap_or(0)
            + 1;
        loop {
            let id = format!("{CUSTOM_THEME_PREFIX}{n}");
            if self.custom_theme(&id).is_none() {
                return id;
            }
            n += 1;
        }
    }

    pub fn upsert_custom_theme(&mut self, theme: CustomTheme) {
        match self
            .custom_themes
            .iter_mut()
            .find(|existing| existing.id == theme.id)
        {
            Some(existing) => *existing = theme,
            None => self.custom_themes.push(theme),
        }
    }

    pub fn remove_custom_theme(&mut self, id: &str) -> bool {
        let Some(index) = self.custom_themes.iter().position(|theme| theme.id == id) else {
            return false;
        };
        self.custom_themes.remove(index);
        if self.custom_theme_id() == Some(id) {
            self.set_theme(ThemeKind::Grass);
        }
        true
    }

    pub fn theme_mode(&self) -> ThemeMode {
        self.theme_mode
            .as_deref()
            .map(ThemeMode::from_key)
            .unwrap_or(ThemeMode::Light)
    }

    pub fn set_theme_mode(&mut self, mode: ThemeMode) {
        self.theme_mode = Some(mode.key().to_string());
    }
}
