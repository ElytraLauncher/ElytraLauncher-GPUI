use crate::app::account;
use crate::app::community::CommunityCategoryState;
use crate::app::model::versions;
use crate::app::settings::AutoTaskAction;
use crate::app::settings::download;
use crate::app::*;
use crate::platform::tray;
use crate::ui::pages::download::DownloadTab;
use elytra_domain::jdk::model::JdkInfo;

/// `Shell` 构造期的核心数据与各领域初始状态。
pub(super) struct InitData {
    pub game_dir: PathBuf,
    pub game_dir_name: String,
    pub community_searches: Vec<CommunityCategoryState>,
    pub instance_search: Entity<InputState>,
    pub detail_search: Entity<InputState>,
    pub rename_state: Entity<InputState>,
    pub add_state: Entity<InputState>,
    pub version_rename_state: Entity<InputState>,
    pub instance_server_input: Entity<InputState>,
    pub instance_port_input: Entity<InputState>,
    pub instance_launch_title_input: Entity<InputState>,
    pub instance_launch_width_input: Entity<InputState>,
    pub instance_launch_height_input: Entity<InputState>,
    pub instance_jvm_arg_input: Entity<InputState>,
    pub instance_game_arg_input: Entity<InputState>,
    pub instance_jvm_args_scroll: ScrollHandle,
    pub instance_game_args_scroll: ScrollHandle,
    pub instance_launch_mem_slider: Entity<SliderState>,
    pub cf_key_input: Entity<InputState>,
    pub world_player_search: Entity<InputState>,
    pub threads_slider: Entity<SliderState>,
    pub speed_slider: Entity<SliderState>,
    pub auto_cmd_inputs: HashMap<u64, Entity<InputState>>,
    pub auto_timeout_inputs: HashMap<u64, Entity<InputState>>,
    pub auto_worlds: Vec<String>,
    pub auto_next_step_id: u64,
    pub palette: Palette,
    pub theme_kind: ThemeKind,
    pub custom_theme_id: Option<String>,
    pub theme_mode: ThemeMode,
    pub system_dark: bool,
    pub tray_available: bool,
    pub settings: Settings,
    pub jdk_list: Vec<JdkInfo>,
    pub jdk_auto: bool,
    pub jdk_selected: Option<String>,
    pub versions: Vec<VersionEntry>,
    pub selected: Option<usize>,
    pub launch: launch::LaunchState,
    pub accounts: account::AccountState,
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
        // 与旧版 loadDirs 一致：优先恢复持久化的激活目录，失效时退回列表首项；
        // 都没有时再走 core 的平台默认目录，最后才落到配置目录（相对路径绝不能留给 UI）。
        let active = settings
            .active_dir
            .as_deref()
            .filter(|path| settings.game_dirs.iter().any(|dir| dir.path == *path));
        let game_dir = active
            .or_else(|| settings.game_dirs.first().map(|dir| dir.path.as_str()))
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("ELY_GAME_DIR").map(PathBuf::from))
            .or_else(|| {
                elytra_domain::config::game_dirs::ensure_initialized()
                    .into_iter()
                    .next()
                    .map(|dir| PathBuf::from(dir.path))
            })
            .map(|path| elytra_domain::util::resolve_game_dir(&path))
            .unwrap_or_else(|| elytra_domain::util::config_dir().join(".minecraft"));
        let game_dir_text = game_dir.display().to_string();
        settings.ensure_dir(&game_dir_text);
        settings.activate_dir(&game_dir_text);
        account::migrate_external_accounts();
        settings.save();
        download::sync(&game_dir);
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
        let add_state = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(t!("settings.version.select.renameLabel").to_string())
        });
        let version_rename_state = cx.new(|cx| {
            InputState::new(window, cx).placeholder(t!("launch.version.renameTitle").to_string())
        });
        let instance_server_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(t!("settings.version.setup.server.addressPlaceholder").to_string())
        });
        let instance_port_input =
            cx.new(|cx| InputState::new(window, cx).placeholder("25565".to_string()));
        let instance_launch_title_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(t!("settings.launch.windowTitlePlaceholder").to_string())
        });
        let instance_launch_width_input =
            cx.new(|cx| InputState::new(window, cx).placeholder("1280".to_string()));
        let instance_launch_height_input =
            cx.new(|cx| InputState::new(window, cx).placeholder("720".to_string()));
        let instance_jvm_arg_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(t!("settings.jdk.jvmArgsPlaceholder").to_string())
        });
        let instance_game_arg_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(t!("settings.jdk.gameArgsPlaceholder").to_string())
        });
        let instance_jvm_args_scroll = ScrollHandle::new();
        let instance_game_args_scroll = ScrollHandle::new();
        let cf_key_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(t!("settings.download.curseforgeKey.placeholderNone").to_string())
        });
        let world_player_search = cx.new(|cx| {
            InputState::new(window, cx).placeholder(t!("worldPreview.playerSearch").to_string())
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
        let community_searches = DownloadTab::community()
            .into_iter()
            .map(|tab| CommunityCategoryState::new(window, cx, tab))
            .collect();
        let theme_kind = settings.theme_kind();
        let tray_available = tray::available();
        let mut settings = settings;
        if !tray_available && settings.launch.close_action == "tray" {
            settings.launch.close_action = "ask".into();
            settings.save();
        }
        let theme_mode = settings.theme_mode();
        let custom_theme_id = settings.custom_theme_id().map(str::to_owned);
        let system_dark = matches!(
            window.appearance(),
            WindowAppearance::Dark | WindowAppearance::VibrantDark
        );
        let effective_mode = match theme_mode {
            ThemeMode::System => {
                if system_dark {
                    ThemeMode::Dark
                } else {
                    ThemeMode::Light
                }
            }
            mode => mode,
        };
        let palette = settings.theme_palette(effective_mode);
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
        let auto_worlds = elytra_domain::launcher::auto_tasks::backup::all_worlds(&game_dir);
        let memory_base = versions
            .first()
            .map(|version| game_dir.join("versions").join(&version.id))
            .unwrap_or_else(|| game_dir.clone());
        let (auto_min, auto_max) = auto_memory_range(&memory_base);
        let instance_launch_mem_slider = cx.new(|_| {
            SliderState::new()
                .max(auto_max.max(1024) as f32)
                .min(0.)
                .step(256.)
                .default_value((auto_min as f32, auto_max as f32))
        });
        let launch = launch::LaunchState::new(window, cx, &settings, &memory_base);
        let accounts = account::AccountState::new(window, cx, &settings);
        let tools = tools::ToolsState::new(window, cx);
        let skin = skin::SkinState::new(cx);
        let install = install::InstallState::new(window, cx);
        Self {
            game_dir,
            game_dir_name,
            community_searches,
            instance_search,
            detail_search,
            rename_state,
            add_state,
            version_rename_state,
            instance_server_input,
            instance_port_input,
            instance_launch_title_input,
            instance_launch_width_input,
            instance_launch_height_input,
            instance_jvm_arg_input,
            instance_game_arg_input,
            instance_jvm_args_scroll,
            instance_game_args_scroll,
            instance_launch_mem_slider,
            cf_key_input,
            world_player_search,
            threads_slider,
            speed_slider,
            auto_cmd_inputs,
            auto_timeout_inputs,
            auto_worlds,
            auto_next_step_id,
            palette,
            theme_kind,
            custom_theme_id,
            theme_mode,
            system_dark,
            tray_available,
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
