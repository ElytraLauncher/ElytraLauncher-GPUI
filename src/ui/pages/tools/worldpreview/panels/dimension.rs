use super::super::*;

const DIMENSION_MAX_W: f32 = 180.0;

impl Shell {
    pub(crate) fn world_dimension_panel(
        &self,
        dims: &[String],
        dimension: &str,
        open: bool,
        dims_more: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let head = |label: String, icon: IconName, id: &'static str, cx: &mut Context<Self>| {
            div()
                .id(SharedString::from(id))
                .flex()
                .items_center()
                .gap(px(spacing::N6))
                .px(px(spacing::N10))
                .py(px(spacing::N8))
                .rounded(px(radius::SM))
                .cursor_pointer()
                .on_click(cx.listener(|this, _, _, cx| this.worldmap_toggle_dim_panel(cx)))
                .child(Icon::new(icon).size(px(size::ICON_SM)))
                .child(
                    Text::new(label)
                        .size(TextSize::Sm)
                        .weight(FontWeight::SEMIBOLD)
                        .tone(TextTone::Secondary),
                )
        };

        let mut card = Surface::card().flex().flex_col().shadow_md();

        if !open {
            card = card.child(head(
                t!("worldPreview.dimensions").to_string(),
                IconName::Layers,
                "world-dims-expand",
                cx,
            ));
        } else {
            let mut row = div()
                .flex()
                .items_center()
                .gap(px(spacing::N4))
                .pl(px(spacing::N8))
                .pr(px(spacing::N4))
                .py(px(spacing::N6));
            for (index, id) in dims.iter().take(3).enumerate() {
                row = row.child(self.world_dim_button(index, id, dimension, cx));
            }
            if dims.len() > 3 {
                row = row.child(
                    icon_action(
                        self,
                        "world-dims-more",
                        IconName::Ellipsis,
                        IconActionTone::Neutral,
                        24.,
                        cx,
                    )
                    .on_click(
                        cx.listener(|this, _, _, cx| this.worldmap_toggle_extra_dimensions(cx)),
                    ),
                );
            }
            row = row.child(
                icon_action(
                    self,
                    "world-dims-collapse",
                    IconName::ChevronUp,
                    IconActionTone::Neutral,
                    22.,
                    cx,
                )
                .on_click(cx.listener(|this, _, _, cx| this.worldmap_toggle_dim_panel(cx))),
            );
            card = card.child(row);
            if dims_more && dims.len() > 3 {
                let mut extra = div()
                    .flex()
                    .flex_wrap()
                    .gap(px(spacing::N4))
                    .px(px(spacing::N8))
                    .pb(px(spacing::N8));
                for (offset, id) in dims.iter().skip(3).enumerate() {
                    extra = extra.child(self.world_dim_button(3 + offset, id, dimension, cx));
                }
                card = card.child(extra);
            }
        }

        let card = div()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(card)
            .with_animation(
                SharedString::from(if open {
                    "world-dims-open"
                } else {
                    "world-dims-close"
                }),
                Animation::new(motion::FAST).with_easing(motion::ease),
                move |el, delta| el.opacity(delta),
            );
        div()
            .absolute()
            .top(px(spacing::N12))
            .left_0()
            .right_0()
            .flex()
            .justify_center()
            .child(card)
            .into_any_element()
    }

    fn world_dim_button(
        &self,
        index: usize,
        id: &str,
        dimension: &str,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let active = dimension == id;
        selectable_card(format!("world-dim-{index}"), active, cx)
            .flex_none()
            .max_w(px(DIMENSION_MAX_W))
            .px(px(spacing::N8))
            .py(px(spacing::N5))
            .rounded(px(radius::SM))
            .cursor_pointer()
            .on_click(cx.listener(move |this, _, _, cx| this.worldmap_set_dimension(index, cx)))
            .child(
                Text::new(self.maps.world.dimension_label(id))
                    .size(TextSize::Sm)
                    .tone(if active {
                        TextTone::Brand
                    } else {
                        TextTone::Secondary
                    })
                    .truncate(),
            )
            .into_any_element()
    }
}
