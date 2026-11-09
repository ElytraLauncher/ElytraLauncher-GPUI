//! 应用主体：状态、导航与页面组合。

use std::collections::HashMap;
use std::sync::Arc;

use gpui_kit::assets::IconName;
use gpui_kit::component::input::{InputEvent, InputState, TextareaState};
use gpui_kit::*;
use rust_i18n::t;

use crate::accounts::OfflineAccounts;
use crate::avatar::steve_avatar;
use crate::settings::Settings;
use crate::theme::*;
use crate::ui::motion::HoverState;
use crate::versions::{self, VersionEntry};

/// 探针默认游戏目录；正式化后改读配置。
pub(crate) const DEFAULT_GAME_DIR: &str = r"C:\environment\.minecraft";

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum AuthMode {
    Premium,
    Offline,
    External,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Nav {
    Launch,
    Download,
    Tasks,
    Settings,
}

impl Nav {
    pub(crate) fn all() -> [Nav; 4] {
        [Nav::Launch, Nav::Download, Nav::Tasks, Nav::Settings]
    }

    pub(crate) fn label(self) -> String {
        match self {
            Nav::Launch => t!("nav.launch").to_string(),
            Nav::Download => t!("nav.download").to_string(),
            Nav::Tasks => t!("nav.downloadDetail").to_string(),
            Nav::Settings => t!("nav.settings").to_string(),
        }
    }

    pub(crate) fn icon(self) -> IconName {
        match self {
            Nav::Launch => IconName::Play,
            Nav::Download => IconName::Download,
            Nav::Tasks => IconName::ListChecks,
            Nav::Settings => IconName::Settings,
        }
    }
}

pub(crate) struct Shell {
    pub(crate) active: Nav,
    pub(crate) palette: Palette,
    pub(crate) theme_kind: ThemeKind,
    pub(crate) auth_mode: AuthMode,
    pub(crate) offline: OfflineAccounts,
    pub(crate) offline_input: Entity<InputState>,
    pub(crate) offline_open: bool,
    pub(crate) offline_focused: bool,
    pub(crate) offline_focus_key: u64,
    pub(crate) chevron_key: u64,
    pub(crate) hover_states: HashMap<SharedString, HoverState>,
    pub(crate) avatar: Option<Arc<RenderImage>>,
    pub(crate) settings: Settings,
    pub(crate) versions: Vec<VersionEntry>,
    pub(crate) sys_log: Vec<String>,
    pub(crate) selected: Option<usize>,
    pub(crate) last_action: String,
    pub(crate) ime_input: Entity<InputState>,
    pub(crate) ime_textarea: Entity<TextareaState>,
    pub(crate) ime_log: Vec<String>,
    pub(crate) _subs: Vec<Subscription>,
}

impl Shell {
    pub(crate) fn new(window: &mut Window, cx: &mut Context<Self>, settings: Settings) -> Self {
        let ime_input = cx.new(|cx| {
            InputState::new(window, cx).placeholder(t!("probe.ime.singlePlaceholder").to_string())
        });
        let ime_textarea = cx.new(|cx| {
            TextareaState::new(window, cx)
                .rows(4)
                .placeholder(t!("probe.ime.multiPlaceholder").to_string())
        });

        let game_dir = std::env::var_os("ELY_GAME_DIR")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| std::path::PathBuf::from(DEFAULT_GAME_DIR));
        let theme_kind = settings.theme_kind();
        let palette = *theme_kind.palette();
        let offline = OfflineAccounts::load();
        let offline_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(t!("launch.auth.usernamePlaceholder").to_string())
        });
        let avatar = steve_avatar();
        let versions = versions::scan_versions(&game_dir);
        let selected = (!versions.is_empty()).then_some(0);

        let mut subs = Vec::new();
        subs.push(cx.subscribe_in(
            &offline_input,
            window,
            |this, _, event: &InputEvent, _, cx| {
                match event {
                    InputEvent::Focus => {
                        this.offline_focused = true;
                        this.offline_focus_key += 1;
                    }
                    InputEvent::Blur => {
                        this.offline_focused = false;
                        this.offline_focus_key += 1;
                    }
                    _ => return,
                }
                cx.notify();
            },
        ));
        subs.push(cx.subscribe_in(
            &ime_input,
            window,
            |this, state, event: &InputEvent, _, cx| {
                let value = state.read(cx).value();
                match event {
                    InputEvent::Change => this
                        .ime_log
                        .push(t!("probe.ime.singleChange", value = value).to_string()),
                    InputEvent::Focus => this.ime_log.push(t!("probe.ime.singleFocus").to_string()),
                    InputEvent::Blur => this.ime_log.push(t!("probe.ime.singleBlur").to_string()),
                    InputEvent::PressEnter { secondary, shift } => this.ime_log.push(
                        t!(
                            "probe.ime.singleEnter",
                            secondary = secondary,
                            shift = shift
                        )
                        .to_string(),
                    ),
                }
                if this.ime_log.len() > 12 {
                    this.ime_log.drain(..this.ime_log.len() - 12);
                }
                cx.notify();
            },
        ));
        subs.push(cx.subscribe_in(
            &ime_textarea,
            window,
            |this, state, event: &InputEvent, _, cx| {
                let value = state.read(cx).value();
                match event {
                    InputEvent::Change => this
                        .ime_log
                        .push(t!("probe.ime.multiChange", value = value).to_string()),
                    InputEvent::Focus => this.ime_log.push(t!("probe.ime.multiFocus").to_string()),
                    InputEvent::Blur => this.ime_log.push(t!("probe.ime.multiBlur").to_string()),
                    InputEvent::PressEnter { secondary, shift } => this.ime_log.push(
                        t!("probe.ime.multiEnter", secondary = secondary, shift = shift)
                            .to_string(),
                    ),
                }
                if this.ime_log.len() > 12 {
                    this.ime_log.drain(..this.ime_log.len() - 12);
                }
                cx.notify();
            },
        ));

        Self {
            active: Nav::Launch,
            palette,
            theme_kind,
            auth_mode: AuthMode::Offline,
            offline,
            offline_input,
            offline_open: false,
            offline_focused: false,
            offline_focus_key: 0,
            chevron_key: 0,
            hover_states: HashMap::new(),
            avatar,
            settings,
            versions,
            selected,
            sys_log: Vec::new(),
            last_action: String::new(),
            ime_input,
            ime_textarea,
            ime_log: Vec::new(),
            _subs: subs,
        }
    }

    pub(crate) fn apply_theme(&mut self, kind: ThemeKind, cx: &mut Context<Self>) {
        self.theme_kind = kind;
        self.settings.set_theme(kind);
        self.settings.save();
        let from = self.palette;
        let to = *kind.palette();
        cx.spawn(async move |this, cx| {
            let start = std::time::Instant::now();
            let duration = motion::SLOW.as_secs_f32();
            loop {
                let progress = (start.elapsed().as_secs_f32() / duration).min(1.0);
                let eased = motion::ease(progress);
                let alive = this
                    .update(cx, |this, cx| {
                        this.palette = lerp_palette(&from, &to, eased);
                        cx.notify();
                    })
                    .is_ok();
                if !alive || progress >= 1.0 {
                    break;
                }
                cx.background_executor()
                    .timer(std::time::Duration::from_millis(16))
                    .await;
            }
        })
        .detach();
    }

    pub(crate) fn content(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let body = match self.active {
            Nav::Launch => self.version_detail(),
            Nav::Settings => div()
                .flex()
                .flex_col()
                .gap(px(16.))
                .child(self.language_row(cx))
                .child(self.theme_row(cx))
                .child(self.ime_probe())
                .child(self.system_probe(cx))
                .into_any_element(),
            _ => div()
                .flex()
                .flex_col()
                .gap(px(16.))
                .child(self.placeholder_card(
                    t!("placeholder.content").to_string(),
                    t!("placeholder.pending").to_string(),
                ))
                .into_any_element(),
        };

        div()
            .flex()
            .flex_1()
            .min_h_0()
            .child(
                div()
                    .w(px(WINDOW_W * 0.35))
                    .min_w(px(280.))
                    .h_full()
                    .flex()
                    .flex_col()
                    .bg(rgb(self.palette.surface_card))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, _, window, cx| {
                            if this.offline_open {
                                this.offline_open = false;
                                this.chevron_key += 1;
                            }
                            window.blur(cx);
                            cx.notify();
                        }),
                    )
                    .border_r_1()
                    .border_color(rgb(self.palette.border_default))
                    .p(px(20.))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(16.))
                            .flex_1()
                            .child(self.account_card(cx))
                            .child(self.launch_area(cx)),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_1()
                    .h_full()
                    .bg(rgb(self.palette.surface_page))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, _, window, cx| {
                            if this.offline_open {
                                this.offline_open = false;
                                this.chevron_key += 1;
                            }
                            window.blur(cx);
                            cx.notify();
                        }),
                    )
                    .p(px(24.))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(16.))
                            .child(self.section_title(match self.active {
                                Nav::Launch => t!("launch.detail").to_string(),
                                Nav::Download => t!("nav.download").to_string(),
                                Nav::Tasks => t!("nav.downloadDetail").to_string(),
                                Nav::Settings => t!("settings.title").to_string(),
                            }))
                            .child(div().child(body).with_animation(
                                SharedString::from(format!("page-{}", self.active as u8)),
                                Animation::new(motion::NORMAL).with_easing(motion::ease),
                                |el, delta| el.opacity(delta),
                            )),
                    ),
            )
    }

    pub(crate) fn push_sys_log(&mut self, line: String) {
        self.sys_log.push(line);
        if self.sys_log.len() > 8 {
            self.sys_log.drain(..self.sys_log.len() - 8);
        }
    }

    pub(crate) fn section_title(&self, text: impl Into<SharedString>) -> impl IntoElement {
        div()
            .text_size(px(16.))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(rgb(self.palette.text_primary))
            .child(text.into())
    }

    pub(crate) fn placeholder_card(
        &self,
        title: impl Into<SharedString>,
        hint: impl Into<SharedString>,
    ) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .gap(px(4.))
            .p(px(14.))
            .rounded(px(8.))
            .bg(rgb(self.palette.surface_card))
            .border_1()
            .border_color(rgb(self.palette.border_default))
            .shadow_sm()
            .child(
                div()
                    .text_size(px(14.))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(rgb(self.palette.text_primary))
                    .child(title.into()),
            )
            .child(
                div()
                    .text_size(px(12.))
                    .text_color(rgb(self.palette.text_tertiary))
                    .child(hint.into()),
            )
    }
}

impl Render for Shell {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .size_full()
            .bg(rgb(self.palette.surface_page))
            .text_color(rgb(self.palette.text_secondary))
            .child(self.titlebar(cx))
            .child(self.content(cx))
    }
}
