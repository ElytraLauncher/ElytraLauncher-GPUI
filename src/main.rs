#![windows_subsystem = "windows"]

//! 主界面骨架：无边框窗口 + 自绘标题栏 + 左右分栏。
//! 视觉 token 对齐 Elytra 的 App.vue（Grass 主题）。

mod system;
mod versions;

use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::input::{Input, InputEvent, InputState, Textarea, TextareaState};
use gpui_kit::*;
use versions::{VersionEntry, loader_title};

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

    fn label(self) -> &'static str {
        match self {
            Nav::Launch => "启动",
            Nav::Download => "下载",
            Nav::Tasks => "任务中心",
            Nav::Settings => "设置",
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
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let ime_input = cx.new(|cx| {
            InputState::new(window, cx).placeholder("单行：输入中文，观察候选窗位置与上屏")
        });
        let ime_textarea = cx.new(|cx| {
            TextareaState::new(window, cx)
                .rows(4)
                .placeholder("多行：连续输入 / Enter 换行 / Backspace 删 preedit")
        });

        let game_dir = std::env::var_os("ELY_GAME_DIR")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| std::path::PathBuf::from(DEFAULT_GAME_DIR));
        let versions = versions::scan_versions(&game_dir);
        let selected = (!versions.is_empty()).then_some(0);

        let mut subs = Vec::new();
        subs.push(cx.subscribe_in(&ime_input, window, |this, state, event: &InputEvent, _, cx| {
            let value = state.read(cx).value();
            match event {
                InputEvent::Change => this.ime_log.push(format!("单行 Change → {value:?}")),
                InputEvent::Focus => this.ime_log.push("单行 Focus".into()),
                InputEvent::Blur => this.ime_log.push("单行 Blur".into()),
                InputEvent::PressEnter { secondary, shift } => {
                    this.ime_log.push(format!("单行 Enter (secondary={secondary}, shift={shift})"))
                }
            }
            if this.ime_log.len() > 12 {
                this.ime_log.drain(..this.ime_log.len() - 12);
            }
            cx.notify();
        }));
        subs.push(cx.subscribe_in(&ime_textarea, window, |this, state, event: &InputEvent, _, cx| {
            let value = state.read(cx).value();
            match event {
                InputEvent::Change => this.ime_log.push(format!("多行 Change → {value:?}")),
                InputEvent::Focus => this.ime_log.push("多行 Focus".into()),
                InputEvent::Blur => this.ime_log.push("多行 Blur".into()),
                InputEvent::PressEnter { secondary, shift } => {
                    this.ime_log.push(format!("多行 Enter (secondary={secondary}, shift={shift})"))
                }
            }
            if this.ime_log.len() > 12 {
                this.ime_log.drain(..this.ime_log.len() - 12);
            }
            cx.notify();
        }));

        Self {
            active: Nav::Launch,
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
                .child(self.ime_probe())
                .child(self.system_probe(cx))
                .into_any_element(),
            _ => div()
                .flex()
                .flex_col()
                .gap(px(16.))
                .child(self.placeholder_card("内容区", "骨架阶段占位，后续按页面填充"))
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
                            .child(self.section_title("启动"))
                            .child(self.placeholder_card("账号", "微软登录 / 离线模式"))
                            .child(self.version_list(cx))
                            .child(self.placeholder_card("联机", "房间码或局域网发现")),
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
                                Nav::Launch => "实例详情",
                                Nav::Download => "下载",
                                Nav::Tasks => "任务中心",
                                Nav::Settings => "设置与探针",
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
                            .child("版本"),
                    )
                    .child(
                        div()
                            .text_size(px(11.))
                            .text_color(rgb(TEXT_TERTIARY))
                            .child(format!("{} 个", versions.len())),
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
                            .bg(if active { rgba(0x0596691A) } else { rgba(0x00000000) })
                            .hover(|style| style.bg(rgba(0x0F172A0D)))
                            .on_click(cx_ref.listener(move |this, _, _, cx| {
                                this.selected = Some(i);
                                this.last_action = format!("已选择 {id}");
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
                                            .child(format!("{} · {}", loader_title(&v.loader), v.mc_version)),
                                    ),
                            )
                            .child(
                                div()
                                    .text_size(px(10.))
                                    .text_color(if v.has_json { rgb(0x10B981) } else { rgb(0xE5484D) })
                                    .child(if v.has_json { "JSON" } else { "缺失" }),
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
                .child("未选择版本")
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
            .child(self.kv("Minecraft", v.mc_version.clone()))
            .child(self.kv(
                "Loader",
                format!("{} {}", loader_title(&v.loader), v.loader_version),
            ))
            .child(self.kv("版本 JSON", if v.has_json { "就绪" } else { "缺失" }))
            .into_any_element()
    }

    fn kv(&self, label: &'static str, value: impl Into<String>) -> impl IntoElement {
        div()
            .flex()
            .items_center()
            .justify_between()
            .child(
                div()
                    .text_size(px(12.))
                    .text_color(rgb(TEXT_SECONDARY))
                    .child(label),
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
                        Some(i) => format!("启动 {}", self.versions[i].id),
                        None => "启动".to_string(),
                    })
                    .on_click(cx.listener(|this, _, _, cx| {
                        if let Some(v) = this.selected.and_then(|i| this.versions.get(i)) {
                            this.last_action = format!("启动 {}（占位：领域层未接入）", v.id);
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
                            .child("系统集成（临时）"),
                    )
                    .child(
                        div()
                            .text_size(px(11.))
                            .text_color(rgb(TEXT_TERTIARY))
                            .child("单实例已启用"),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(px(6.))
                    .child(self.sys_path_button("选择文件", false, cx))
                    .child(self.sys_path_button("选择文件夹", true, cx))
                    .child(
                        Button::new("sys-url")
                            .label("打开 URL")
                            .on_click(cx.listener(|this, _, _, cx| {
                                cx.open_url("https://github.com/zed-industries/zed");
                                this.push_sys_log("已请求打开浏览器".into());
                                cx.notify();
                            })),
                    )
                    .child(
                        Button::new("sys-notify")
                            .label("系统通知")
                            .on_click(cx.listener(|this, _, _, cx| {
                                cx.show_system_notification(SystemNotification {
                                    tag: "elytra-probe".into(),
                                    title: "Elytra 探针".into(),
                                    body: "系统通知通道正常".into(),
                                    actions: Vec::new(),
                                });
                                this.push_sys_log("已提交系统通知".into());
                                cx.notify();
                            })),
                    )
                    .child(
                        Button::new("sys-copy")
                            .label("复制")
                            .on_click(cx.listener(|this, _, _, cx| {
                                cx.write_to_clipboard(ClipboardItem::new_string(
                                    "elytra-gpui clipboard ok".to_string(),
                                ));
                                this.push_sys_log("已写入剪贴板".into());
                                cx.notify();
                            })),
                    )
                    .child(
                        Button::new("sys-paste")
                            .label("读取剪贴板")
                            .on_click(cx.listener(|this, _, _, cx| {
                                let text = cx
                                    .read_from_clipboard()
                                    .and_then(|item| item.text())
                                    .unwrap_or_default();
                                this.push_sys_log(format!("剪贴板: {text}"));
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
                    .children(self.sys_log.iter().rev().take(6).map(|line| div().child(line.clone()))),
            )
    }

    fn sys_path_button(
        &self,
        label: &'static str,
        directories: bool,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        Button::new(label).label(label).on_click(cx.listener(
            move |_this, _, _, cx| {
                let rx = cx.prompt_for_paths(PathPromptOptions {
                    files: !directories,
                    directories,
                    multiple: false,
                    prompt: None,
                });
                cx.spawn(async move |this, cx| {
                    match rx.await {
                        Ok(Ok(Some(paths))) => {
                            let text = paths
                                .iter()
                                .map(|p| p.display().to_string())
                                .collect::<Vec<_>>()
                                .join(", ");
                            let _ = this.update(cx, |this, cx| {
                                this.push_sys_log(format!("{label}: {text}"));
                                cx.notify();
                            });
                        }
                        Ok(Ok(None)) => {
                            let _ = this.update(cx, |this, cx| {
                                this.push_sys_log(format!("{label}: 已取消"));
                                cx.notify();
                            });
                        }
                        Ok(Err(error)) => {
                            let _ = this.update(cx, |this, cx| {
                                this.push_sys_log(format!("{label}: 失败 {error}"));
                                cx.notify();
                            });
                        }
                        Err(_) => {}
                    }
                })
                .detach();
            },
        ))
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
                    .child("IME 探针（临时）"),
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
                    .children(self.ime_log.iter().rev().take(6).map(|line| div().child(line.clone()))),
            )
    }

    fn section_title(&self, text: &'static str) -> impl IntoElement {
        div()
            .text_size(px(16.))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(rgb(TEXT_PRIMARY))
            .child(text)
    }

    fn placeholder_card(&self, title: &'static str, hint: &'static str) -> impl IntoElement {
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
                    .child(title),
            )
            .child(
                div()
                    .text_size(px(12.))
                    .text_color(rgb(TEXT_TERTIARY))
                    .child(hint),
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
        open_window(options, cx, |window, cx| cx.new(|cx| Shell::new(window, cx)))
        .expect("Failed to open window");
    });
}
