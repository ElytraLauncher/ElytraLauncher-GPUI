//! 主界面骨架：无边框窗口 + 自绘标题栏 + 左右分栏。
//! 视觉 token 对齐 Elytra 的 App.vue（Grass 主题）。

use gpui_kit::*;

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
}

impl Shell {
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

    fn content(&self) -> impl IntoElement {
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
                            .child(self.placeholder_card("版本", "选择实例并启动"))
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
                                Nav::Settings => "设置",
                            }))
                            .child(self.placeholder_card("内容区", "骨架阶段占位，后续按页面填充")),
                    ),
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
            .child(self.content())
    }
}

fn main() {
    application().with_assets(assets::Assets).run(|cx| {
        init(cx);
        let options = WindowOptions {
            titlebar: Some(TitlebarOptions {
                appears_transparent: true,
                ..Default::default()
            }),
            window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                point(px(80.0), px(80.0)),
                size(px(WINDOW_W), px(WINDOW_H)),
            ))),
            is_resizable: false,
            is_movable: true,
            is_minimizable: true,
            app_owns_titlebar_drag: true,
            ..Default::default()
        };
        open_window(options, cx, |_, cx| {
            cx.new(|_| Shell {
                active: Nav::Launch,
            })
        })
        .expect("Failed to open window");
    });
}
