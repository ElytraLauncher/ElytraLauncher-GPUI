//! 原生 GPUI tooltip：只负责构造统一样式的气泡，显示/定位由框架处理。

use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::*;

/// 给任意交互元素挂原生 tooltip；文案由调用方本地化。
pub(crate) trait TooltipExt: StatefulInteractiveElement + Sized {
    fn tip(self, text: impl Into<SharedString>) -> Self {
        let text = text.into();
        self.tooltip(move |window, cx| Tooltip::new(text.clone()).build(window, cx))
    }
}

impl<T: StatefulInteractiveElement + Sized> TooltipExt for T {}
