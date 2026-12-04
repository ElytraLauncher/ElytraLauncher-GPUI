use super::*;

pub(crate) fn field_labeled(label: String, control: AnyElement) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .gap(px(spacing::N4))
        .w_full()
        .child(Text::new(label).size(TextSize::Xs).tone(TextTone::Tertiary))
        .child(control)
        .into_any_element()
}

pub(crate) fn section_label(label: String) -> AnyElement {
    Text::new(label)
        .pt(px(spacing::N2))
        .size(TextSize::Xxs)
        .weight(FontWeight::SEMIBOLD)
        .tone(TextTone::Tertiary)
        .into_any_element()
}

pub(crate) fn pick_world_button(
    label: String,
    placeholder: bool,
    cx: &mut Context<Shell>,
) -> AnyElement {
    interactive_card("world-pick", cx)
        .flex()
        .items_center()
        .gap(px(spacing::N8))
        .h(px(size::CONTROL_H))
        .px(px(spacing::N10))
        .cursor_pointer()
        .on_click(cx.listener(|this, _, _, cx| this.worldmap_pick_folder(cx)))
        .child(
            Text::new(label)
                .flex_1()
                .min_w(px(0.))
                .truncate()
                .size(TextSize::Base)
                .tone(if placeholder {
                    TextTone::Tertiary
                } else {
                    TextTone::Primary
                }),
        )
        .child(Icon::new(IconName::FolderOpen).size(px(size::ICON_XS)))
        .into_any_element()
}
