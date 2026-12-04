pub(crate) mod window;

mod assemble;
mod data;
mod subscriptions;

use crate::app::*;
use crate::ui::theme::kit;

impl Shell {
    pub(crate) fn new(window: &mut Window, cx: &mut Context<Self>, settings: Settings) -> Self {
        let data = data::InitData::new(window, cx, settings);
        let mut shell = data.into_shell(cx);
        kit::sync(&shell.theme.palette, shell.effective_theme_mode(), cx);
        shell.wire_subscriptions(window, cx);
        shell.after_mount(cx);
        shell
    }

    fn after_mount(&mut self, cx: &mut Context<Self>) {
        self.install_game_dir_watch(cx);
        self.rebuild_flat_image();
        self.refresh_premium_avatar(cx);
        if self.accounts.auth_mode == AuthMode::External {
            self.refresh_external_avatar(cx);
        }
        if self.active == Nav::Skins {
            self.open_skins(cx);
        }
        self.refresh_launch_items();
        self.watch_task_failures(cx);
        self.watch_tray_requests(cx);
        self.install_online_consumer(cx);
        self.load_interrupted_tasks(cx);
        if self.instance.detail {
            self.refresh_detail_items();
            if let Some(version_id) = self.current_version_id() {
                self.load_instance_file_details(&version_id, "mods", false, cx);
            }
        }
        self.load_vanilla_list(cx);
        self.install_seedmap_consumers(cx);
        self.install_worldmap_consumers(cx);
        self.check_launcher_update(cx);
    }
}
