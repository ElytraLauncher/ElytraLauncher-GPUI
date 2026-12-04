use super::*;

const EMPTY_ICON_SIZE: f32 = 44.0;

pub(crate) fn map_zoom_controls(
    shell: &Shell,
    view: &MapView,
    prefix: &'static str,
    reset: Option<MapCamera>,
    horizontal: bool,
    cx: &mut Context<Shell>,
) -> AnyElement {
    let view_in = view.clone();
    let zoom_in = icon_action(
        shell,
        format!("{prefix}-zoom-in"),
        IconName::Plus,
        IconActionTone::Neutral,
        26.,
        cx,
    )
    .on_click(cx.listener(move |_, _, _, cx| {
        view_in.zoom_center(1.25);
        cx.notify();
    }));
    let view_out = view.clone();
    let zoom_out = icon_action(
        shell,
        format!("{prefix}-zoom-out"),
        IconName::Minus,
        IconActionTone::Neutral,
        26.,
        cx,
    )
    .on_click(cx.listener(move |_, _, _, cx| {
        view_out.zoom_center(0.8);
        cx.notify();
    }));
    let view_reset = view.clone();
    let reset_btn = reset.map(|reset| {
        icon_action(
            shell,
            format!("{prefix}-zoom-reset"),
            IconName::RotateCcw,
            IconActionTone::Neutral,
            26.,
            cx,
        )
        .on_click(cx.listener(move |_, _, _, cx| {
            view_reset.set_camera(reset);
            cx.notify();
        }))
    });
    let bar = interactive_card(format!("{prefix}-zoom-bar"), cx)
        .flex()
        .gap(px(spacing::N2))
        .p(px(spacing::N2))
        .rounded(px(radius::MD))
        .shadow_md()
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation());
    let bar = if horizontal {
        bar.flex_row()
    } else {
        bar.flex_col()
    };
    bar.child(zoom_in)
        .child(zoom_out)
        .children(reset_btn)
        .into_any_element()
}

pub(super) fn fmt_download_eta(seconds: u64) -> String {
    let hours = seconds / 3600;
    let minutes = (seconds % 3600) / 60;
    let seconds = seconds % 60;
    if hours > 0 {
        format!("{hours}:{minutes:02}:{seconds:02}")
    } else {
        format!("{minutes}:{seconds:02}")
    }
}

pub(crate) fn map_empty(_shell: &Shell, icon: IconName, title: String, hint: String) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(spacing::N8))
        .p(px(spacing::N24))
        .child(Icon::new(icon).size(px(EMPTY_ICON_SIZE)))
        .child(
            Text::new(title)
                .tone(TextTone::Secondary)
                .size(TextSize::Base),
        )
        .children(
            (!hint.is_empty()).then(|| Text::new(hint).tone(TextTone::Tertiary).size(TextSize::Xs)),
        )
        .into_any_element()
}
