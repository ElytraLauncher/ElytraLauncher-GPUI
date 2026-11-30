//! 卡片与分区标题：统一标题、说明、右侧操作槽和页面内小标题。

use gpui_kit::*;

use crate::app::Shell;
use crate::ui::ds::surface::Surface;
use crate::ui::ds::text::{Text, TextSize, TextTone};
use crate::ui::theme::*;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum CardDensity {
    /// 设置页的宽松卡片。
    Settings,
    /// 工具页/日志页的紧凑卡片。
    Compact,
}

pub(crate) struct SectionCard {
    pub title: Option<String>,
    pub subtitle: Option<String>,
    pub actions: Option<AnyElement>,
    pub body: AnyElement,
    pub density: CardDensity,
    pub fill: bool,
}

impl SectionCard {
    pub(crate) fn new(body: AnyElement) -> Self {
        Self {
            title: None,
            subtitle: None,
            actions: None,
            body,
            density: CardDensity::Settings,
            fill: false,
        }
    }

    pub(crate) fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    pub(crate) fn subtitle(mut self, subtitle: impl Into<String>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    pub(crate) fn actions(mut self, actions: AnyElement) -> Self {
        self.actions = Some(actions);
        self
    }

    pub(crate) fn compact(mut self) -> Self {
        self.density = CardDensity::Compact;
        self
    }

    /// 占满父级剩余高度，内容自行滚动（日志等）。
    pub(crate) fn fill(mut self) -> Self {
        self.fill = true;
        self
    }
}

pub(crate) fn section_card(_shell: &Shell, spec: SectionCard) -> AnyElement {
    let (gap, pad_x, pad_y, card_radius) = match spec.density {
        CardDensity::Settings => (spacing::N16, spacing::N24, spacing::N20, radius::LG),
        CardDensity::Compact => (spacing::N14, spacing::N18, spacing::N16, radius::MD),
    };
    let mut card = Surface::card()
        .flex()
        .flex_col()
        .w_full()
        .min_w(px(0.))
        .gap(px(gap))
        .px(px(pad_x))
        .py(px(pad_y))
        .rounded(px(card_radius));
    if spec.fill {
        card = card.flex_1().min_h(px(0.));
    }

    if spec.title.is_some() || spec.subtitle.is_some() || spec.actions.is_some() {
        let mut text = div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w(px(0.))
            .gap(px(spacing::N2));
        if let Some(title) = spec.title {
            text = text.child(
                Text::new(title)
                    .size(TextSize::Lg)
                    .tone(TextTone::Primary)
                    .weight(FontWeight::SEMIBOLD),
            );
        }
        if let Some(subtitle) = spec.subtitle {
            text = text.child(
                Text::new(subtitle)
                    .size(TextSize::Sm)
                    .tone(TextTone::Tertiary),
            );
        }
        let header = div()
            .flex()
            .items_center()
            .justify_between()
            .gap(px(spacing::N12))
            .child(text)
            .children(spec.actions.map(|actions| div().flex_none().child(actions)));
        card = card.child(header);
    }
    card.child(spec.body).into_any_element()
}

pub(crate) fn settings_card(
    shell: &Shell,
    title: String,
    subtitle: String,
    body: AnyElement,
) -> AnyElement {
    let mut spec = SectionCard::new(body).title(title);
    if !subtitle.is_empty() {
        spec = spec.subtitle(subtitle);
    }
    section_card(shell, spec)
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum SectionLevel {
    /// 卡内区块，标题 MD。
    Section,
    /// 更小的子区块，标题 BASE。
    Subsection,
}

/// 卡片内部的小标题 + 说明，右侧可选操作。
pub(crate) fn section_heading(
    _shell: &Shell,
    title: String,
    desc: Option<String>,
    level: SectionLevel,
    trailing: Option<AnyElement>,
) -> AnyElement {
    let title_size = match level {
        SectionLevel::Section => TextSize::Md,
        SectionLevel::Subsection => TextSize::Base,
    };
    let mut text = div()
        .flex()
        .flex_col()
        .min_w(px(0.))
        .gap(px(spacing::N2))
        .child(
            Text::new(title)
                .size(title_size)
                .tone(TextTone::Primary)
                .weight(FontWeight::SEMIBOLD),
        );
    if let Some(desc) = desc {
        text = text.child(
            Text::new(desc)
                .size(TextSize::Sm)
                .tone(TextTone::Tertiary)
                .line_height(font::LH_NORMAL),
        );
    }
    div()
        .flex()
        .items_start()
        .justify_between()
        .gap(px(spacing::N12))
        .w_full()
        .child(text)
        .children(trailing.map(|trailing| div().flex_none().child(trailing)))
        .into_any_element()
}
