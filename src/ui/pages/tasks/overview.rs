use super::*;

const PROGRESS_MIN_W: f32 = 60.0;

impl Shell {
    pub(crate) fn tasks_overview(
        &self,
        total_percent: f32,
        total_done: u64,
        total_all: u64,
        total_speed: u64,
        eta: Option<u64>,
    ) -> AnyElement {
        let stat = |label: String, value: String| {
            div()
                .flex()
                .flex_col()
                .gap(px(spacing::N2))
                .child(
                    Text::new(label)
                        .tone(TextTone::Tertiary)
                        .size(TextSize::Xs)
                        .weight(FontWeight::SEMIBOLD),
                )
                .child(
                    Text::new(value)
                        .tone(TextTone::Primary)
                        .size(TextSize::Lg)
                        .weight(FontWeight::BOLD),
                )
                .into_any_element()
        };
        Surface::card()
            .flex()
            .items_center()
            .gap(px(spacing::N28))
            .p(px(spacing::N16))
            .px(px(spacing::N20))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(spacing::N14))
                    .flex_1()
                    .min_w(px(0.))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(spacing::N2))
                            .child(
                                Text::new(format!("{}", total_percent.floor() as u32))
                                    .tone(TextTone::Brand)
                                    .size(TextSize::Display)
                                    .weight(FontWeight::BOLD),
                            )
                            .child(
                                Text::new("%")
                                    .tone(TextTone::Brand)
                                    .size(TextSize::Md)
                                    .weight(FontWeight::BOLD),
                            ),
                    )
                    .child(
                        div().flex().flex_1().min_w(px(PROGRESS_MIN_W)).child(
                            ProgressBar::new("tasks-overview-progress", total_percent, 8.0)
                                .tone(ProgressTone::Brand),
                        ),
                    )
                    .child(
                        Text::new(t!(
                            "tasks.overview.count",
                            count = self.install.tasks.len().to_string()
                        ))
                        .tone(TextTone::Tertiary)
                        .size(TextSize::Sm),
                    ),
            )
            .child(
                div()
                    .flex()
                    .gap(px(spacing::N24))
                    .child(stat(
                        t!("tasks.overview.speed").to_string(),
                        fmt_speed(total_speed),
                    ))
                    .child(stat(t!("tasks.overview.eta").to_string(), fmt_eta(eta)))
                    .child(stat(
                        t!("tasks.overview.remainingFiles").to_string(),
                        total_all.saturating_sub(total_done).to_string(),
                    )),
            )
            .into_any_element()
    }
}
