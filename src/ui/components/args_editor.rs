//! 单行参数输入 + 已添加列表：Enter/按钮添加，逐条删除；超过 4 条时列表内部滚动。
//! 全局启动设置与实例启动设置共用，保证两处交互和视觉一致。

use std::rc::Rc;

use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;
use gpui_kit::component::input::InputState;
use gpui_kit::*;
use rust_i18n::t;

use crate::app::Shell;
use crate::ui::components::activation::ActivateExt;
use crate::ui::components::button::{ButtonSize, ButtonTone, action_button};
use crate::ui::components::controls;
use crate::ui::components::tooltip::TooltipExt;
use crate::ui::motion::HoverConfig;
use crate::ui::theme::*;

pub(crate) type ArgAddHandler = Rc<dyn Fn(&mut Shell, &mut Window, &mut Context<Shell>)>;
pub(crate) type ArgRemoveHandler = Rc<dyn Fn(&mut Shell, usize, &mut Context<Shell>)>;

pub(crate) struct ArgsEditorSpec<'a> {
    pub input: &'a Entity<InputState>,
    pub items: &'a [String],
    pub scroll: &'a ScrollHandle,
    pub add_id: &'static str,
    pub list_id: &'static str,
    pub remove_prefix: &'static str,
    pub on_add: ArgAddHandler,
    pub on_remove: ArgRemoveHandler,
}

pub(crate) fn args_editor(
    shell: &Shell,
    spec: ArgsEditorSpec<'_>,
    cx: &mut Context<Shell>,
) -> AnyElement {
    let ArgsEditorSpec {
        input,
        items,
        scroll,
        add_id,
        list_id,
        remove_prefix,
        on_add,
        on_remove,
    } = spec;
    let add = action_button(
        shell,
        add_id,
        Some(IconName::Plus),
        t!("settings.jdk.addArg").to_string(),
        ButtonTone::Secondary,
        ButtonSize::Md,
        false,
        cx,
    )
    .activate(cx, move |this, window, cx| on_add(this, window, cx));

    let rows: Vec<AnyElement> = items
        .iter()
        .enumerate()
        .map(|(index, arg)| {
            let id = SharedString::from(format!("{remove_prefix}-{index}"));
            let remove = on_remove.clone();
            div()
                .flex()
                .items_center()
                .gap(px(spacing::N8))
                .h(px(size::ROW_H))
                .px(px(spacing::N8))
                .rounded(px(radius::SM))
                .bg(rgba(shell.palette.surface_hover))
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .overflow_hidden()
                        .text_ellipsis()
                        .text_size(px(font::XS))
                        .text_color(rgba(shell.palette.text_secondary))
                        .child(arg.clone()),
                )
                .child(
                    shell
                        .hoverable(
                            id,
                            HoverConfig::new()
                                .bg(color::TRANSPARENT, shell.palette.danger_bg)
                                .fg(shell.palette.text_tertiary, shell.palette.danger)
                                .radius(radius::SM),
                            cx,
                        )
                        .tip(t!("common.action.delete"))
                        .size(px(size::ICON_BOX))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(px(radius::SM))
                        .cursor_pointer()
                        .on_click(cx.listener(move |this, _, _, cx| {
                            remove(this, index, cx);
                            cx.notify();
                        }))
                        .child(Icon::new(IconName::X).size(px(size::ICON_XS)))
                        .into_any_element(),
                )
                .into_any_element()
        })
        .collect();

    div()
        .flex()
        .flex_col()
        .gap(px(spacing::N8))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(spacing::N8))
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .child(controls::text_field_clear(shell, input)),
                )
                .child(add),
        )
        .children((!items.is_empty()).then(|| {
            div()
                .id(SharedString::from(list_id))
                .flex()
                .flex_col()
                .gap(px(spacing::N4))
                .max_h(px(size::ROW_H * 4.0 + spacing::N4 * 3.0))
                .track_scroll(scroll)
                .on_scroll(|_, _, cx| cx.stop_propagation())
                .overflow_y_scroll()
                .children(rows)
        }))
        .into_any_element()
}
