use super::super::*;

const CARD_MIN_H: f32 = 120.0;
const CAPE_THUMB_H: f32 = 64.0;
const CAPE_THUMB_W: f32 = 40.0;

impl Shell {
    pub(crate) fn studio_skin_card(
        &self,
        key: &str,
        skin: &str,
        slim: bool,
        local_id: Option<String>,
        selected: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let hover_id = SharedString::from(format!("studio-card-{key}"));
        let (hovered, _) = hover::status(hover_id.clone(), cx);
        let thumb_key = self.skin.studio.thumb_key(skin, slim);
        let thumb = self.skin.studio.thumbnails.get(&thumb_key).cloned();
        let fallback = (!skin.is_empty()).then(|| head_from_base64(skin)).flatten();
        let mut visual = if selected {
            Surface::featured_card()
        } else {
            Surface::card()
        };
        visual = visual
            .w_full()
            .h(px(STUDIO_CARD_H))
            .flex()
            .flex_col()
            .items_center()
            .gap(px(spacing::N7))
            .p(px(spacing::N10))
            .rounded(px(radius::MD))
            .overflow_hidden();
        let thumb_area = div()
            .flex_1()
            .w_full()
            .min_h(px(CARD_MIN_H))
            .flex()
            .items_center()
            .justify_center()
            .child(if let Some(thumb) = thumb {
                img(ImageSource::Render(thumb))
                    .max_w_full()
                    .max_h_full()
                    .object_fit(ObjectFit::Contain)
                    .into_any_element()
            } else if let Some(fallback) = fallback {
                img(ImageSource::Render(fallback))
                    .size(px(size::AVATAR))
                    .object_fit(ObjectFit::Contain)
                    .into_any_element()
            } else {
                Icon::new(IconName::Shirt)
                    .size(px(size::ICON_2XL))
                    .text_color(rgba(Tone::Neutral.color(cx)))
                    .into_any_element()
            });
        let model_label = t!(if slim {
            "skin.studio.model.slim"
        } else {
            "skin.studio.model.classic"
        })
        .to_string();
        visual = visual.child(thumb_area).child(
            div()
                .absolute()
                .top(px(spacing::N5))
                .left(px(spacing::N5))
                .child(if slim {
                    Tag::brand(model_label)
                } else {
                    Tag::tone(model_label, TagTone::Neutral)
                }),
        );
        let mut card = hover::root(hover_id, HoverStyle::row(cx), cx)
            .w_full()
            .h(px(STUDIO_CARD_H))
            .cursor_pointer()
            .child(visual);
        if let Some(id) = &local_id
            && hovered
        {
            let id = id.clone();
            card = card.child(
                div()
                    .absolute()
                    .top(px(spacing::N4))
                    .right(px(spacing::N4))
                    .child(
                        icon_action(
                            self,
                            SharedString::from(format!("studio-card-del-{id}")),
                            IconName::X,
                            IconActionTone::Danger,
                            20.0,
                            cx,
                        )
                        .tip(t!("skin.studio.deleteTooltip"))
                        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                        .on_click(cx.listener(move |this, _, _, cx| {
                            cx.stop_propagation();
                            this.studio_delete_local(id.clone(), cx);
                        })),
                    ),
            );
        }
        let selection = match &local_id {
            Some(id) => StudioSelection::Local(id.clone()),
            None => StudioSelection::Official,
        };
        card.on_click(cx.listener(move |this, _, _, cx| {
            this.select_studio_skin(selection.clone(), cx);
        }))
        .into_any_element()
    }

    pub(crate) fn studio_cape_card(
        &self,
        id: &str,
        label: String,
        thumb: Option<Arc<RenderImage>>,
        selected: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let card_id = SharedString::from(format!("studio-cape-{id}"));
        let id_owned = id.to_string();
        let card = selectable_card(card_id, selected, cx)
            .w_full()
            .flex()
            .flex_col()
            .items_center()
            .gap(px(spacing::N7))
            .p(px(spacing::N10))
            .rounded(px(radius::MD))
            .cursor_pointer()
            .on_click(cx.listener(move |this, _, _, cx| {
                this.studio_use_cape(id_owned.clone(), cx);
            }))
            .child(
                div()
                    .h(px(CAPE_THUMB_H))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(if let Some(thumb) = thumb {
                        img(ImageSource::Render(thumb))
                            .h(px(CAPE_THUMB_H))
                            .w(px(CAPE_THUMB_W))
                            .object_fit(ObjectFit::Contain)
                            .into_any_element()
                    } else if id.is_empty() {
                        Icon::new(IconName::X)
                            .size(px(size::ICON_XL))
                            .text_color(rgba(Tone::Neutral.color(cx)))
                            .into_any_element()
                    } else {
                        Icon::new(IconName::Wind)
                            .size(px(size::ICON_XL))
                            .text_color(rgba(Tone::Neutral.color(cx)))
                            .into_any_element()
                    }),
            )
            .child(
                Text::new(label)
                    .tone(if selected {
                        TextTone::Brand
                    } else {
                        TextTone::Secondary
                    })
                    .size(TextSize::Sm)
                    .weight(if selected {
                        FontWeight::SEMIBOLD
                    } else {
                        FontWeight::NORMAL
                    })
                    .max_w_full()
                    .truncate(),
            );
        card.into_any_element()
    }
}
