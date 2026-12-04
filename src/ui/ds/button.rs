//! 按钮：Base `Button` 负责交互与可访问性，这里只定义视觉变体。

use std::rc::Rc;

use gpui_kit::assets::IconName;
use gpui_kit::base::Button as BaseButton;
use gpui_kit::base::StyledExt as _;
use gpui_kit::*;
use rust_i18n::t;

use crate::app::Shell;
use crate::ui::ds::hover::{self, HoverRoot, HoverStyle};
use crate::ui::ds::icon::Icon;
use crate::ui::ds::surface::{hover_row, interactive_card};
use crate::ui::ds::text::TextTone;
use crate::ui::ds::tone::Tone;
use crate::ui::ds::tooltip::TooltipExt;
use crate::ui::theme::{ElytraTheme, color, font, radius, size, spacing};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum ButtonTone {
    Primary,
    Secondary,
    Ghost,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum ButtonSize {
    Sm,
    Md,
}

impl ButtonSize {
    fn height(self) -> f32 {
        match self {
            ButtonSize::Sm => size::BUTTON_H_SM,
            ButtonSize::Md => size::BUTTON_H,
        }
    }

    fn padding(self) -> f32 {
        match self {
            ButtonSize::Sm => spacing::N10,
            ButtonSize::Md => spacing::N14,
        }
    }
}

type ClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub(crate) struct Button {
    id: ElementId,
    tone: ButtonTone,
    disabled: bool,
    label: Option<SharedString>,
    children: Vec<AnyElement>,
    on_click: Option<ClickHandler>,
    style: StyleRefinement,
}

impl Button {
    pub(crate) fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            tone: ButtonTone::Secondary,
            disabled: false,
            label: None,
            children: Vec::new(),
            on_click: None,
            style: StyleRefinement::default(),
        }
    }

    pub(crate) fn primary(mut self) -> Self {
        self.tone = ButtonTone::Primary;
        self
    }

    pub(crate) fn secondary(mut self) -> Self {
        self.tone = ButtonTone::Secondary;
        self
    }

    pub(crate) fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub(crate) fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub(crate) fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

impl Styled for Button {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ParentElement for Button {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Button {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let style = match self.tone {
            ButtonTone::Primary => HoverStyle::primary(cx),
            ButtonTone::Secondary => HoverStyle::secondary(cx),
            ButtonTone::Ghost => HoverStyle::row(cx),
        };
        let (hovered, _) = if self.disabled {
            (false, 0)
        } else {
            hover::status(self.id.clone(), cx)
        };
        let (bg, _) = style.bg.unwrap_or((color::TRANSPARENT, color::TRANSPARENT));
        let (border, hover_border) = style
            .border
            .unwrap_or((color::TRANSPARENT, color::TRANSPARENT));
        let (fg, hover_fg) = style.fg.unwrap_or((color::TRANSPARENT, color::TRANSPARENT));
        let id = self.id.clone();

        let base = BaseButton::new(id.clone())
            .disabled(self.disabled)
            .flex()
            .items_center()
            .justify_center()
            .gap(px(spacing::N6))
            .h(px(size::BUTTON_H))
            .px(px(spacing::N14))
            .rounded(px(radius::SM))
            .border_1()
            .border_color(rgba(if hovered { hover_border } else { border }))
            .bg(rgba(bg))
            .text_color(rgba(if hovered { hover_fg } else { fg }))
            .text_size(px(font::SM))
            .font_weight(FontWeight::MEDIUM)
            .active(|style| style.opacity(0.92))
            .focus_visible(move |style| style.border_color(rgba(hover_border)));

        let mut button = if self.disabled {
            base
        } else {
            hover::track(base, id.clone(), cx).child(hover::fx(id.clone(), style, cx))
        };

        if self.disabled {
            button = button.opacity(0.5).cursor_not_allowed();
        } else {
            button = button.cursor_pointer();
        }

        if let Some(label) = self.label {
            button = button.child(label);
        }
        button = button.children(self.children);

        if let Some(handler) = self.on_click {
            button = button.on_click(move |event, window, cx| handler(event, window, cx));
        }

        hover::animate(button.refine_style(&self.style), id, style, cx)
    }
}

/// 品牌底上的文字颜色：按背景亮度在白/近黑之间取反。
fn on_brand(bg: u32) -> u32 {
    fn linear(channel: u32) -> f32 {
        let c = channel as f32 / 255.0;
        if c <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    }
    let r = linear((bg >> 24) & 0xFF);
    let g = linear((bg >> 16) & 0xFF);
    let b = linear((bg >> 8) & 0xFF);
    let luminance = 0.2126 * r + 0.7152 * g + 0.0722 * b;
    if luminance > 0.33 {
        0x0B100DFF
    } else {
        color::WHITE
    }
}

/// 返回已套好样式的按钮容器；调用方继续 `.child(...)` 和 `.on_click(...)`。
pub(crate) fn button(
    id: impl Into<SharedString>,
    tone: ButtonTone,
    disabled: bool,
    cx: &Context<Shell>,
) -> HoverRoot {
    button_sized(id, tone, ButtonSize::Md, disabled, cx)
}

pub(crate) fn button_sized(
    id: impl Into<SharedString>,
    tone: ButtonTone,
    size: ButtonSize,
    disabled: bool,
    cx: &Context<Shell>,
) -> HoverRoot {
    let brand = Tone::Brand.color(cx);
    let neutral = Tone::Neutral.color(cx);
    let id: SharedString = id.into();

    let mut button = match tone {
        ButtonTone::Primary => {
            hover::root(id, HoverStyle::primary(cx), cx).text_color(rgba(on_brand(brand)))
        }
        ButtonTone::Secondary if disabled => {
            hover::root(id, HoverStyle::static_card(cx), cx).text_color(rgba(neutral))
        }
        ButtonTone::Secondary => {
            interactive_card(id, cx).text_color(rgba(ElytraTheme::global(cx).palette.text_primary))
        }
        ButtonTone::Ghost if disabled => {
            hover::root(id, HoverStyle::static_ghost(cx), cx).text_color(rgba(neutral))
        }
        ButtonTone::Ghost => hover_row(id, cx)
            .border_1()
            .border_color(rgba(color::TRANSPARENT))
            .text_color(rgba(neutral)),
    };

    button = button
        .flex()
        .items_center()
        .justify_center()
        .gap(px(spacing::N6))
        .h(px(size.height()))
        .px(px(size.padding()))
        .rounded(px(radius::SM))
        .text_size(px(font::SM))
        .font_weight(FontWeight::MEDIUM);

    if disabled {
        button.opacity(0.5).cursor_not_allowed()
    } else {
        button = button
            .cursor_pointer()
            .focusable()
            .tab_stop(true)
            .focus_visible(move |style| style.border_color(rgba(brand)));
        button
    }
}

/// 图标 + 文案按钮；调用方继续挂 `.activate(...)` / `.on_click(...)`。
pub(crate) fn action_button(
    id: impl Into<SharedString>,
    icon: Option<IconName>,
    label: String,
    tone: ButtonTone,
    size: ButtonSize,
    disabled: bool,
    cx: &Context<Shell>,
) -> HoverRoot {
    let icon_size = match size {
        ButtonSize::Sm => size::ICON_SM,
        ButtonSize::Md => size::ICON_MD,
    };
    let mut button = button_sized(id, tone, size, disabled, cx);
    if let Some(icon) = icon {
        button = button.child(Icon::new(icon).size(px(icon_size)));
    }
    button.child(label)
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum IconActionTone {
    Neutral,
    Brand,
    Danger,
}

/// 固定尺寸的图标操作按钮，常用于列表行尾部。
pub(crate) fn icon_action(
    _shell: &Shell,
    id: impl Into<SharedString>,
    icon: IconName,
    tone: IconActionTone,
    box_size: f32,
    cx: &Context<Shell>,
) -> HoverRoot {
    let icon_tone = match tone {
        IconActionTone::Neutral => TextTone::Tertiary,
        IconActionTone::Brand => TextTone::Brand,
        IconActionTone::Danger => TextTone::Danger,
    };
    let tip = match icon {
        IconName::Trash | IconName::Delete => Some(t!("common.action.delete").to_string()),
        IconName::RefreshCw => Some(t!("common.tooltip.refresh").to_string()),
        IconName::Plus => Some(t!("common.action.add").to_string()),
        IconName::ExternalLink => Some(t!("common.action.open").to_string()),
        _ => None,
    };
    let id: SharedString = id.into();
    let el = hover_row(id, cx)
        .size(px(box_size))
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(radius::SM))
        .cursor_pointer()
        .child(Icon::new(icon).size(px(size::ICON_SM)).tone(icon_tone));
    match tip {
        Some(tip) => el.tip(tip),
        None => el,
    }
}
