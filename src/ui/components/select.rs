//! 下拉选择兼容层：保留旧调用入口，内部使用 `ui::ds::Select`。

use std::rc::Rc;

use gpui_kit::*;

use crate::app::Shell;
use crate::ui::ds::select::{Select as DsSelect, SelectOption as DsOption};

/// 下拉选项回调（索引、Shell、上下文）。
pub(crate) type PickHandler = Rc<dyn Fn(usize, &mut Shell, &mut Context<Shell>)>;

pub(crate) struct SelectOption {
    pub label: String,
    pub desc: String,
}

impl SelectOption {
    pub(crate) fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            desc: String::new(),
        }
    }

    pub(crate) fn with_desc(label: impl Into<String>, desc: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            desc: desc.into(),
        }
    }
}

/// 通用下拉：Base Popover 管理开合与关闭，选项列表由 ds 负责。
pub(crate) fn drop_select(
    _shell: &Shell,
    id: impl Into<SharedString>,
    current: String,
    options: Vec<SelectOption>,
    on_pick: PickHandler,
    cx: &mut Context<Shell>,
) -> AnyElement {
    let id: SharedString = id.into();
    let selected = options.iter().position(|option| option.label == current);
    let ds_options = options
        .into_iter()
        .map(|option| {
            if option.desc.is_empty() {
                DsOption::new(option.label)
            } else {
                DsOption::with_desc(option.label, option.desc)
            }
        })
        .collect();
    let shell = cx.entity();

    DsSelect::new(id, ds_options, selected)
        .placeholder(current)
        .on_select(move |index, _window, cx| {
            shell.update(cx, |shell, cx| on_pick(index, shell, cx));
        })
        .into_any_element()
}
