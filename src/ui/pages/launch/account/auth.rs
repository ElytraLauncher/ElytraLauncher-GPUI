use super::*;

impl Shell {
    pub(crate) fn auth_tab(
        &self,
        mode: AuthMode,
        icon: IconName,
        label: String,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let active = self.accounts.auth_mode == mode;
        let element = tab_with_icon(
            self,
            SharedString::from(format!("auth-tab-{}", mode as u8)),
            icon,
            label,
            active,
            cx,
        )
        .py(px(spacing::N6))
        .rounded(px(radius::SM))
        .border_color(rgba(color::TRANSPARENT))
        .text_size(px(font::BASE));
        on_activate(element, cx, move |this, _, cx| {
            this.accounts.auth_mode = mode;
            this.settings.auth_mode = Some(
                match mode {
                    AuthMode::Premium => "premium",
                    AuthMode::Offline => "offline",
                    AuthMode::External => "external",
                }
                .to_string(),
            );
            this.settings.save();
            match mode {
                AuthMode::Premium => this.refresh_premium_avatar(cx),
                AuthMode::External => this.refresh_external_avatar(cx),
                AuthMode::Offline => {}
            }
            if this.accounts.offline_open {
                this.close_offline(cx);
            }
            this.accounts.offline_focused = false;
            // 重新挂载离线输入框时复位焦点动画，避免首次渲染播放一次淡出
            this.accounts.offline_focus_key = 0;
            cx.notify();
        })
    }
}
