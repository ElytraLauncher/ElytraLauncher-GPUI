#![windows_subsystem = "windows"]

//! 主界面骨架：无边框窗口 + 自绘标题栏 + 左右分栏。
//! 视觉 token 对齐 Elytra 的 App.vue（Grass 主题）。

mod settings;
mod system;
mod versions;

use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::input::{Input, InputEvent, InputState, Textarea, TextareaState};
use gpui_kit::*;
use rust_i18n::t;
use settings::Settings;
use versions::{VersionEntry, loader_title};

rust_i18n::i18n!("locales", fallback = "zh-CN");

const TITLEBAR_H: f32 = 48.0;
const WINDOW_W: f32 = 1008.0;
const WINDOW_H: f32 = 648.0;

const BRAND: u32 = 0x059669;
const BRAND_DARK: u32 = 0x047857;
const BRAND_LIGHT: u32 = 0x10B981;
const SURFACE_PAGE: u32 = 0xF2F6F3;
const SURFACE_CARD: u32 = 0xFFFFFF;
const BORDER_DEFAULT: u32 = 0xDFE5E1;
const TEXT_PRIMARY: u32 = 0x1F2937;
const TEXT_SECONDARY: u32 = 0x6B7280;
const TEXT_TERTIARY: u32 = 0x9CA3AF;

/// 探针默认游戏目录；正式化后改读配置。
const DEFAULT_GAME_DIR: &str = r"C:\environment\.minecraft";

#[derive(Clone, Copy, PartialEq, Eq)]
enum Nav {
    Launch,
    Download,
    Tasks,
    Settings,
}

impl Nav {
    fn all() -> [Nav; 4] {
        [Nav::Launch, Nav::Download, Nav::Tasks, Nav::Settings]
    }

    fn label(self) -> String {
        match self {
            Nav::Launch => t!("nav.launch").to_string(),
            Nav::Download => t!("nav.download").to_string(),
            Nav::Tasks => t!("nav.downloadDetail").to_string(),
            Nav::Settings => t!("nav.settings").to_string(),
        }
    }

    fn icon(self) -> &'static str {
        match self {
            Nav::Launch => "▶",
            Nav::Download => "↓",
            Nav::Tasks => "☰",
            Nav::Settings => "⚙",
        }
    }
}

struct Shell {
    active: Nav,
    settings: Settings,
    versions: Vec<VersionEntry>,
    sys_log: Vec<String>,
    selected: Option<usize>,
    last_action: String,
    ime_input: Entity<InputState>,
    ime_textarea: Entity<TextareaState>,
    ime_log: Vec<String>,
    _subs: Vec<Subscription>,
}

impl Shell {
    fn new(window: &mut Window, cx: &mut Context<Self>, settings: Settings) -> Self {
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
        let versions = versions::scan_versions(&game_dir);
        let selected = (!versions.is_empty()).then_some(0);

        let mut subs = Vec::new();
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

    fn titlebar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .items_center()
            .h(px(TITLEBAR_H))
            .px(px(12.))
            .gap(px(16.))
            .bg(linear_gradient(
                135.0,
                LinearColorStop {
                    color: rgb(BRAND).into(),
                    percentage: 0.0,
                },
                LinearColorStop {
                    color: rgb(BRAND_LIGHT).into(),
                    percentage: 1.0,
                },
            ))
            .shadow_sm()
            .window_control_area(WindowControlArea::Drag)
            .on_mouse_down(MouseButton::Left, |_, window, _| window.start_window_move())
            .child(
                div()
                    .flex()
                    .items_center()
                    .px(px(10.))
                    .h(px(30.))
                    .rounded(px(6.))
                    .bg(rgba(0xFFFFFFF2))
                    .child(
                        div()
                            .text_size(px(18.))
                            .font_weight(FontWeight::BOLD)
                            .text_color(rgb(BRAND_DARK))
                            .child("Elytra"),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_1()
                    .items_center()
                    .justify_center()
                    .gap(px(4.))
                    .children(Nav::all().map(|nav| Self::nav_item(nav, self.active == nav, &*cx))),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(4.))
                    .child(Self::window_button("—", false, cx))
                    .child(Self::window_button("✕", true, cx)),
            )
    }

    fn nav_item(nav: Nav, active: bool, cx: &Context<Self>) -> impl IntoElement {
        div()
            .id(nav.label())
            .flex()
            .items_center()
            .gap(px(6.))
            .px(px(14.))
            .py(px(6.))
            .rounded(px(6.))
            .cursor_pointer()
            .text_size(px(13.))
            .font_weight(FontWeight::MEDIUM)
            .text_color(if active {
                rgba(0xFFFFFFFF)
            } else {
                rgba(0xFFFFFFB3)
            })
            .bg(if active {
                rgba(0xFFFFFF38)
            } else {
                rgba(0x00000000)
            })
            .hover(|style| style.bg(rgba(0xFFFFFF24)))
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_click(cx.listener(move |this, _, _, cx| {
                this.active = nav;
                cx.notify();
            }))
            .child(div().text_size(px(12.)).child(nav.icon()))
            .child(nav.label())
    }

    fn window_button(symbol: &'static str, close: bool, cx: &Context<Self>) -> impl IntoElement {
        div()
            .id(symbol)
            .flex()
            .items_center()
            .justify_center()
            .size(px(30.))
            .rounded(px(6.))
            .cursor_pointer()
            .text_size(px(13.))
            .text_color(rgba(0xFFFFFFA6))
            .hover(move |style| {
                if close {
                    style.bg(rgba(0xFFFFFF3D)).text_color(rgba(0xFFFFFFFF))
                } else {
                    style.bg(rgba(0xFFFFFF29)).text_color(rgba(0xFFFFFFFF))
                }
            })
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_click(cx.listener(move |_, _, window, cx| {
                if close {
                    cx.quit();
                } else {
                    window.minimize_window();
                }
            }))
            .child(symbol)
    }

    fn content(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let body = match self.active {
            Nav::Launch => div()
                .flex()
                .flex_col()
                .gap(px(16.))
                .child(self.version_detail())
                .child(self.launch_row(cx))
                .into_any_element(),
            Nav::Settings => div()
                .flex()
                .flex_col()
                .gap(px(16.))
                .child(self.language_row(cx))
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
                    .bg(rgb(SURFACE_CARD))
                    .border_r_1()
                    .border_color(rgb(BORDER_DEFAULT))
                    .p(px(20.))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(16.))
                            .child(self.section_title(t!("nav.launch").to_string()))
                            .child(self.placeholder_card(
                                t!("launch.account").to_string(),
                                t!("launch.accountHint").to_string(),
                            ))
                            .child(self.version_list(cx))
                            .child(self.placeholder_card(
                                t!("launch.online").to_string(),
                                t!("launch.onlineHint").to_string(),
                            )),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_1()
                    .h_full()
                    .bg(rgb(SURFACE_PAGE))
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
                            .child(body),
                    ),
            )
    }

    fn version_list(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let versions = self.versions.clone();
        let selected = self.selected;
        let cx_ref = &*cx;
        div()
            .flex()
            .flex_col()
            .gap(px(8.))
            .p(px(12.))
            .rounded(px(8.))
            .bg(rgb(SURFACE_CARD))
            .border_1()
            .border_color(rgb(BORDER_DEFAULT))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .text_size(px(14.))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(rgb(TEXT_PRIMARY))
                            .child(t!("launch.version").to_string()),
                    )
                    .child(
                        div()
                            .text_size(px(11.))
                            .text_color(rgb(TEXT_TERTIARY))
                            .child(t!("launch.versionCount", count = versions.len()).to_string()),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .max_h(px(210.))
                    .children(versions.into_iter().enumerate().map(move |(i, v)| {
                        let active = selected == Some(i);
                        let id = v.id.clone();
                        div()
                            .id(SharedString::from(format!("version-{i}")))
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap(px(8.))
                            .px(px(10.))
                            .py(px(7.))
                            .rounded(px(6.))
                            .cursor_pointer()
                            .bg(if active {
                                rgba(0x0596691A)
                            } else {
                                rgba(0x00000000)
                            })
                            .hover(|style| style.bg(rgba(0x0F172A0D)))
                            .on_click(cx_ref.listener(move |this, _, _, cx| {
                                this.selected = Some(i);
                                this.last_action = t!("launch.selected", name = id).to_string();
                                cx.notify();
                            }))
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .min_w_0()
                                    .child(
                                        div()
                                            .text_size(px(13.))
                                            .text_color(rgb(TEXT_PRIMARY))
                                            .child(v.id.clone()),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(11.))
                                            .text_color(rgb(TEXT_TERTIARY))
                                            .child(format!(
                                                "{} · {}",
                                                loader_title(&v.loader),
                                                v.mc_version
                                            )),
                                    ),
                            )
                            .child(
                                div()
                                    .text_size(px(10.))
                                    .text_color(if v.has_json {
                                        rgb(0x10B981)
                                    } else {
                                        rgb(0xE5484D)
                                    })
                                    .child(if v.has_json {
                                        t!("launch.jsonReady").to_string()
                                    } else {
                                        t!("launch.jsonMissing").to_string()
                                    }),
                            )
                    })),
            )
    }

    fn version_detail(&self) -> AnyElement {
        let Some(v) = self.selected.and_then(|i| self.versions.get(i)) else {
            return div()
                .p(px(14.))
                .rounded(px(8.))
                .bg(rgb(SURFACE_CARD))
                .border_1()
                .border_color(rgb(BORDER_DEFAULT))
                .text_size(px(13.))
                .text_color(rgb(TEXT_TERTIARY))
                .child(t!("launch.noSelection").to_string())
                .into_any_element();
        };

        div()
            .flex()
            .flex_col()
            .gap(px(10.))
            .p(px(14.))
            .rounded(px(8.))
            .bg(rgb(SURFACE_CARD))
            .border_1()
            .border_color(rgb(BORDER_DEFAULT))
            .child(
                div()
                    .text_size(px(18.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(TEXT_PRIMARY))
                    .child(v.id.clone()),
            )
            .child(self.kv(t!("launch.mcVersion").to_string(), v.mc_version.clone()))
            .child(self.kv(
                t!("launch.loader").to_string(),
                format!("{} {}", loader_title(&v.loader), v.loader_version),
            ))
            .child(self.kv(
                t!("launch.versionJson").to_string(),
                if v.has_json {
                    t!("launch.jsonReady").to_string()
                } else {
                    t!("launch.jsonMissing").to_string()
                },
            ))
            .into_any_element()
    }

    fn kv(&self, label: impl Into<SharedString>, value: impl Into<String>) -> impl IntoElement {
        div()
            .flex()
            .items_center()
            .justify_between()
            .child(
                div()
                    .text_size(px(12.))
                    .text_color(rgb(TEXT_SECONDARY))
                    .child(label.into()),
            )
            .child(
                div()
                    .text_size(px(12.))
                    .text_color(rgb(TEXT_PRIMARY))
                    .child(value.into()),
            )
    }

    fn launch_row(&self, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .items_center()
            .gap(px(12.))
            .child(
                Button::new("launch")
                    .primary()
                    .label(match self.selected {
                        Some(i) => format!("{} {}", t!("launch.start"), self.versions[i].id),
                        None => t!("launch.start").to_string(),
                    })
                    .on_click(cx.listener(|this, _, _, cx| {
                        if let Some(v) = this.selected.and_then(|i| this.versions.get(i)) {
                            this.last_action =
                                t!("launch.launchPlaceholder", name = v.id).to_string();
                            cx.notify();
                        }
                    })),
            )
            .child(
                div()
                    .text_size(px(12.))
                    .text_color(rgb(TEXT_TERTIARY))
                    .child(self.last_action.clone()),
            )
    }

    fn language_row(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let current = self.settings.locale().to_string();
        div()
            .flex()
            .items_center()
            .justify_between()
            .p(px(14.))
            .rounded(px(8.))
            .bg(rgb(SURFACE_CARD))
            .border_1()
            .border_color(rgb(BORDER_DEFAULT))
            .child(
                div()
                    .text_size(px(13.))
                    .text_color(rgb(TEXT_PRIMARY))
                    .child(t!("settings.language").to_string()),
            )
            .child(
                div()
                    .flex()
                    .gap(px(6.))
                    .child(
                        Button::new("lang-zh")
                            .label(t!("settings.languageZh").to_string())
                            .on_click(cx.listener(|this, _, _, cx| {
                                rust_i18n::set_locale("zh-CN");
                                this.settings.set_locale("zh-CN");
                                this.settings.save();
                                cx.notify();
                            })),
                    )
                    .child(
                        Button::new("lang-en")
                            .label(t!("settings.languageEn").to_string())
                            .on_click(cx.listener(|this, _, _, cx| {
                                rust_i18n::set_locale("en-US");
                                this.settings.set_locale("en-US");
                                this.settings.save();
                                cx.notify();
                            })),
                    )
                    .child(
                        div()
                            .text_size(px(11.))
                            .text_color(rgb(TEXT_TERTIARY))
                            .child(current),
                    ),
            )
    }

    fn push_sys_log(&mut self, line: String) {
        self.sys_log.push(line);
        if self.sys_log.len() > 8 {
            self.sys_log.drain(..self.sys_log.len() - 8);
        }
    }

    fn system_probe(&self, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .gap(px(10.))
            .p(px(14.))
            .rounded(px(8.))
            .bg(rgb(SURFACE_CARD))
            .border_1()
            .border_color(rgb(BORDER_DEFAULT))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .text_size(px(14.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(TEXT_PRIMARY))
                            .child(t!("probe.system.title").to_string()),
                    )
                    .child(
                        div()
                            .text_size(px(11.))
                            .text_color(rgb(TEXT_TERTIARY))
                            .child(t!("probe.system.singleInstance").to_string()),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(px(6.))
                    .child(self.sys_path_button(t!("probe.system.pickFile").to_string(), false, cx))
                    .child(self.sys_path_button(
                        t!("probe.system.pickFolder").to_string(),
                        true,
                        cx,
                    ))
                    .child(
                        Button::new("sys-url")
                            .label(t!("probe.system.openUrl").to_string())
                            .on_click(cx.listener(|this, _, _, cx| {
                                cx.open_url("https://github.com/zed-industries/zed");
                                this.push_sys_log(t!("probe.system.openedUrl").to_string());
                                cx.notify();
                            })),
                    )
                    .child(
                        Button::new("sys-notify")
                            .label(t!("probe.system.notify").to_string())
                            .on_click(cx.listener(|this, _, _, cx| {
                                cx.show_system_notification(SystemNotification {
                                    tag: "elytra-probe".into(),
                                    title: t!("probe.system.notificationTitle").to_string().into(),
                                    body: t!("probe.system.notificationBody").to_string().into(),
                                    actions: Vec::new(),
                                });
                                this.push_sys_log(t!("probe.system.notified").to_string());
                                cx.notify();
                            })),
                    )
                    .child(
                        Button::new("sys-copy")
                            .label(t!("probe.system.copy").to_string())
                            .on_click(cx.listener(|this, _, _, cx| {
                                cx.write_to_clipboard(ClipboardItem::new_string(
                                    "elytra-gpui clipboard ok".to_string(),
                                ));
                                this.push_sys_log(t!("probe.system.copied").to_string());
                                cx.notify();
                            })),
                    )
                    .child(
                        Button::new("sys-paste")
                            .label(t!("probe.system.readClipboard").to_string())
                            .on_click(cx.listener(|this, _, _, cx| {
                                let text = cx
                                    .read_from_clipboard()
                                    .and_then(|item| item.text())
                                    .unwrap_or_default();
                                this.push_sys_log(
                                    t!("probe.system.clipboard", text = text).to_string(),
                                );
                                cx.notify();
                            })),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .text_size(px(11.))
                    .text_color(rgb(TEXT_TERTIARY))
                    .children(
                        self.sys_log
                            .iter()
                            .rev()
                            .take(6)
                            .map(|line| div().child(line.clone())),
                    ),
            )
    }

    fn sys_path_button(
        &self,
        label: String,
        directories: bool,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        Button::new(if directories {
            "pick-folder"
        } else {
            "pick-file"
        })
        .label(label.clone())
        .on_click(cx.listener(move |_this, _, _, cx| {
            let label = label.clone();
            let rx = cx.prompt_for_paths(PathPromptOptions {
                files: !directories,
                directories,
                multiple: false,
                prompt: None,
            });
            cx.spawn(async move |this, cx| match rx.await {
                Ok(Ok(Some(paths))) => {
                    let text = paths
                        .iter()
                        .map(|p| p.display().to_string())
                        .collect::<Vec<_>>()
                        .join(", ");
                    let _ = this.update(cx, |this, cx| {
                        this.push_sys_log(
                            t!("probe.system.picked", label = label, path = text).to_string(),
                        );
                        cx.notify();
                    });
                }
                Ok(Ok(None)) => {
                    let _ = this.update(cx, |this, cx| {
                        this.push_sys_log(t!("probe.system.cancelled", label = label).to_string());
                        cx.notify();
                    });
                }
                Ok(Err(error)) => {
                    let _ = this.update(cx, |this, cx| {
                        this.push_sys_log(
                            t!("probe.system.failed", label = label, error = error).to_string(),
                        );
                        cx.notify();
                    });
                }
                Err(_) => {}
            })
            .detach();
        }))
    }

    fn ime_probe(&self) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .gap(px(10.))
            .p(px(14.))
            .rounded(px(8.))
            .bg(rgb(SURFACE_CARD))
            .border_1()
            .border_color(rgb(BORDER_DEFAULT))
            .child(
                div()
                    .text_size(px(14.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(TEXT_PRIMARY))
                    .child(t!("probe.ime.title").to_string()),
            )
            .child(Input::new(&self.ime_input))
            .child(Textarea::new(&self.ime_textarea).h(px(110.)))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .text_size(px(11.))
                    .text_color(rgb(TEXT_TERTIARY))
                    .children(
                        self.ime_log
                            .iter()
                            .rev()
                            .take(6)
                            .map(|line| div().child(line.clone())),
                    ),
            )
    }

    fn section_title(&self, text: impl Into<SharedString>) -> impl IntoElement {
        div()
            .text_size(px(16.))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(rgb(TEXT_PRIMARY))
            .child(text.into())
    }

    fn placeholder_card(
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
            .bg(rgb(SURFACE_CARD))
            .border_1()
            .border_color(rgb(BORDER_DEFAULT))
            .shadow_sm()
            .child(
                div()
                    .text_size(px(14.))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(rgb(TEXT_PRIMARY))
                    .child(title.into()),
            )
            .child(
                div()
                    .text_size(px(12.))
                    .text_color(rgb(TEXT_TERTIARY))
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
            .bg(rgb(SURFACE_PAGE))
            .text_color(rgb(TEXT_SECONDARY))
            .child(self.titlebar(cx))
            .child(self.content(cx))
    }
}

fn main() {
    let settings = Settings::load();
    let locale = settings.locale().to_string();
    rust_i18n::set_locale(&locale);

    if !system::acquire_single_instance("elytra-gpui-probe") {
        system::focus_existing_window(system::WINDOW_TITLE);
        std::process::exit(0);
    }

    application().with_assets(assets::Assets).run(|cx| {
        init(cx);
        cx.set_app_identity("xyz.bridgefish.elytra.probe", "Elytra Probe");
        let options = WindowOptions {
            titlebar: Some(TitlebarOptions {
                title: Some(system::WINDOW_TITLE.into()),
                appears_transparent: true,
                ..Default::default()
            }),
            window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                None,
                size(px(WINDOW_W), px(WINDOW_H)),
                cx,
            ))),
            is_resizable: false,
            is_movable: true,
            is_minimizable: true,
            app_owns_titlebar_drag: true,
            ..Default::default()
        };
        open_window(options, cx, |window, cx| {
            cx.new(|cx| Shell::new(window, cx, settings))
        })
        .expect("Failed to open window");
    });
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    #[test]
    fn no_bare_chinese_in_sources() {
        fn scan(dir: &Path, out: &mut Vec<String>) {
            let Ok(entries) = std::fs::read_dir(dir) else {
                return;
            };
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() {
                    scan(&path, out);
                    continue;
                }
                if path.extension().and_then(|ext| ext.to_str()) != Some("rs") {
                    continue;
                }
                let Ok(text) = std::fs::read_to_string(&path) else {
                    continue;
                };
                for (index, line) in text.lines().enumerate() {
                    if line.trim_start().starts_with("#[cfg(test)]") {
                        break;
                    }
                    let code = line.split("//").next().unwrap_or("");
                    if code.chars().any(|c| ('\u{4e00}'..='\u{9fff}').contains(&c)) {
                        out.push(format!("{}:{}: {}", path.display(), index + 1, line.trim()));
                    }
                }
            }
        }

        let mut hits = Vec::new();
        scan(
            &Path::new(env!("CARGO_MANIFEST_DIR")).join("src"),
            &mut hits,
        );
        assert!(
            hits.is_empty(),
            "发现裸中文文案，请改走 t!()：\n{}",
            hits.join("\n")
        );
    }
}
