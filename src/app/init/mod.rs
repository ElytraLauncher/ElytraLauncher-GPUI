mod assemble;
mod data;
mod subscriptions;

use super::*;

impl Shell {
    pub(crate) fn new(window: &mut Window, cx: &mut Context<Self>, settings: Settings) -> Self {
        let data = data::InitData::new(window, cx, settings);
        let mut shell = data.into_shell(cx);
        crate::ui::theme::kit::sync(&shell.palette, shell.effective_theme_mode(), cx);
        shell.wire_subscriptions(window, cx);
        shell.after_mount(cx);
        shell
    }

    fn after_mount(&mut self, cx: &mut Context<Self>) {
        self.rebuild_flat_image();
        self.refresh_launch_items();
        self.load_vanilla_list(cx);
    }
}
