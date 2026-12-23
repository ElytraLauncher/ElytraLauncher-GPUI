# Design System

## 原则

- **只用 base**：`gpui-kit` 只启用 `assets` / `gpui-pre` / `x11`（`base` 随门面提供），禁止 `gpui_kit::component`。预制视觉层不再进入项目。
- **token 先行**：颜色、间距、圆角、字号、动效一律引用 `src/ui/theme`，不在页面写裸值。
- **比例布局**：页面结构列宽优先 `relative + min_w + max_w`，禁止用固定窗口宽度乘系数；固定像素只用于控件尺寸和最小可用宽度。
- **行为归 Base，外观归 ds**：编辑、焦点、弹层定位、键盘导航由 `gpui_kit::base` 负责；`src/ui/ds` 只组合外观和部件。
- **组件不依赖 Shell**：`ui/ds` 不接收 `&Shell` / `&Context<Shell>`，文案由调用方传入。
- **键盘可达**：可聚焦元素显式 `track_focus` / `tab_stop`；弹层 Escape 关闭并恢复焦点。
- **状态可见**：hover / focus / selected / disabled / loading / error 必须有明确、稳定的外观。

## 依赖

```toml
gpui-kit = { version = "=1.1.0", default-features = false, features = ["assets", "gpui-pre", "x11"] }
```

`gpui_kit::base` 提供行为原语，`gpui_kit::assets` 提供 Lucide 图标。不要再引入 `gpui-component`；`cargo tree -e features -i gpui-component` 必须为空。

## 分层

| 层 | 路径 | 职责 |
|---|---|---|
| Token | `src/ui/theme/` | Palette 预设、主题投影、间距/圆角/字号/动效 |
| 原语 | `src/ui/ds/` | `Icon`、`Input`、`ScrollArea`、`Slider`、`Collapsible`、`Spinner`、`Tooltip` |
| 组合 | `src/ui/components/` | 项目内的业务组件与部件组合 |
| 页面 | `src/ui/pages/` | 数据、布局和文案；不写视觉样式 |

依赖方向只能是页面 → 组合 → 原语 → Base。

## 主题

- `Palette` 仍是持久化/自定义主题的唯一颜色格式（Grass / End / Nether / Ice）。
- `Shell.palette` 是主题动画的写路径；`ElytraTheme` 是只读全局投影，`ds` 组件从这里读取当前 palette。
- `theme/kit.rs` 把 `Palette` 投影为 `gpui_base::Theme`：`tokens`、scrollbar、resizable。
- 主题切换对 palette 做 200ms 插值，每帧同步 Base；Base 的默认颜色、滚动条、选择色都必须在投影里显式覆盖。
- Base 的 `SemanticThemeTokens` 只承载它支持的子集；完整 spacing/字号/控件尺寸以 `src/ui/theme` 为准。

## 原语约定

- `ds::Button`：Base `Button` + 本项目 tone 映射；`primary()` / `secondary()`、`.label()`、`.on_click()`。
- `ds::Select`：Base `Popover` 管理开合、外部关闭和焦点；选项面板匹配触发器宽度。
- `ds::Menu`：Base `Popover` + 数据驱动菜单项；点击或 Enter 执行并关闭。
- `ds::Combobox`：Base `Popover` + 搜索输入；负责过滤、键盘选项和选中回填。
- `ds::Field`：标签宽度、控件伸缩、行密度；旧 `FieldRow` 作为兼容入口转调它。
- `ds::Icon`：接收 `IconName`，`.size(px)`、`.text_color(...)`、`.rotate(...)`，其余通过 `Styled`。
- `ds::Input` / `ds::Textarea`：Base 编辑状态 + 本项目外框；支持 `.h()`、`.appearance(false)`、`.cleanable()`、`.mask_toggle()`、`.text_align()`。
- `ds::ScrollArea`：`.overflow_y_scrollbar()` 组合 Base `Scrollbar`；滚动内容与滚动条分层。
- `ds::Slider`：Base `Slider` 的键盘/拖拽 + 本项目轨道/填充/滑块。
- `ds::Collapsible`：Base `Collapsible` + Base spring。
- `ds::Spinner`：`Loader` SVG + Base animation。
- `ds::Tooltip`：Base `Tooltip` + GPUI 原生 `.tooltip()`。
- `ds::Text` / `ds::Surface` / `ds::Divider`：语义文本、页面/卡片/警示表面与分割线；页面不再直接读写 palette。
- `ds::Tag` / `ds::ProgressBar` / `ds::StackedProgress` / `ds::Segmented`：状态标签、进度与分段选择。
- `ds::Tone`：品牌/成功/危险/警告/中性语义色，仅用于图标、状态点等必须传具体颜色的场景。
- `ds::StatusDot`：延迟解析主题的状态点，可在无 `cx` 的组合组件中构造。
- `ds::Icon::tone`：图标按语义文本色延迟上色，替代在构造期读取 palette。
- `ds::hover`：`HoverStyle` 提供 row/card/selectable/button/icon/titlebar 语义配色；`hover::root` 统一管理状态与背景过渡，`track`/`fx` 供 Base Button 等已有交互元素复用。组件禁止直接写 `.hover(...)`。

新增组件先判断 Base 是否已有行为原语；没有才在 `ds` 写组合，不复制 Base 的焦点/键盘/定位逻辑。

## 组件规则

- Builder：`new(id)` + 具名方法；ID 由领域对象或稳定语义生成，不用列表下标。
- 复杂组件暴露 parts（Dialog/Card/Field），简单组件保持单一职责。
- `ds` 内禁止 `rgba(...)` / 裸 `0x` 颜色；颜色只从 `gpui_base::Theme` 或调用方传入的语义值取。
- 页面不得直接 import `gpui_kit::base` 或 `assets`；只使用 `ui::ds` / `ui::components`。
- 组件内不调用 `t!`；本地化文案由页面传入。

## 交互与浮层

- Tooltip：短解释；HoverCard：只读补充预览；Popover：可交互上下文；Menu：命令列表；Dialog/Sheet：决策与补充工作区。
- Escape 关闭最上层，点击遮罩关闭，焦点回到触发器。
- 浮层不得依赖 hover 才能完成必要操作；键盘路径必须存在。
- 标准下拉/菜单与工具页全部搜索选择器使用 `ds::Select` / `ds::Menu` / `ds::Combobox`，不再写入 `Shell` 的开合状态。
- 旧 `components::combobox` 与 `Shell.select_highlight` 已删除。
- 边框只由元素根节点绘制；不要在 `hoverable` 外再叠加绝对定位边框层。

## 验证

提交前：

```bash
cargo fmt
cargo check
cargo clippy --all-targets -- -D warnings
cargo test
```

此外：

- `rg "gpui_kit::component" src` 必须为 0。
- `rg "palette\\." src/ui/pages src/ui/components src/ui/chrome` 必须为 0；页面与组合层只通过 `ds` 取视觉。
- `rg "\.hover\(" src/ui --glob "!src/ui/ds/hover.rs"` 必须为 0；hover 统一走 `ds::hover`。
- `cargo tree -e features -i gpui-component` 必须为空。
- 主题投影单测覆盖 palette → Base tokens。
- 启动应用做一次真实窗口冒烟：主题、图标、输入、滑条、滚动区域。
