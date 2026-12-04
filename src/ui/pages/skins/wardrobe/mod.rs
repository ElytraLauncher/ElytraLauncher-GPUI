use super::*;

mod body;
mod cards;

impl Shell {
    pub(crate) fn studio_wardrobe(&self, cx: &mut Context<Self>) -> AnyElement {
        let studio = &self.skin.studio;
        let premium = self.studio_premium();

        let tab =
            |index: usize, icon: IconName, label: String, active: bool, cx: &mut Context<Self>| {
                selectable_card(format!("studio-tab-{index}"), active, cx)
                    .flex()
                    .items_center()
                    .gap(px(spacing::N6))
                    .px(px(spacing::N12))
                    .py(px(spacing::N5))
                    .rounded(px(radius::SM))
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.skin.studio.tab = index;
                        cx.notify();
                    }))
                    .child(
                        Icon::new(icon)
                            .size(px(size::ICON_SM))
                            .text_color(rgba(if active {
                                Tone::Brand.color(cx)
                            } else {
                                Tone::Neutral.color(cx)
                            })),
                    )
                    .child(
                        Text::new(label)
                            .tone(if active {
                                TextTone::Brand
                            } else {
                                TextTone::Secondary
                            })
                            .size(TextSize::Base)
                            .weight(if active {
                                FontWeight::SEMIBOLD
                            } else {
                                FontWeight::MEDIUM
                            }),
                    )
            };
        let tabs = Surface::muted()
            .flex()
            .items_center()
            .gap(px(spacing::N2))
            .p(px(spacing::N2))
            .rounded(px(radius::SM))
            .child(tab(
                0,
                IconName::Shirt,
                t!("skin.studio.tabSkins").to_string(),
                studio.tab == 0,
                cx,
            ))
            .child(tab(
                1,
                IconName::Wind,
                t!("skin.studio.tabCapes").to_string(),
                studio.tab == 1,
                cx,
            ));

        let mut seen = std::collections::HashSet::new();
        if !studio.official_skin.is_empty() {
            seen.insert(studio.official_skin.clone());
        }
        let local_entries: Vec<&elytra_domain::auth::skins::LocalSkinView> = studio
            .local
            .iter()
            .filter(|item| item.skin.is_empty() || seen.insert(item.skin.clone()))
            .collect();
        let count = local_entries.len();
        let right_label = if studio.tab == 0 {
            (count > 0).then(|| t!("skin.studio.favorites", count = count.to_string()).to_string())
        } else if premium && !studio.capes.is_empty() {
            Some(
                if studio.capes.iter().any(|cape| cape.active) {
                    t!("skin.studio.equipped")
                } else {
                    t!("skin.studio.notEquipped")
                }
                .to_string(),
            )
        } else {
            None
        };
        let header =
            div()
                .flex_none()
                .flex()
                .flex_col()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(px(spacing::N12))
                        .px(px(spacing::N16))
                        .py(px(spacing::N9))
                        .child(tabs)
                        .children(right_label.map(|label| {
                            Text::new(label).tone(TextTone::Tertiary).size(TextSize::Sm)
                        })),
                )
                .child(Divider::horizontal());

        let body = self.studio_wardrobe_body(cx);
        let footer = (!premium
            || studio.official_error.is_some()
            || studio.error.is_some()
            || studio.capes_error.is_some()
            || studio.local_error.is_some())
        .then(|| {
            div()
                .flex_none()
                .flex()
                .flex_col()
                .child(Divider::horizontal())
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(spacing::N6))
                        .px(px(spacing::N16))
                        .pt(px(spacing::N10))
                        .pb(px(spacing::N12))
                        .children((!premium).then(|| {
                            Text::new(t!("skin.studio.footerHint").to_string())
                                .tone(TextTone::Tertiary)
                                .size(TextSize::Sm)
                        }))
                        .children(studio.official_error.clone().map(|error| {
                            Text::new(error).tone(TextTone::Danger).size(TextSize::Sm)
                        }))
                        .children(studio.capes_error.clone().map(|error| {
                            Text::new(error).tone(TextTone::Danger).size(TextSize::Sm)
                        }))
                        .children(studio.local_error.clone().map(|error| {
                            Text::new(error).tone(TextTone::Danger).size(TextSize::Sm)
                        }))
                        .children(studio.error.clone().map(|error| {
                            Text::new(error).tone(TextTone::Danger).size(TextSize::Sm)
                        })),
                )
        });

        div()
            .flex_1()
            .min_w(px(0.0))
            .h_full()
            .min_h_0()
            .flex()
            .flex_col()
            .child(header)
            .child(transition::switch_in(
                SharedString::from(format!("skin-studio-tab-{}", studio.tab)),
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scrollbar()
                    .child(body),
            ))
            .children(footer)
            .into_any_element()
    }
}
