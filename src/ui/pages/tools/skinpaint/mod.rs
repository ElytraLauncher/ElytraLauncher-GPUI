//! 工具箱：皮肤绘画器（对齐 Tauri SkinPainterTool 布局：工具栏 / 画布 / 预览 / 底栏四张卡）。

use std::rc::Rc;

use crate::ui::ds::icon::Icon;
use crate::ui::ds::icon::IconName;
use gpui_kit::*;
use rust_i18n::t;

use crate::app::{PaintPickerPart, PopupId, Shell, SkinEditMode, SkinTool};
use crate::ui::components::activation::ActivateExt;
use crate::ui::components::controls;
use crate::ui::ds::button::{ButtonTone, button as ui_button};
use crate::ui::ds::divider::Divider;
use crate::ui::ds::hover::HoverRoot;
use crate::ui::ds::icon_button::IconButton;
use crate::ui::ds::segmented::{SegmentedControl, SegmentedItem, SegmentedStyle, segmented};
use crate::ui::ds::surface::{Surface, color_swatch, selectable_card};
use crate::ui::ds::text::{Text, TextSize, TextTone};
use crate::ui::ds::tooltip::TooltipExt;
use crate::ui::theme::*;

/// 部位标注（对齐 Tauri EDITOR_REGIONS：x/y/w/h 为 64 皮肤像素坐标）。
const REGIONS: [(u32, u32, u32, u32, u32); 12] = [
    (0, 0, 32, 16, 0xF59E0BFF),
    (32, 0, 32, 16, 0xFCD34DFF),
    (0, 16, 16, 16, 0xEF4444FF),
    (16, 16, 24, 16, 0x4F8EF7FF),
    (40, 16, 16, 16, 0x10B981FF),
    (0, 32, 16, 16, 0xFCA5A5FF),
    (16, 32, 24, 16, 0x93C5FDFF),
    (40, 32, 16, 16, 0x6EE7B7FF),
    (0, 48, 16, 16, 0xF9A8D4FF),
    (16, 48, 16, 16, 0xEC4899FF),
    (32, 48, 16, 16, 0x8B5CF6FF),
    (48, 48, 16, 16, 0xC4B5FDFF),
];

type PaintAction = Rc<dyn Fn(&mut Shell, &mut Context<Shell>)>;

/// 与 `REGIONS` 一一对应的部位名。
const REGION_KEYS: [&str; 12] = [
    "tools.skinpainter.regions.head",
    "tools.skinpainter.regions.hat",
    "tools.skinpainter.regions.rightLeg",
    "tools.skinpainter.regions.body",
    "tools.skinpainter.regions.rightArm",
    "tools.skinpainter.regions.rightPants",
    "tools.skinpainter.regions.jacket",
    "tools.skinpainter.regions.rightSleeve",
    "tools.skinpainter.regions.leftPants",
    "tools.skinpainter.regions.leftLeg",
    "tools.skinpainter.regions.leftArm",
    "tools.skinpainter.regions.leftSleeve",
];

mod canvas;
mod card;
mod footer;
mod header;
mod palette;
mod preview;
mod toolbar;

impl Shell {
    pub(crate) fn tool_skinpaint_panel(&self, cx: &mut Context<Self>) -> AnyElement {
        let header = self.paint_header(cx);
        let tools_card = self.paint_tools(cx);
        let canvas_card = self.paint_canvas(cx);
        let preview_card = self.paint_preview(cx);
        let footer = self.paint_footer(cx);

        let body = div()
            .flex()
            .flex_row()
            .flex_1()
            .w_full()
            .min_w(px(0.))
            .min_h(px(0.))
            .overflow_hidden()
            .gap(px(spacing::N10))
            .child(tools_card);
        let body = if self.skin.edit_mode == SkinEditMode::Model {
            body.child(preview_card)
        } else {
            body.child(canvas_card).child(preview_card)
        };

        let mut root = div()
            .relative()
            .flex()
            .flex_col()
            .w_full()
            .h_full()
            .min_w(px(0.))
            .min_h(px(0.))
            .gap(px(spacing::N10))
            .track_focus(&self.window.focus_handle)
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, _, cx| {
                let key = event.keystroke.key.to_ascii_lowercase();
                if key == "space" {
                    if this.skin.paint_tool_before_space.is_none() {
                        this.skin.paint_tool_before_space = Some(this.skin.tool);
                        this.skin.tool = SkinTool::Hand;
                    }
                    cx.stop_propagation();
                    cx.notify();
                    return;
                }
                if event.keystroke.modifiers.control || event.keystroke.modifiers.platform {
                    cx.stop_propagation();
                    if key == "z" && !event.keystroke.modifiers.shift {
                        this.undo_skin();
                    } else if key == "y" || (key == "z" && event.keystroke.modifiers.shift) {
                        this.redo_skin();
                    }
                    cx.notify();
                    return;
                }
                if event.keystroke.modifiers.alt {
                    return;
                }
                let tool = match key.as_str() {
                    "b" => Some(SkinTool::Brush),
                    "e" => Some(SkinTool::Eraser),
                    "g" => Some(SkinTool::Fill),
                    "i" => Some(SkinTool::Picker),
                    "h" => Some(SkinTool::Hand),
                    _ => None,
                };
                if let Some(tool) = tool {
                    this.skin.tool = tool;
                    cx.stop_propagation();
                    cx.notify();
                }
            }))
            .on_key_up(cx.listener(|this, event: &KeyUpEvent, _, cx| {
                if event.keystroke.key.eq_ignore_ascii_case("space")
                    && let Some(tool) = this.skin.paint_tool_before_space.take()
                {
                    this.skin.tool = tool;
                    cx.notify();
                }
            }))
            .child(header)
            .child(body);
        root = root.child(footer);
        if self.tools.paint_palette_open {
            root = root.child(self.paint_palette_popup(cx));
        }
        root.into_any_element()
    }
}
