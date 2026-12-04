use std::collections::HashMap;
use std::hash::{Hash, Hasher};

use gpui_kit::*;

#[derive(Clone, Copy, Default)]
struct HoverState {
    hovered: bool,
    key: u64,
}

#[derive(Default)]
struct HoverRegistry {
    states: HashMap<ElementId, HoverState>,
}

impl Global for HoverRegistry {}

pub(crate) fn install(cx: &mut App) {
    if !cx.has_global::<HoverRegistry>() {
        cx.set_global(HoverRegistry::default());
    }
}

fn state(id: &ElementId, cx: &App) -> HoverState {
    cx.try_global::<HoverRegistry>()
        .and_then(|registry| registry.states.get(id).copied())
        .unwrap_or_default()
}

/// 读取当前 hover 状态与动画代际。
pub(crate) fn status(id: impl Into<ElementId>, cx: &App) -> (bool, u64) {
    let state = state(&id.into(), cx);
    (state.hovered, state.key)
}

/// 把 hover 状态挂到任意 InteractiveElement 上；兼容 Base Button 等已有元素。
pub(crate) fn track<E: StatefulInteractiveElement>(
    element: E,
    id: impl Into<ElementId>,
    cx: &App,
) -> E {
    let _ = cx;
    let event_id = id.into();
    element.on_hover(move |is_hovered: &bool, _, cx| {
        let changed = {
            let registry = cx.global_mut::<HoverRegistry>();
            let entry = registry.states.entry(event_id.clone()).or_default();
            if entry.hovered == *is_hovered {
                false
            } else {
                entry.hovered = *is_hovered;
                entry.key += 1;
                true
            }
        };
        if changed {
            cx.refresh_windows();
        }
    })
}

pub(crate) fn element_key(id: &ElementId) -> u64 {
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    id.hash(&mut hasher);
    hasher.finish()
}

pub(super) fn update(id: ElementId, is_hovered: bool, cx: &mut App) {
    let changed = {
        let registry = cx.global_mut::<HoverRegistry>();
        let entry = registry.states.entry(id).or_default();
        if entry.hovered == is_hovered {
            false
        } else {
            entry.hovered = is_hovered;
            entry.key += 1;
            true
        }
    };
    if changed {
        cx.refresh_windows();
    }
}

pub(crate) fn reset(id: impl Into<ElementId>, cx: &mut App) {
    if cx.has_global::<HoverRegistry>() {
        cx.global_mut::<HoverRegistry>().states.remove(&id.into());
        cx.refresh_windows();
    }
}

pub(crate) fn reset_all(cx: &mut App) {
    if cx.has_global::<HoverRegistry>() {
        cx.global_mut::<HoverRegistry>().states.clear();
        cx.refresh_windows();
    }
}

#[cfg(test)]
mod tests {
    use gpui_kit::ElementId;

    use super::element_key;

    #[test]
    fn element_key_is_stable_and_distinct() {
        let first: ElementId = "hover-test".into();
        let second: ElementId = "hover-other".into();
        assert_eq!(element_key(&first), element_key(&first));
        assert_ne!(element_key(&first), element_key(&second));
    }
}
