use super::*;

impl Settings {
    fn load_ui(&mut self) {
        self.settings_version = persist::read::<u32>("settings_version").unwrap_or(1);
        self.update_notifications = persist::read::<bool>("update_notifications").unwrap_or(true);
        self.locale = persist::read::<String>("locale").ok();
        self.theme = persist::read::<String>("theme").ok();
        self.theme_mode = persist::read::<String>("theme_mode").ok();
        self.custom_themes = persist::read::<Vec<CustomTheme>>("custom_themes").unwrap_or_default();
        if let Some(id) = self.custom_theme_id().map(str::to_owned)
            && self.custom_theme(&id).is_none()
        {
            self.theme = None;
        }
        self.auth_mode = persist::read::<String>("auth_mode").ok();
        self.launch.close_action =
            persist::read::<String>("close_action").unwrap_or_else(|_| default_close_action());
    }

    pub fn load() -> Self {
        let mut settings = Self::default();
        settings.load_ui();
        settings.import_domain();
        settings.settings_version = 1;
        if let Ok(server) = persist::read::<String>("external_server")
            && !server.is_empty()
        {
            settings.external.server = server;
        }
        let normalized =
            minecraft_languages_data::normalize_game_language(&settings.launch.game_lang);
        if normalized != settings.launch.game_lang {
            settings.launch.game_lang = normalized;
            settings.save();
        }
        if !matches!(
            settings.launch.close_action.as_str(),
            "ask" | "tray" | "exit"
        ) {
            settings.launch.close_action = "ask".into();
            settings.save();
        }
        let priority = match settings.launch.priority.as_str() {
            "Low" | "low" => "low",
            "High" | "high" => "high",
            "RealTime" | "realtime" => "realtime",
            _ => "normal",
        };
        if settings.launch.priority != priority {
            settings.launch.priority = priority.into();
            settings.save();
        }
        let win_mode = if settings.launch.win_mode.eq_ignore_ascii_case("custom") {
            "Custom"
        } else {
            "Default"
        };
        if settings.launch.win_mode != win_mode {
            settings.launch.win_mode = win_mode.into();
            settings.save();
        }
        let mem_mode = if settings.launch.mem_mode.eq_ignore_ascii_case("custom") {
            "Custom"
        } else {
            "Auto"
        };
        if settings.launch.mem_mode != mem_mode {
            settings.launch.mem_mode = mem_mode.into();
            settings.save();
        }
        let normalized_gc = match settings.launch.gc.as_str() {
            "prefer_zgc" | "zgc" => "PreferZgc",
            "prefer_gen_zgc" | "generation_zgc" => "PreferGenerationalZgc",
            "standard_g1" | "g1" => "StandardG1Gc",
            "custom" => "Custom",
            _ => "TunedG1Gc",
        };
        if settings.launch.gc != normalized_gc {
            settings.launch.gc = normalized_gc.into();
            settings.save();
        }
        let normalize_mode = |mode: &str| -> String {
            match mode {
                "officialOnly" | "official_only" => "official_only".into(),
                "mirrorOnly" | "mirror_only" => "mirror_only".into(),
                _ => "auto".into(),
            }
        };
        let game_mode = normalize_mode(&settings.download.source_mode);
        let community_mode = normalize_mode(&settings.download.community_mode);
        let jdk_mode = normalize_mode(&settings.download.jdk_mode);
        if game_mode != settings.download.source_mode
            || community_mode != settings.download.community_mode
            || jdk_mode != settings.download.jdk_mode
        {
            settings.download.source_mode = game_mode;
            settings.download.community_mode = community_mode;
            settings.download.jdk_mode = jdk_mode;
            settings.save();
        }
        settings.download.concurrency = settings.download.concurrency.clamp(1, 256);
        if !matches!(settings.download.translate_mode.as_str(), "zh" | "en") {
            settings.download.translate_mode = "zh".into();
            settings.save();
        }
        if settings.external.presets.is_empty() {
            let external = DomainExternalConfig::load();
            settings.external.presets = external
                .servers
                .into_iter()
                .map(|server| PresetServer {
                    label: server.label,
                    value: server.value,
                })
                .collect();
            if settings.external.server.is_empty() {
                settings.external.server = settings
                    .external
                    .presets
                    .first()
                    .map(|server| server.value.clone())
                    .unwrap_or_default();
            }
            settings.save();
        }
        if !settings.download.curseforge_key.is_empty() {
            let key = settings.download.curseforge_key.clone();
            if community::set_curseforge_key(&key).is_ok() {
                settings.download.curseforge_key.clear();
                settings.save();
            }
        }
        settings
    }

    fn import_domain(&mut self) {
        // 旧版把目录列表写在领域层配置里，首次迁移时带过来，避免只留下默认目录。
        if self.game_dirs.is_empty() {
            let dirs = game_dirs_config::read_dirs();
            if !dirs.is_empty() {
                let active = game_dirs_config::active_dir();
                self.game_dirs = dirs
                    .into_iter()
                    .map(|dir| GameDir {
                        name: dir.name,
                        path: dir.path,
                    })
                    .collect();
                if !active.path.is_empty() {
                    self.active_dir = Some(active.path);
                }
            }
        }

        let launch = persist::launch_options();
        self.launch.window_title = launch.window_title;
        self.launch.priority = match launch.process_priority {
            ProcessPriority::Low => "low",
            ProcessPriority::Normal => "normal",
            ProcessPriority::High => "high",
            ProcessPriority::RealTime => "realtime",
        }
        .into();
        match launch.window_size {
            WindowSize::Default => self.launch.win_mode = "Default".into(),
            WindowSize::Custom(width, height) => {
                self.launch.win_mode = "Custom".into();
                self.launch.win_w = width;
                self.launch.win_h = height;
            }
        }
        self.launch.game_lang =
            minecraft_languages_data::normalize_game_language(&launch.game_language);
        self.launch.verify_ssl = launch.verify_ssl;
        match launch.memory {
            MemoryMode::Auto => self.launch.mem_mode = "Auto".into(),
            MemoryMode::Custom(max) => {
                self.launch.mem_mode = "Custom".into();
                self.launch.mem_mb = max;
            }
        }
        self.launch.min_mem = launch.min_memory;
        self.launch.mem_optimize = launch.pre_launch_memory_optimize;
        self.launch.jvm_args = launch.jvm_args.join("\n");
        self.launch.game_args = launch.game_args.join("\n");
        self.launch.gc = match launch.gc_type {
            GcType::PreferZgc => "PreferZgc",
            GcType::PreferGenerationalZgc => "PreferGenerationalZgc",
            GcType::StandardG1Gc => "StandardG1Gc",
            GcType::TunedG1Gc => "TunedG1Gc",
            GcType::Custom => "Custom",
        }
        .into();
        self.launch.disable_wrapper = launch.disable_launch_wrapper;
        self.launch.disable_agent = launch.disable_lwjgl_unsafe_agent;
        self.launch.high_gpu = launch.use_high_performance_gpu;
        self.auto_tasks = from_domain_auto_tasks(&launch.auto_tasks);

        let download = persist::downloader_config();
        self.download.source_mode = match download.game_source_mode {
            DownloadSourceMode::OfficialOnly => "official_only",
            DownloadSourceMode::MirrorOnly => "mirror_only",
            DownloadSourceMode::Auto => "auto",
        }
        .into();
        self.download.community_mode = match download.community_source_mode {
            DownloadSourceMode::OfficialOnly => "official_only",
            DownloadSourceMode::MirrorOnly => "mirror_only",
            DownloadSourceMode::Auto => "auto",
        }
        .into();
        self.download.jdk_mode = match download.jdk_source_mode {
            JdkSourceMode::OfficialOnly => "official_only",
            JdkSourceMode::MirrorOnly => "mirror_only",
            JdkSourceMode::Auto => "auto",
        }
        .into();
        self.download.network_mode = match download.network_mode {
            NetworkMode::System => "system",
            NetworkMode::Direct => "direct",
            NetworkMode::Auto => "auto",
        }
        .into();
        self.download.translate_mode = download.translate_display;
        self.download.show_release_only = download.show_release_only;
        self.download.concurrency = download.concurrency;
        self.download.max_speed_kb = (download.max_speed / 1024) as u32;

        let online = persist::online_config();
        self.online.nodes = online.public_nodes;
        self.online.broadcast = online.advertise_motd.unwrap_or_default();
        self.online.nickname = online.nickname.unwrap_or_default();
        self.online.allow_relay = online.allow_relay;

        let external = DomainExternalConfig::load();
        self.external.presets = external
            .servers
            .into_iter()
            .map(|server| PresetServer {
                label: server.label,
                value: server.value,
            })
            .collect();
        self.external.server = self
            .external
            .presets
            .first()
            .map(|server| server.value.clone())
            .unwrap_or_default();

        let jdk = jdk_config::read();
        match jdk.selection {
            JdkSelection::Auto => {
                self.jdk.auto = true;
                self.jdk.path = None;
            }
            JdkSelection::Manual { path } => {
                self.jdk.auto = false;
                self.jdk.path = Some(path);
            }
        }
        self.jdk.scanned = jdk_config::read_cache().jdks;
    }

    fn save_ui(&self) {
        let _ = persist::save("settings_version", &1u32);
        let _ = persist::save("update_notifications", &self.update_notifications);
        for (key, value) in [
            ("locale", &self.locale),
            ("theme", &self.theme),
            ("theme_mode", &self.theme_mode),
            ("auth_mode", &self.auth_mode),
        ] {
            if let Some(value) = value {
                let _ = persist::save(key, value);
            } else {
                let _ = persist::remove(key);
            }
        }
        if self.custom_themes.is_empty() {
            let _ = persist::remove("custom_themes");
        } else {
            let _ = persist::save("custom_themes", &self.custom_themes);
        }
        let _ = persist::save("external_server", &self.external.server);
        let _ = persist::save("close_action", &self.launch.close_action);
    }

    fn save_domain(&self) {
        let dirs = self
            .game_dirs
            .iter()
            .map(|dir| game_dirs_config::GameDir {
                name: dir.name.clone(),
                path: dir.path.clone(),
            })
            .collect();
        let _ = game_dirs_config::save_dirs(dirs);

        let mut download = persist::downloader_config();
        download.concurrency = self.download.concurrency;
        download.max_speed = u64::from(self.download.max_speed_kb) * 1024;
        download.game_source_mode = match self.download.source_mode.as_str() {
            "official_only" => DownloadSourceMode::OfficialOnly,
            "mirror_only" => DownloadSourceMode::MirrorOnly,
            _ => DownloadSourceMode::Auto,
        };
        download.community_source_mode = match self.download.community_mode.as_str() {
            "official_only" => DownloadSourceMode::OfficialOnly,
            "mirror_only" => DownloadSourceMode::MirrorOnly,
            _ => DownloadSourceMode::Auto,
        };
        download.jdk_source_mode = match self.download.jdk_mode.as_str() {
            "official_only" => JdkSourceMode::OfficialOnly,
            "mirror_only" => JdkSourceMode::MirrorOnly,
            _ => JdkSourceMode::Auto,
        };
        download.network_mode = match self.download.network_mode.as_str() {
            "system" => NetworkMode::System,
            "direct" => NetworkMode::Direct,
            _ => NetworkMode::Auto,
        };
        download.translate_display = self.download.translate_mode.clone();
        download.show_release_only = self.download.show_release_only;
        if let Some(active) = self.active_dir.as_ref().filter(|path| !path.is_empty()) {
            download.minecraft_dir = active.clone();
        }
        let _ = persist::save_downloader_config(&download);
        fetcher::set_speed_limit(download.max_speed);

        let _ = persist::save_online_config(&DomainOnlineConfig {
            public_nodes: self.online.nodes.clone(),
            advertise_motd: Some(self.online.broadcast.trim().to_string())
                .filter(|text| !text.is_empty()),
            nickname: Some(self.online.nickname.trim().to_string()).filter(|text| !text.is_empty()),
            allow_relay: self.online.allow_relay,
        });

        let selection = if self.jdk.auto {
            JdkSelection::Auto
        } else {
            JdkSelection::Manual {
                path: self.jdk.path.clone().unwrap_or_default(),
            }
        };
        let _ = jdk_config::save(&JdkOptions { selection });
        let _ = jdk_config::save_cache(&JdkScanCache {
            jdks: self.jdk.scanned.clone(),
        });

        let external = DomainExternalConfig {
            servers: self
                .external
                .presets
                .iter()
                .map(|server| ExternalServer {
                    label: server.label.clone(),
                    value: server.value.clone(),
                })
                .collect(),
        };
        let _ = persist::save(SECT_EXTERNAL, &external);

        let _ = persist::save_launch_options(&self.to_launch_options());
    }

    pub fn save(&self) {
        self.save_ui();
        self.save_domain();
    }
}
