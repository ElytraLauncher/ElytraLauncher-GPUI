use super::*;

impl Shell {
    pub(crate) fn build_launch_options(&self) -> LaunchOptions {
        let (auto_min, auto_max) = auto_memory_range();
        let (max_mem, min_mem) = if self.settings.launch.mem_mode == "Auto" {
            (auto_max, auto_min)
        } else {
            (
                self.settings.launch.mem_mb,
                self.settings.launch.min_mem.unwrap_or(1024),
            )
        };
        let gc = self.settings.launch.gc.as_str();
        let (gc_type, extra_gc_args) = match gc {
            "TunedG1Gc" | "tuned_g1" | "Auto" => (GcType::TunedG1Gc, Vec::new()),
            "StandardG1Gc" | "standard_g1" | "g1" => (GcType::StandardG1Gc, Vec::new()),
            "PreferZgc" | "prefer_zgc" | "zgc" => (GcType::PreferZgc, Vec::new()),
            "PreferGenerationalZgc" | "prefer_gen_zgc" | "generation_zgc" => {
                (GcType::PreferGenerationalZgc, Vec::new())
            }
            "parallel" => (GcType::Custom, vec!["-XX:+UseParallelGC".to_string()]),
            "serial" => (GcType::Custom, vec!["-XX:+UseSerialGC".to_string()]),
            _ => (GcType::Custom, Vec::new()),
        };
        let mut jvm_args = self.launch.jvm_args.clone();
        jvm_args.extend(extra_gc_args);
        LaunchOptions {
            memory: if self.settings.launch.mem_mode == "Auto" {
                MemoryMode::Auto
            } else {
                MemoryMode::Custom(max_mem)
            },
            min_memory: Some(min_mem),
            window_title: self.settings.launch.window_title.clone(),
            process_priority: match self.settings.launch.priority.as_str() {
                "low" => ProcessPriority::Low,
                "high" => ProcessPriority::High,
                "realtime" => ProcessPriority::RealTime,
                _ => ProcessPriority::Normal,
            },
            window_size: if self.settings.launch.win_mode == "Default" {
                WindowSize::Default
            } else {
                WindowSize::Custom(self.settings.launch.win_w, self.settings.launch.win_h)
            },
            disable_launch_wrapper: self.settings.launch.disable_wrapper,
            disable_lwjgl_unsafe_agent: self.settings.launch.disable_agent,
            pre_launch_memory_optimize: self.settings.launch.mem_optimize,
            use_high_performance_gpu: self.settings.launch.high_gpu,
            game_language: minecraft_languages_data::normalize_game_language(
                &self.settings.launch.game_lang,
            ),
            verify_ssl: self.settings.launch.verify_ssl,
            jvm_args,
            game_args: self.launch.game_args.clone(),
            gc_type,
            auto_tasks: to_domain_auto_tasks(&self.settings.auto_tasks),
            ..Default::default()
        }
    }

    pub(crate) fn launch_block_reason(&self, version_id: &str) -> Option<String> {
        self.install
            .tasks
            .iter()
            .find(|task| task.blocks_launch(&self.game_dir, version_id))
            .map(|task| task.title.clone())
    }

    pub(crate) fn find_installed_jdk(&self, required: u32, exact: bool) -> Option<JdkInfo> {
        let candidates = self.jdk.list.iter().filter_map(|jdk| {
            elytra_domain::util::parse_java_major(&jdk.version).map(|major| (jdk.clone(), major))
        });
        if exact {
            return candidates
                .filter(|(_, major)| *major == required)
                .map(|(jdk, _)| jdk)
                .next();
        }
        if required > 0 {
            return candidates
                .filter(|(_, major)| *major >= required)
                .min_by_key(|(_, major)| *major)
                .map(|(jdk, _)| jdk);
        }
        candidates
            .max_by_key(|(_, major)| *major)
            .map(|(jdk, _)| jdk)
    }
}
