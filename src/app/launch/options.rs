use super::*;

impl Shell {
    pub(crate) fn build_launch_options(&self) -> LaunchOptions {
        let mut options = self.settings.to_launch_options();
        options.jvm_args = self.launch.jvm_args.clone();
        options.game_args = self.launch.game_args.clone();
        if matches!(options.memory, MemoryMode::Custom(_)) {
            options.min_memory = Some(options.min_memory.unwrap_or(1024));
        }
        options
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
