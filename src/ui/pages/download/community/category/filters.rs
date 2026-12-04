use super::*;

pub(crate) fn tag_supports(tag: &str, source: &str) -> bool {
    if tag.is_empty() || source == "all" {
        return true;
    }
    let (curseforge, modrinth) = tag.split_once('/').unwrap_or((tag, ""));
    match source {
        "curseforge" => !curseforge.is_empty(),
        "modrinth" => !modrinth.is_empty(),
        _ => true,
    }
}

pub(crate) fn tags_for(tab: DownloadTab) -> &'static [TagOption] {
    match tab {
        DownloadTab::Mod => MOD_TAGS,
        DownloadTab::Modpack => MODPACK_TAGS,
        DownloadTab::Datapack => DATAPACK_TAGS,
        DownloadTab::Resourcepack => RESOURCEPACK_TAGS,
        DownloadTab::Shaderpack => SHADER_TAGS,
        DownloadTab::Worlds => WORLD_TAGS,
        DownloadTab::Vanilla => &[],
    }
}

/// 搜索表单里被下拉绑定的筛选项。
#[derive(Clone, Copy)]
pub(crate) enum FilterKey {
    Source,
    Version,
    Loader,
    Tag,
    Sort,
}

/// 统一“选中 → 写回状态 → 回到第 1 页 → 重新搜索”的下拉样板。
pub(crate) fn bound_select(
    shell: &Shell,
    id: &'static str,
    key: FilterKey,
    current: String,
    options: Vec<(String, String)>,
    tab: DownloadTab,
    cx: &mut Context<Shell>,
) -> AnyElement {
    let values: Vec<String> = options.iter().map(|(value, _)| value.clone()).collect();
    controls::select_field(
        shell,
        id,
        current,
        options,
        std::rc::Rc::new(move |index, this, cx| {
            let Some(value) = values.get(index).cloned() else {
                return;
            };
            if let Some(state) = this
                .community
                .searches
                .get_mut(tab.community_index().unwrap_or(0))
            {
                match key {
                    FilterKey::Source => state.source = value,
                    FilterKey::Version => state.game_version = value,
                    FilterKey::Loader => state.loader = value,
                    FilterKey::Tag => {
                        state.tag = value;
                        if !tag_supports(&state.tag, &state.source) {
                            state.source = "all".to_string();
                        }
                    }
                    FilterKey::Sort => state.sort = value,
                }
                state.page = 1;
            }
            this.search_community_category(tab, cx);
        }),
        cx,
    )
}

/// 搜索表单的一格：标签 + 控件作为一个整体紧贴排列，`grow` 是该整体在行内占的宽度权重
/// （例如 input 行 6:2:2 传 3.0 / 1.0 / 1.0）。
pub(crate) fn filter_field(
    shell: &Shell,
    label: String,
    control: AnyElement,
    grow: f32,
) -> AnyElement {
    div()
        .flex_1()
        .flex_grow(grow)
        .min_w(px(0.))
        .child(field_row(shell, FieldRow::new(label, control).auto_label()))
        .into_any_element()
}
