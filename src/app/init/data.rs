use super::*;
use crate::core::config::settings::AutoTaskAction;
use crate::core::download::{set_source_mode, set_speed_limit};
use crate::core::game::versions::scan_worlds;
use crate::core::jdk::JdkInfo;

/// `Shell` 构造期的核心数据与各领域初始状态。
pub(super) struct InitData {
    pub game_dir: PathBuf,
    pub game_dir_name: String,
    pub search_input: Entity<InputState>,
    pub instance_search: Entity<InputState>,
    pub detail_search: Entity<InputState>,
    pub rename_state: Entity<InputState>,
    pub cf_key_input: Entity<InputState>,
    pub threads_slider: Entity<SliderState>,
    pub speed_slider: Entity<SliderState>,
    pub auto_cmd_inputs: HashMap<u64, Entity<InputState>>,
    pub auto_timeout_inputs: HashMap<u64, Entity<InputState>>,
    pub auto_worlds: Vec<String>,
    pub auto_next_step_id: u64,
    pub palette: Palette,
    pub theme_kind: ThemeKind,
    pub theme_mode: ThemeMode,
    pub settings: Settings,
    pub jdk_list: Vec<JdkInfo>,
    pub jdk_auto: bool,
    pub jdk_selected: Option<String>,
    pub versions: Vec<VersionEntry>,
    pub selected: Option<usize>,
    pub launch: launch::LaunchState,
    pub accounts: accounts::AccountState,
    pub tools: tools::ToolsState,
    pub skin: skin::SkinState,
    pub install: install::InstallState,
}

impl InitData {
    pub(super) fn new(
        window: &mut Window,
        cx: &mut Context<Shell>,
        mut settings: Settings,
    ) -> Self {
        set_speed_limit(settings.download.max_speed_kb);
        set_source_mode(&settings.download.source_mode);
        let default_dir = std::env::var_os("ELY_GAME_DIR")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| std::path::PathBuf::from(DEFAULT_GAME_DIR));
        let game_dir = settings
            .active_dir
            .as_deref()
            .map(std::path::PathBuf::from)
            .unwrap_or(default_dir);
        settings.ensure_dir(&game_dir.display().to_string());
        settings.save();
        let game_dir_name = settings
            .dir_name_of(&game_dir.display().to_string())
            .map(str::to_string)
            .unwrap_or_else(|| {
                game_dir
                    .file_name()
                    .map(|s| s.to_string_lossy().into_owned())
                    .unwrap_or_default()
            });
        let rename_state = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(t!("settings.version.select.renameLabel").to_string())
        });
        let cf_key_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(t!("settings.download.curseforgeKey.placeholderNone").to_string())
        });
        let threads_slider = cx.new(|_| {
            SliderState::new()
                .max(256.)
                .min(1.)
                .step(1.)
                .default_value(settings.download.concurrency as f32)
        });
        let speed_slider = cx.new(|_| {
            SliderState::new()
                .max(10240.)
                .min(0.)
                .step(256.)
                .default_value(settings.download.max_speed_kb as f32)
        });
        let instance_search = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(t!("settings.version.select.searchPlaceholder").to_string())
        });
        let detail_search = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(t!("settings.version.setup.mods.searchPlaceholder").to_string())
        });
        let search_input = cx.new(|cx| {
            InputState::new(window, cx).placeholder(t!("community.searchPlaceholder").to_string())
        });
        let theme_kind = settings.theme_kind();
        let theme_mode = settings.theme_mode();
        let palette = *theme_kind.palette(theme_mode);
        let versions = versions::scan_versions(&game_dir);
        let selected = (!versions.is_empty()).then_some(0);
        let jdk_list = settings.jdk.scanned.clone();
        let jdk_auto = settings.jdk.auto;
        let jdk_selected = settings.jdk.path.clone();
        let mut auto_tasks = settings.auto_tasks.clone();
        let mut auto_next_step_id = 1u64;
        let mut auto_cmd_inputs: HashMap<u64, Entity<InputState>> = HashMap::new();
        let mut auto_timeout_inputs: HashMap<u64, Entity<InputState>> = HashMap::new();
        for phase in 0..3 {
            for step in auto_tasks.phase_mut(phase).iter_mut() {
                if step.id == 0 {
                    step.id = auto_next_step_id;
                    auto_next_step_id += 1;
                }
                if let AutoTaskAction::Command {
                    command,
                    timeout_secs,
                } = &step.action
                {
                    let id = step.id;
                    let command = command.clone();
                    let timeout = *timeout_secs;
                    auto_cmd_inputs.insert(
                        id,
                        cx.new(|cx| InputState::new(window, cx).default_value(command)),
                    );
                    auto_timeout_inputs.insert(
                        id,
                        cx.new(|cx| InputState::new(window, cx).default_value(timeout.to_string())),
                    );
                }
            }
        }
        settings.auto_tasks = auto_tasks;
        settings.save();
        let auto_worlds = scan_worlds(&game_dir);
        let launch = launch::LaunchState::new(window, cx, &settings);
        let accounts = accounts::AccountState::new(window, cx, &settings);
        let tools = tools::ToolsState::new(window, cx);
        let skin = skin::SkinState::new(cx);
        let install = install::InstallState::new(window, cx);
        Self {
            game_dir,
            game_dir_name,
            search_input,
            instance_search,
            detail_search,
            rename_state,
            cf_key_input,
            threads_slider,
            speed_slider,
            auto_cmd_inputs,
            auto_timeout_inputs,
            auto_worlds,
            auto_next_step_id,
            palette,
            theme_kind,
            theme_mode,
            settings,
            jdk_list,
            jdk_auto,
            jdk_selected,
            versions,
            selected,
            launch,
            accounts,
            tools,
            skin,
            install,
        }
    }
}
