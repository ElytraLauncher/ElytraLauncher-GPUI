//! 皮肤衣柜页：3D 舞台 + 衣柜面板（对齐 Tauri SkinStudio 布局）。

use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;
use gpui_kit::*;
use rust_i18n::t;

use crate::app::Shell;
use crate::ui::components::activation::ActivateExt;
use crate::ui::components::button::{ButtonTone, button as ui_button};
use crate::ui::motion::HoverConfig;
use crate::ui::theme::*;

impl Shell {
    pub(crate) fn skins_page(&self, cx: &mut Context<Self>) -> AnyElement {
        let stage_image = self.skin.model_image.clone();
        let stage: AnyElement = if let Some(image) = stage_image {
            div()
                .id("skin-stage")
                .flex()
                .flex_1()
                .h_full()
                .min_h(px(0.))
                .p(px(spacing::N16))
                .items_center()
                .justify_center()
                .cursor_pointer()
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, event: &MouseDownEvent, _, cx| {
                        this.skin.preview_drag =
                            Some((f32::from(event.position.x), f32::from(event.position.y)));
                        cx.notify();
                    }),
                )
                .on_mouse_move(cx.listener(|this, event: &MouseMoveEvent, _, cx| {
                    if event.pressed_button != Some(MouseButton::Left) {
                        this.skin.preview_drag = None;
                        return;
                    }
                    let Some((last_x, last_y)) = this.skin.preview_drag else {
                        this.skin.preview_drag =
                            Some((f32::from(event.position.x), f32::from(event.position.y)));
                        return;
                    };
                    let dx = f32::from(event.position.x) - last_x;
                    let dy = f32::from(event.position.y) - last_y;
                    this.skin.yaw -= dx * 0.008;
                    this.skin.pitch = (this.skin.pitch + dy * 0.008).clamp(-1.45, 1.45);
                    this.skin.preview_drag =
                        Some((f32::from(event.position.x), f32::from(event.position.y)));
                    if this.skin.last_render.elapsed().as_millis() >= 45 {
                        this.skin.last_render = std::time::Instant::now();
                        this.rerender_skin();
                    }
                    cx.notify();
                }))
                .on_mouse_up(
                    MouseButton::Left,
                    cx.listener(|this, _, _, cx| {
                        if this.skin.preview_drag.take().is_some() {
                            cx.notify();
                        }
                    }),
                )
                .child(
                    div()
                        .w(px(360.))
                        .h(px(440.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(img(ImageSource::Render(image)).size(px(400.))),
                )
                .into_any_element()
        } else {
            div()
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap(px(spacing::N4))
                .child(
                    div()
                        .text_size(px(font::SM))
                        .text_color(rgba(self.palette.text_secondary))
                        .child(t!("skin.studio.emptyPreview").to_string()),
                )
                .child(
                    div()
                        .text_size(px(font::XS))
                        .text_color(rgba(self.palette.text_tertiary))
                        .child(t!("skin.studio.emptyPreviewHint").to_string()),
                )
                .into_any_element()
        };

        // ── 浮动图层：类型标签 / 操作按钮 / 动画 ──
        let type_tag = div()
            .absolute()
            .top(px(spacing::N12))
            .left(px(spacing::N12))
            .px(px(spacing::N10))
            .py(px(spacing::N2))
            .rounded(px(radius::FULL))
            .border_1()
            .border_color(rgba(self.palette.brand))
            .text_size(px(font::XS))
            .text_color(rgba(self.palette.brand))
            .child(t!("skin.studio.model.classic").to_string());

        let fab = |id: &'static str, icon: IconName, cx: &Context<Shell>| -> Stateful<Div> {
            ui_button(
                self,
                SharedString::from(format!("skin-fab-{id}")),
                ButtonTone::Secondary,
                false,
                cx,
            )
            .size(px(size::ICON_BOX_MD))
            .px(px(0.))
            .child(Icon::new(icon).size(px(size::ICON_SM)))
        };
        let reset_view = fab("reset", IconName::RotateCw, cx).activate(cx, |this, _, cx| {
            this.skin.yaw = 0.0;
            this.skin.pitch = 0.0;
            this.rerender_skin();
            cx.notify();
        });
        let refresh =
            fab("refresh", IconName::RefreshCw, cx).activate(cx, |this, _, cx| this.open_skins(cx));
        let export = fab("export", IconName::Download, cx)
            .activate(cx, |this, _, cx| this.export_skin_editor(cx));
        let actions = div()
            .absolute()
            .top(px(spacing::N12))
            .right(px(spacing::N12))
            .flex()
            .flex_col()
            .gap(px(spacing::N6))
            .child(reset_view)
            .child(refresh)
            .child(export);

        let anim_labels = [
            t!("skin.studio.anim.none").to_string(),
            t!("skin.studio.anim.idle").to_string(),
            t!("skin.studio.anim.walk").to_string(),
        ];
        let anim_buttons: Vec<AnyElement> = anim_labels
            .iter()
            .enumerate()
            .map(|(index, label)| {
                let active = self.skin.animation == index;
                div()
                    .id(SharedString::from(format!("skin-anim-{index}")))
                    .px(px(spacing::N10))
                    .py(px(spacing::N3))
                    .rounded(px(radius::SM))
                    .border_1()
                    .border_color(rgba(if active {
                        self.palette.border_strong
                    } else {
                        self.palette.border_default
                    }))
                    .bg(rgba(if active {
                        self.palette.surface_card
                    } else {
                        self.palette.surface_hover
                    }))
                    .cursor_pointer()
                    .text_size(px(font::XS))
                    .text_color(rgba(if active {
                        self.palette.text_primary
                    } else {
                        self.palette.text_tertiary
                    }))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.skin.animation = index;
                        cx.notify();
                    }))
                    .child(label.clone())
                    .into_any_element()
            })
            .collect();
        let anim_bar = div()
            .absolute()
            .bottom(px(spacing::N14))
            .left(px(0.))
            .right(px(0.))
            .flex()
            .justify_center()
            .gap(px(spacing::N4))
            .children(anim_buttons);

        let stage_card = div()
            .relative()
            .w(relative(0.38))
            .h_full()
            .min_w(px(size::SKIN_STAGE_MIN_W))
            .max_w(px(size::SKIN_STAGE_MAX_W))
            .flex_none()
            .border_r_1()
            .border_color(rgba(self.palette.border_default))
            .bg(rgba(self.palette.surface_page))
            .overflow_hidden()
            .child(stage)
            .child(type_tag)
            .child(actions)
            .child(anim_bar);

        // ── 右侧衣柜 ──
        let tab_labels = [
            t!("skin.studio.tabSkins").to_string(),
            t!("skin.studio.tabCapes").to_string(),
        ];
        let tabs: Vec<AnyElement> = tab_labels
            .iter()
            .enumerate()
            .map(|(index, label)| {
                let active = self.skin.tab == index;
                div()
                    .id(SharedString::from(format!("skin-tab-{index}")))
                    .px(px(spacing::N12))
                    .py(px(spacing::N5))
                    .rounded(px(radius::SM))
                    .cursor_pointer()
                    .text_size(px(font::SM))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(rgba(if active {
                        self.palette.text_primary
                    } else {
                        self.palette.text_tertiary
                    }))
                    .bg(rgba(if active {
                        self.palette.surface_card
                    } else {
                        color::TRANSPARENT
                    }))
                    .text_color(rgba(if active {
                        self.palette.brand
                    } else {
                        self.palette.text_secondary
                    }))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.skin.tab = index;
                        cx.notify();
                    }))
                    .child(label.clone())
                    .into_any_element()
            })
            .collect();
        let count = self.skin.items.len();
        let count_label = if self.skin.tab == 0 {
            if count > 0 {
                t!("skin.studio.favorites", count = count.to_string()).to_string()
            } else {
                String::new()
            }
        } else {
            String::new()
        };
        let header = div()
            .flex()
            .items_center()
            .justify_between()
            .gap(px(spacing::N12))
            .px(px(spacing::N16))
            .py(px(spacing::N9))
            .border_b_1()
            .border_color(rgba(self.palette.border_default))
            .child(
                div()
                    .flex()
                    .gap(px(spacing::N2))
                    .p(px(spacing::N2))
                    .rounded(px(radius::SM))
                    .bg(rgba(self.palette.surface_hover))
                    .children(tabs),
            )
            .child(
                div()
                    .text_size(px(font::XS))
                    .text_color(rgba(self.palette.text_tertiary))
                    .child(count_label),
            );

        let body: AnyElement = if self.skin.tab == 0 {
            let mut cards: Vec<AnyElement> = self
                .skin
                .items
                .iter()
                .enumerate()
                .map(|(index, item)| {
                    let thumbnail = self.skin.thumbnails.get(index).cloned();
                    let selected = self.skin.selected == Some(index);
                    let delete = self
                        .hoverable(
                            SharedString::from(format!("skin-card-del-{index}")),
                            HoverConfig::new()
                                .bg(color::TRANSPARENT, self.palette.surface_hover)
                                .radius(radius::XS),
                            cx,
                        )
                        .size(px(size::ICON_XL))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(px(radius::XS))
                        .cursor_pointer()
                        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                        .on_click(cx.listener(move |this, _, _, cx| this.delete_skin(index, cx)))
                        .child(Icon::new(IconName::X).size(px(size::ICON_XS)));
                    let card = div()
                        .id(SharedString::from(format!("skin-card-{index}")))
                        .relative()
                        .w(px(180.))
                        .h(px(180.))
                        .rounded(px(radius::MD))
                        .border_1()
                        .border_color(rgba(if selected {
                            self.palette.brand
                        } else {
                            self.palette.border_default
                        }))
                        .bg(rgba(self.palette.surface_card))
                        .overflow_hidden()
                        .cursor_pointer()
                        .children(
                            thumbnail
                                .map(|image| img(ImageSource::Render(image)).w_full().h_full()),
                        )
                        .child(
                            div()
                                .absolute()
                                .top(px(spacing::N8))
                                .left(px(spacing::N8))
                                .px(px(spacing::N8))
                                .py(px(spacing::N2))
                                .rounded(px(radius::FULL))
                                .border_1()
                                .border_color(rgba(self.palette.brand))
                                .bg(rgba(self.palette.surface_card))
                                .text_size(px(font::XS))
                                .text_color(rgba(self.palette.brand))
                                .child(t!("skin.studio.model.classic").to_string()),
                        )
                        .child(
                            div()
                                .absolute()
                                .top(px(spacing::N6))
                                .right(px(spacing::N6))
                                .child(delete),
                        )
                        .on_click(cx.listener(move |this, _, _, cx| this.select_skin(index, cx)));
                    let _ = &item;
                    card.into_any_element()
                })
                .collect();
            let upload = self
                .hoverable(
                    "skin-upload-card",
                    HoverConfig::new()
                        .bg(color::TRANSPARENT, self.palette.brand_bg)
                        .radius(radius::MD),
                    cx,
                )
                .w(px(178.))
                .h(px(186.))
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap(px(spacing::N8))
                .rounded(px(radius::MD))
                .border_1()
                .border_dashed()
                .border_color(rgba(self.palette.border_strong))
                .cursor_pointer()
                .on_click(cx.listener(|this, _, _, cx| this.import_skin(cx)))
                .child(
                    div()
                        .size(px(44.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(px(radius::FULL))
                        .border_1()
                        .border_dashed()
                        .border_color(rgba(self.palette.border_strong))
                        .child(Icon::new(IconName::Plus).size(px(size::ICON_BOX))),
                )
                .child(
                    div()
                        .text_size(px(font::SM))
                        .text_color(rgba(self.palette.text_secondary))
                        .child(t!("skin.studio.uploadLocal").to_string()),
                )
                .into_any_element();
            cards.push(upload);
            let body = div()
                .flex()
                .flex_col()
                .gap(px(spacing::N12))
                .px(px(spacing::N16))
                .pt(px(spacing::N14))
                .pb(px(spacing::N18))
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .flex_wrap()
                        .gap(px(spacing::N12))
                        .children(cards),
                );
            body.into_any_element()
        } else {
            div()
                .flex()
                .flex_1()
                .h_full()
                .min_h(px(120.))
                .flex_col()
                .items_center()
                .justify_center()
                .gap(px(spacing::N14))
                .p(px(spacing::N20))
                .child(
                    Icon::new(IconName::Frame)
                        .size(px(size::SMALL_BUTTON))
                        .text_color(rgba(self.palette.text_tertiary)),
                )
                .child(
                    div()
                        .text_size(px(font::BASE))
                        .line_height(relative(font::LH_LOOSE))
                        .text_color(rgba(self.palette.text_secondary))
                        .child(t!("skin.studio.noCapes").to_string()),
                )
                .child(
                    div()
                        .text_size(px(font::SM))
                        .line_height(relative(font::LH_LOOSE))
                        .text_color(rgba(self.palette.text_tertiary))
                        .child(t!("skin.studio.capePremiumHint").to_string()),
                )
                .into_any_element()
        };

        let wardrobe = div()
            .flex_1()
            .min_w(px(0.))
            .h_full()
            .flex()
            .flex_col()
            .overflow_hidden()
            .child(header)
            .child(div().flex_1().min_h(px(0.)).overflow_hidden().child(body));

        div()
            .flex()
            .flex_row()
            .h_full()
            .gap(px(0.))
            .child(stage_card)
            .child(wardrobe)
            .into_any_element()
    }
}
