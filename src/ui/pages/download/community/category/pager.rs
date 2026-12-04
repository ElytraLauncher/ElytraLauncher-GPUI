use super::*;

pub(crate) fn pager_controls(
    page: u32,
    total_pages: u32,
    aggregate: bool,
    has_more: bool,
) -> PagerControls {
    PagerControls {
        prev_disabled: page <= 1,
        next_disabled: if aggregate {
            !has_more
        } else {
            page >= total_pages
        },
    }
}

pub(crate) fn pager(
    _shell: &Shell,
    tab: DownloadTab,
    page: u32,
    total_pages: u32,
    aggregate: bool,
    has_more: bool,
    cx: &mut Context<Shell>,
) -> AnyElement {
    let PagerControls {
        prev_disabled,
        next_disabled,
    } = pager_controls(page, total_pages, aggregate, has_more);
    let page_label = if aggregate {
        t!("download.search.pageLabel", page = page.to_string()).to_string()
    } else {
        format!("{page} / {total_pages}")
    };
    let mut prev = ui_button("cs-prev", ButtonTone::Secondary, prev_disabled, cx)
        .h(px(size::BUTTON_H_SM))
        .child(t!("download.search.prev").to_string());
    if !prev_disabled {
        prev = prev.activate(cx, move |this, _, cx| {
            if let Some(state) = this
                .community
                .searches
                .get_mut(tab.community_index().unwrap_or(0))
            {
                state.page = state.page.saturating_sub(1).max(1);
            }
            this.search_community_category(tab, cx);
        });
    }
    let mut next = ui_button("cs-next", ButtonTone::Secondary, next_disabled, cx)
        .h(px(size::BUTTON_H_SM))
        .child(t!("download.search.next").to_string());
    if !next_disabled {
        next = next.activate(cx, move |this, _, cx| {
            if let Some(state) = this
                .community
                .searches
                .get_mut(tab.community_index().unwrap_or(0))
            {
                state.page = state.page.saturating_add(1);
            }
            this.search_community_category(tab, cx);
        });
    }
    div()
        .flex()
        .items_center()
        .justify_end()
        .gap(px(spacing::N8))
        .px(px(spacing::N12))
        .py(px(spacing::N8))
        .child(prev)
        .child(
            Text::new(page_label)
                .size(TextSize::Sm)
                .tone(TextTone::Tertiary),
        )
        .child(next)
        .into_any_element()
}

#[cfg(test)]
mod pager_tests {
    use super::pager_controls;

    #[test]
    fn first_page_disables_prev() {
        let controls = pager_controls(1, 5, false, false);
        assert!(controls.prev_disabled);
        assert!(!controls.next_disabled);
    }

    #[test]
    fn last_page_disables_next() {
        let controls = pager_controls(5, 5, false, false);
        assert!(!controls.prev_disabled);
        assert!(controls.next_disabled);
    }

    #[test]
    fn aggregate_follows_has_more() {
        let more = pager_controls(1, 1, true, true);
        assert!(more.prev_disabled);
        assert!(!more.next_disabled);
        let end = pager_controls(2, 1, true, false);
        assert!(!end.prev_disabled);
        assert!(end.next_disabled);
    }

    #[test]
    fn single_page_disables_both_edges() {
        let controls = pager_controls(1, 1, false, false);
        assert!(controls.prev_disabled);
        assert!(controls.next_disabled);
    }
}
