//! Hover 统一入口：语义色由主题解析，背景过渡由状态表 + 动画驱动。
//! 组件不再直接写 `.hover(...)`，避免颜色散落和瞬间跳变。

use std::collections::HashMap;
use std::hash::{Hash, Hasher};

use gpui_kit::base::StyledExt as _;
use gpui_kit::*;

use crate::ui::theme::{ElytraTheme, Palette, color, lerp_color, motion, radius};

#[derive(Clone, Copy, Default)]
struct HoverState {
    hovered: bool,
    key: u64,
}

#[derive(Default)]
struct HoverRegistry {
    states: HashMap<ElementId, HoverState>,
}

impl Global for HoverRegistry {}

pub(crate) fn install(cx: &mut App) {
    if !cx.has_global::<HoverRegistry>() {
        cx.set_global(HoverRegistry::default());
    }
}

/// 一组语义 hover 颜色；所有颜色都来自当前主题。
#[derive(Clone, Copy)]
pub(crate) struct HoverStyle {
    pub(crate) bg: Option<(u32, u32)>,
    pub(crate) border: Option<(u32, u32)>,
    pub(crate) fg: Option<(u32, u32)>,
    pub(crate) radius: f32,
}

impl HoverStyle {
    fn new(radius: f32) -> Self {
        Self {
            bg: None,
            border: None,
            fg: None,
            radius,
        }
    }

    pub(crate) fn row(cx: &App) -> Self {
        let palette = palette(cx);
        Self::new(radius::SM)
            .bg(color::TRANSPARENT, palette.surface_hover)
            .fg(palette.text_secondary, palette.brand)
    }

    pub(crate) fn card(cx: &App) -> Self {
        let palette = palette(cx);
        Self::new(radius::SM)
            .bg(palette.surface_card, palette.surface_hover)
            .border(palette.border_default, palette.brand)
    }

    pub(crate) fn selectable(active: bool, cx: &App) -> Self {
        let palette = palette(cx);
        if active {
            Self::new(radius::SM)
                .bg(palette.brand_bg, palette.surface_hover)
                .border(palette.brand, palette.brand)
                .fg(palette.brand, palette.brand)
        } else {
            Self::new(radius::SM)
                .bg(color::TRANSPARENT, palette.surface_hover)
                .border(palette.border_default, palette.brand)
                .fg(palette.text_secondary, palette.brand)
        }
    }

    pub(crate) fn primary(cx: &App) -> Self {
        let palette = palette(cx);
        Self::new(radius::SM)
            .bg(palette.brand, lerp_color(palette.brand, 0xFFFFFFFF, 0.10))
            .border(palette.brand, lerp_color(palette.brand, 0xFFFFFFFF, 0.10))
            .fg(palette.text_inverse, palette.text_inverse)
    }

    pub(crate) fn secondary(cx: &App) -> Self {
        let palette = palette(cx);
        Self::new(radius::SM)
            .bg(palette.surface_card, palette.surface_hover)
            .border(palette.border_default, palette.brand)
            .fg(palette.text_secondary, palette.brand)
    }

    pub(crate) fn icon_neutral(active: bool, cx: &App) -> Self {
        let palette = palette(cx);
        Self::new(radius::SM)
            .bg(
                if active {
                    palette.brand_bg
                } else {
                    color::TRANSPARENT
                },
                if active {
                    palette.brand_bg
                } else {
                    palette.surface_hover
                },
            )
            .fg(
                if active {
                    palette.brand
                } else {
                    palette.text_tertiary
                },
                if active {
                    palette.brand
                } else {
                    palette.text_primary
                },
            )
    }

    pub(crate) fn icon_brand(active: bool, cx: &App) -> Self {
        let palette = palette(cx);
        Self::new(radius::SM)
            .bg(color::TRANSPARENT, palette.surface_hover)
            .fg(
                if active {
                    palette.brand
                } else {
                    palette.text_tertiary
                },
                palette.brand,
            )
    }

    pub(crate) fn titlebar(active: bool, cx: &App) -> Self {
        let palette = palette(cx);
        Self::new(radius::SM)
            .bg(
                if active {
                    palette.titlebar_active
                } else {
                    color::TRANSPARENT
                },
                palette.titlebar_hover,
            )
            .fg(
                if active {
                    palette.titlebar_fg
                } else {
                    palette.titlebar_fg_dim
                },
                palette.titlebar_fg,
            )
    }

    fn bg(mut self, base: u32, hover: u32) -> Self {
        self.bg = Some((base, hover));
        self
    }

    fn border(mut self, base: u32, hover: u32) -> Self {
        self.border = Some((base, hover));
        self
    }

    fn fg(mut self, base: u32, hover: u32) -> Self {
        self.fg = Some((base, hover));
        self
    }
}

fn palette(cx: &App) -> Palette {
    ElytraTheme::global(cx).palette
}

fn state(id: &ElementId, cx: &App) -> HoverState {
    cx.try_global::<HoverRegistry>()
        .and_then(|registry| registry.states.get(id).copied())
        .unwrap_or_default()
}

/// 读取当前 hover 状态与动画代际。
pub(crate) fn status(id: impl Into<ElementId>, cx: &App) -> (bool, u64) {
    let state = state(&id.into(), cx);
    (state.hovered, state.key)
}

/// 把 hover 状态挂到任意 InteractiveElement 上；兼容 Base Button 等已有元素。
pub(crate) fn track<E: StatefulInteractiveElement>(
    element: E,
    id: impl Into<ElementId>,
    cx: &App,
) -> E {
    let _ = cx;
    let event_id = id.into();
    element.on_hover(move |is_hovered: &bool, _, cx| {
        let changed = {
            let registry = cx.global_mut::<HoverRegistry>();
            let entry = registry.states.entry(event_id.clone()).or_default();
            if entry.hovered == *is_hovered {
                false
            } else {
                entry.hovered = *is_hovered;
                entry.key += 1;
                true
            }
        };
        if changed {
            cx.refresh_windows();
        }
    })
}

pub(crate) fn element_key(id: &ElementId) -> u64 {
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    id.hash(&mut hasher);
    hasher.finish()
}

/// 绘制背景过渡层；调用方负责底色的 base/hover 边框与文字色。
pub(crate) fn fx(id: impl Into<ElementId>, style: HoverStyle, cx: &App) -> AnyElement {
    let id = id.into();
    let element = element_key(&id);
    let (hovered, key) = status(id, cx);
    let Some((_, hover)) = style.bg else {
        return div().into_any_element();
    };
    div()
        .absolute()
        .top_0()
        .left_0()
        .right_0()
        .bottom_0()
        .rounded(px(style.radius))
        .bg(rgba(hover))
        .with_animation(
            SharedString::from(format!("hover-{element}-{key}")),
            Animation::new(motion::FAST).with_easing(motion::ease),
            move |el, delta| {
                let opacity = if key == 0 {
                    0.0
                } else if hovered {
                    delta
                } else {
                    1.0 - delta
                };
                el.opacity(opacity)
            },
        )
        .into_any_element()
}

/// 生成带主题 hover 动画的容器；调用方继续 `.child(...)`、`.on_click(...)`。
#[derive(IntoElement)]
pub(crate) struct HoverRoot {
    id: ElementId,
    style: HoverStyle,
    visual: StyleRefinement,
    children: Vec<AnyElement>,
    interactivity: Interactivity,
    animated: bool,
}

impl Styled for HoverRoot {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.visual
    }
}

impl ParentElement for HoverRoot {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl InteractiveElement for HoverRoot {
    fn interactivity(&mut self) -> &mut Interactivity {
        &mut self.interactivity
    }
}

impl StatefulInteractiveElement for HoverRoot {}

impl RenderOnce for HoverRoot {
    fn render(mut self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id.clone();
        let element = element_key(&id);
        let event_id = id.clone();
        let (hovered, key) = status(id.clone(), cx);
        let mut root = div().relative().id(id.clone());
        let mut interactivity = std::mem::take(&mut self.interactivity);
        interactivity.element_id = Some(id.clone());
        *root.interactivity() = interactivity;
        root = root.on_hover(move |is_hovered: &bool, _, cx| {
            update(event_id.clone(), *is_hovered, cx);
        });

        if !self.animated {
            if let Some((base, hover)) = self.style.bg {
                root = root.bg(rgba(if hovered { hover } else { base }));
            }
            if let Some((base, hover)) = self.style.border {
                let color = if hovered { hover } else { base };
                root = root.border_1().border_color(rgba(color));
            }
            if let Some((base, hover)) = self.style.fg {
                root = root.text_color(rgba(if hovered { hover } else { base }));
            }
            return root
                .rounded(px(self.style.radius))
                .children(std::mem::take(&mut self.children))
                .refine_style(&self.visual)
                .into_any_element();
        }

        if let Some((base, _)) = self.style.bg {
            root = root.bg(rgba(base));
        }
        if let Some((base, _)) = self.style.border {
            root = root.border_1().border_color(rgba(base));
        }
        if let Some((base, _)) = self.style.fg {
            root = root.text_color(rgba(base));
        }

        root = root
            .rounded(px(self.style.radius))
            .child(fx(id, self.style, cx))
            .children(std::mem::take(&mut self.children))
            .refine_style(&self.visual);

        let style = self.style;
        root.with_animation(
            SharedString::from(format!("hover-root-{element}-{key}")),
            Animation::new(motion::FAST).with_easing(motion::ease),
            move |el, delta| {
                let progress = if key == 0 {
                    0.0
                } else if hovered {
                    delta
                } else {
                    1.0 - delta
                };
                let mut el = el;
                if let Some((base, hover)) = style.fg {
                    el = el.text_color(rgba(lerp_color(base, hover, progress)));
                }
                if let Some((base, hover)) = style.border {
                    el = el.border_color(rgba(lerp_color(base, hover, progress)));
                }
                el
            },
        )
        .into_any_element()
    }
}

pub(crate) fn root(id: impl Into<ElementId>, style: HoverStyle, cx: &App) -> HoverRoot {
    let _ = cx;
    HoverRoot {
        id: id.into(),
        style,
        visual: StyleRefinement::default(),
        children: Vec::new(),
        interactivity: Interactivity::default(),
        animated: true,
    }
}

impl HoverRoot {
    /// 关闭颜色过渡；用于延迟绘制的内容，避免每帧重启动画。
    pub(crate) fn flat(mut self) -> Self {
        self.animated = false;
        self
    }
}

fn update(id: ElementId, is_hovered: bool, cx: &mut App) {
    let changed = {
        let registry = cx.global_mut::<HoverRegistry>();
        let entry = registry.states.entry(id).or_default();
        if entry.hovered == is_hovered {
            false
        } else {
            entry.hovered = is_hovered;
            entry.key += 1;
            true
        }
    };
    if changed {
        cx.refresh_windows();
    }
}

pub(crate) fn titlebar_fg_dim(cx: &App) -> u32 {
    palette(cx).titlebar_fg_dim
}

pub(crate) fn logo_bg(cx: &App) -> u32 {
    palette(cx).logo_bg
}

pub(crate) fn logo_fg(cx: &App) -> u32 {
    palette(cx).logo_fg
}

impl HoverStyle {
    pub(crate) fn titlebar_close(cx: &App) -> Self {
        let palette = palette(cx);
        Self::new(radius::SM)
            .bg(color::TRANSPARENT, palette.titlebar_active)
            .fg(palette.titlebar_fg_dim, palette.titlebar_fg)
    }
}

impl HoverStyle {
    pub(crate) fn select_trigger(open: bool, cx: &App) -> Self {
        let palette = palette(cx);
        Self::new(radius::SM)
            .bg(palette.surface_card, palette.surface_card)
            .border(
                if open {
                    palette.brand
                } else {
                    palette.border_strong
                },
                palette.brand,
            )
    }

    pub(crate) fn input_frame(open: bool, cx: &App) -> Self {
        let palette = palette(cx);
        Self::new(radius::SM)
            .bg(palette.surface_page, palette.surface_page)
            .border(
                if open {
                    palette.brand
                } else {
                    palette.border_default
                },
                palette.brand,
            )
    }

    pub(crate) fn menu_item(active: bool, cx: &App) -> Self {
        let palette = palette(cx);
        if active {
            Self::new(radius::XS)
                .bg(palette.brand_bg, palette.brand_bg)
                .fg(palette.brand, palette.brand)
        } else {
            Self::new(radius::XS)
                .bg(color::TRANSPARENT, palette.surface_hover)
                .fg(palette.text_primary, palette.brand)
        }
    }
}

impl HoverStyle {
    pub(crate) fn static_card(cx: &App) -> Self {
        let palette = palette(cx);
        Self::new(radius::SM)
            .bg(palette.surface_card, palette.surface_card)
            .border(palette.border_default, palette.border_default)
    }

    pub(crate) fn static_ghost(cx: &App) -> Self {
        let palette = palette(cx);
        Self::new(radius::SM)
            .bg(color::TRANSPARENT, color::TRANSPARENT)
            .fg(palette.text_secondary, palette.text_secondary)
    }
}

/// 给已有交互元素补文字色/边框色过渡；调用方负责 track 与背景层。
pub(crate) fn animate<E: Styled + IntoElement + 'static>(
    element: E,
    id: impl Into<ElementId>,
    style: HoverStyle,
    cx: &App,
) -> AnimationElement<E> {
    let id = id.into();
    let element_key = element_key(&id);
    let (hovered, key) = status(id, cx);
    element.with_animation(
        SharedString::from(format!("hover-fg-{element_key}-{key}")),
        Animation::new(motion::FAST).with_easing(motion::ease),
        move |el, delta| {
            let progress = if key == 0 {
                0.0
            } else if hovered {
                delta
            } else {
                1.0 - delta
            };
            let mut el = el;
            if let Some((base, hover)) = style.fg {
                el = el.text_color(rgba(lerp_color(base, hover, progress)));
            }
            if let Some((base, hover)) = style.border {
                el = el.border_color(rgba(lerp_color(base, hover, progress)));
            }
            el
        },
    )
}

/// 清除某个元素的 hover 状态；元素卸载/点击后调用，避免重新挂载时残留选中态。
pub(crate) fn reset(id: impl Into<ElementId>, cx: &mut App) {
    if cx.has_global::<HoverRegistry>() {
        cx.global_mut::<HoverRegistry>().states.remove(&id.into());
        cx.refresh_windows();
    }
}

impl HoverStyle {
    pub(crate) fn avatar(cx: &App) -> Self {
        let palette = palette(cx);
        Self::new(radius::MD)
            .bg(color::TRANSPARENT, palette.surface_hover)
            .fg(palette.text_secondary, palette.brand)
    }
}

impl HoverStyle {
    pub(crate) fn segmented(active: bool, cx: &App) -> Self {
        let palette = palette(cx);
        Self::new(radius::XS)
            .bg(
                if active {
                    palette.brand_bg
                } else {
                    color::TRANSPARENT
                },
                palette.surface_hover,
            )
            .fg(
                if active {
                    palette.brand
                } else {
                    palette.text_secondary
                },
                palette.brand,
            )
    }
}

/// 页面切换时清空全部 hover 状态，避免卸载元素的残留 hover 带到新页面。
pub(crate) fn reset_all(cx: &mut App) {
    if cx.has_global::<HoverRegistry>() {
        cx.global_mut::<HoverRegistry>().states.clear();
        cx.refresh_windows();
    }
}
