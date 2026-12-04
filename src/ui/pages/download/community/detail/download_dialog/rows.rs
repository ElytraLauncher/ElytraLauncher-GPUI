use super::*;

const INDENT_W: f32 = 13.0;
const ROW_MIN_H: f32 = 34.0;
const VERSION_CONTROL_MAX_W: f32 = 240.0;
const DEPENDENCY_INDENT: f32 = 34.0;

pub(crate) fn meta_row(_shell: &Shell, label: String, value: String) -> AnyElement {
    div()
        .flex()
        .items_baseline()
        .gap(px(spacing::N6))
        .min_w(px(0.))
        .child(
            Text::new(format!("{label}:"))
                .size(TextSize::Sm)
                .line_height(font::LH_NORMAL)
                .tone(TextTone::Tertiary)
                .flex_none(),
        )
        .child(
            Text::new(value)
                .size(TextSize::Sm)
                .line_height(font::LH_NORMAL)
                .tone(TextTone::Primary)
                .flex_1()
                .min_w(px(0.))
                .truncate(),
        )
        .into_any_element()
}

pub(crate) fn section_header(
    id: &'static str,
    label: String,
    count: usize,
    open: bool,
    actions: Option<AnyElement>,
    on_toggle: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    cx: &App,
) -> AnyElement {
    let caret = Icon::new(IconName::ChevronDown)
        .flex_none()
        .size(px(size::ICON_SM))
        .text_color(rgba(Tone::Neutral.color(cx)))
        .with_animation(
            SharedString::from(format!("{id}-caret-{open}")),
            Animation::new(motion::FAST).with_easing(motion::ease),
            move |icon, delta| {
                let angle = if open {
                    -std::f32::consts::FRAC_PI_2 * (1.0 - delta)
                } else {
                    -std::f32::consts::FRAC_PI_2 * delta
                };
                icon.rotate(radians(angle))
            },
        );
    let mut header = div()
        .flex()
        .items_center()
        .gap(px(spacing::N6))
        .pt(px(spacing::N4))
        .pb(px(spacing::N7))
        .child(
            div()
                .id(id)
                .flex()
                .items_center()
                .gap(px(spacing::N6))
                .cursor_pointer()
                .on_click(on_toggle)
                .child(caret)
                .child(
                    Text::new(label)
                        .size(TextSize::Base)
                        .weight(FontWeight::SEMIBOLD)
                        .tone(TextTone::Secondary),
                )
                .child(Tag::tone(count.to_string(), TagTone::Neutral)),
        );
    if let Some(actions) = actions {
        header = header.child(div().flex_1()).child(actions);
    }
    header.into_any_element()
}

pub(crate) fn dependency_list(
    shell: &Shell,
    rows: &[&elytra_domain::game::community::ModDependencyItem],
    optional: bool,
    cx: &mut Context<Shell>,
) -> AnyElement {
    let mut list = Surface::page().flex().flex_col().overflow_hidden();
    for (index, item) in rows.iter().take(RENDER_CAP).enumerate() {
        if index > 0 {
            list = list.child(Divider::horizontal());
        }
        list = list.child(dependency_row(shell, item, optional, cx));
    }
    if rows.len() > RENDER_CAP {
        list = list.child(Divider::horizontal()).child(
            div().px(px(spacing::N10)).py(px(spacing::N8)).child(
                Text::new(
                    t!(
                        "download.detail.modDepsHidden",
                        shown = RENDER_CAP.to_string(),
                        total = rows.len().to_string()
                    )
                    .to_string(),
                )
                .size(TextSize::Sm)
                .tone(TextTone::Tertiary),
            ),
        );
    }
    list.into_any_element()
}

pub(crate) fn dependency_row(
    shell: &Shell,
    item: &elytra_domain::game::community::ModDependencyItem,
    optional: bool,
    cx: &mut Context<Shell>,
) -> AnyElement {
    let is_root = !optional || item.root_optional.as_deref() == Some(item.project_id.as_str());
    let selected = shell
        .community
        .download
        .as_ref()
        .is_some_and(|state| state.selected_optional.contains(&item.project_id));
    let group_error = optional
        && is_root
        && shell
            .community
            .download
            .as_ref()
            .and_then(|state| state.plan.as_ref())
            .is_some_and(|plan| {
                plan.items.iter().any(|row| {
                    row.root_optional.as_deref() == Some(item.project_id.as_str())
                        && row.error.is_some()
                })
            });
    let available = !item.installed
        && item.error.is_none()
        && !group_error
        && !item.url.is_empty()
        && !item.filename.is_empty();
    let mut row = div()
        .id(SharedString::from(format!("cd-plan-{}", item.project_id)))
        .flex()
        .items_center()
        .gap(px(spacing::N8))
        .w_full()
        .min_w(px(0.))
        .min_h(px(ROW_MIN_H))
        .px(px(spacing::N10))
        .py(px(spacing::N8));
    if optional && !is_root {
        row = row.pl(px(DEPENDENCY_INDENT));
    }
    if item.installed {
        row = row.bg(rgba(Tone::Neutral.color(cx) & 0xFFFFFF14));
    }
    if optional && is_root {
        let project_id = item.project_id.clone();
        let checkbox_id = SharedString::from(format!("cd-opt-{}", item.project_id));
        row = row.child(
            div()
                .id(checkbox_id)
                .flex_none()
                .size(px(size::ICON_MD))
                .flex()
                .items_center()
                .justify_center()
                .opacity(if available { 1.0 } else { 0.5 })
                .cursor_pointer()
                .on_click(cx.listener(move |this, _, _, cx| {
                    if available {
                        this.toggle_community_optional(project_id.clone(), cx);
                    }
                }))
                .child(marker(selected, size::ICON_MD, MarkerStyle::Check, cx)),
        );
    } else if optional {
        row = row.child(
            Text::new("↳")
                .size(TextSize::Sm)
                .tone(TextTone::Tertiary)
                .flex_none()
                .w(px(INDENT_W)),
        );
    }

    let mut main = div()
        .flex()
        .flex_col()
        .gap(px(spacing::N2))
        .flex_1()
        .min_w(px(0.))
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap(px(spacing::N6))
                .min_w(px(0.))
                .child(
                    Text::new(item.name.clone())
                        .size(TextSize::Base)
                        .weight(FontWeight::MEDIUM)
                        .tone(if item.error.is_some() {
                            TextTone::Danger
                        } else if optional && !is_root {
                            TextTone::Secondary
                        } else {
                            TextTone::Primary
                        })
                        .min_w(px(0.))
                        .truncate(),
                )
                .children((!item.loader.is_empty()).then(|| loader_badge(shell, &item.loader)))
                .children(item.installed.then(|| {
                    div()
                        .id(SharedString::from(format!(
                            "cd-installed-{}",
                            item.project_id
                        )))
                        .flex_none()
                        .flex()
                        .items_center()
                        .tip(t!("download.detail.modDepsInstalled").to_string())
                        .child(
                            Icon::new(IconName::CircleCheck)
                                .size(px(size::ICON_SM))
                                .text_color(rgba(Tone::Success.color(cx))),
                        )
                }))
                .children(
                    (!item.installed)
                        .then_some(item.installed_version_label.as_ref())
                        .flatten()
                        .map(|version| {
                            div()
                                .id(SharedString::from(format!(
                                    "cd-installed-other-{}",
                                    item.project_id
                                )))
                                .flex_none()
                                .flex()
                                .items_center()
                                .tip(
                                    t!(
                                        "download.detail.modDepsInstalledOther",
                                        version = version.clone()
                                    )
                                    .to_string(),
                                )
                                .child(
                                    Icon::new(IconName::Info)
                                        .size(px(size::ICON_SM))
                                        .text_color(rgba(Tone::Neutral.color(cx))),
                                )
                        }),
                ),
        );
    if let Some(error) = &item.error {
        main = main.child(
            Text::new(format_community_error(error))
                .size(TextSize::Sm)
                .line_height(font::LH_NORMAL)
                .tone(TextTone::Danger),
        );
    }
    row = row.child(main).child(version_control(shell, item, cx));
    row.into_any_element()
}

pub(crate) fn version_control(
    shell: &Shell,
    item: &elytra_domain::game::community::ModDependencyItem,
    cx: &mut Context<Shell>,
) -> AnyElement {
    if item.installed || item.candidates.is_empty() {
        return div()
            .flex_none()
            .w(relative(0.3))
            .min_w(px(size::FIELD_MIN_W))
            .max_w(px(VERSION_CONTROL_MAX_W))
            .flex()
            .justify_end()
            .child(
                Text::new(if item.filename.is_empty() {
                    item.version_label.clone()
                } else {
                    item.filename.clone()
                })
                .size(TextSize::Sm)
                .tone(TextTone::Secondary)
                .min_w(px(0.))
                .truncate(),
            )
            .into_any_element();
    }
    let values: Vec<String> = item
        .candidates
        .iter()
        .map(|candidate| candidate.version_id.clone())
        .collect();
    let options: Vec<SelectOption> = item
        .candidates
        .iter()
        .map(|candidate| {
            let label = if candidate.version_type == "beta" || candidate.version_type == "alpha" {
                format!("{} · {}", candidate.version_label, candidate.version_type)
            } else {
                candidate.version_label.clone()
            };
            SelectOption::new(label)
        })
        .collect();
    let current = item
        .candidates
        .iter()
        .find(|candidate| candidate.version_id == item.version_id)
        .map(|candidate| {
            if candidate.version_type == "beta" || candidate.version_type == "alpha" {
                format!("{} · {}", candidate.version_label, candidate.version_type)
            } else {
                candidate.version_label.clone()
            }
        })
        .unwrap_or_else(|| item.version_label.clone());
    let project_id = item.project_id.clone();
    div()
        .flex_none()
        .w(relative(0.3))
        .min_w(px(size::FIELD_MIN_W))
        .max_w(px(VERSION_CONTROL_MAX_W))
        .child(drop_select(
            shell,
            SharedString::from(format!("cd-dep-version-{}", item.project_id)),
            current,
            options,
            Rc::new(move |index, this, cx| {
                let Some(version_id) = values.get(index).cloned() else {
                    return;
                };
                this.change_community_dependency_version(project_id.clone(), version_id, cx);
            }),
            cx,
        ))
        .into_any_element()
}
