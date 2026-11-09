# Design System

## 原则

- 视觉参数一律引用 `src/theme.rs` 的 token，不写裸数值。
- 交互必须有反馈：hover / focus / 主题 / 页面切换都有明确时长（见“动效”）。
- 图标只用 Lucide（`gpui_kit::assets::IconName`），禁止 emoji 或 Unicode 字符充当图标。
- 键盘可达：可聚焦元素用 `FocusHandle`，需要 Tab 时显式 `tab_stop(true)`。

## 颜色

四套主题（Grass / End / Nether / Ice），由 `ThemeKind::palette()` 返回 `Palette`。
主题切换时对整套调色板做 200ms RGB 插值。

| token | 用途 |
|---|---|
| `brand` / `brand_dark` / `brand_light` | 主色、强调、渐变端点 |
| `brand_bg` | 选中态底色（品牌色 8%） |
| `surface_page` / `surface_card` | 页面底 / 卡片底 |
| `surface_hover` | hover 覆盖层 |
| `border_default` | 分隔线、边框 |
| `text_primary` / `text_secondary` / `text_tertiary` | 正文三级 |
| `danger` / `danger_bg` / `success` | 语义状态 |

固定色（不随主题）：`color::WHITE*`、`color::LOGO_BG`、`color::AVATAR_PLACEHOLDER`。

## 间距

`spacing`：4 / 8 / 12 / 16 / 20 / 24 / 40（XS / SM / MD / LG / XL / XXL / XXXL）。

## 圆角

`radius`：6 / 8 / 10 / 12（SM / MD / LG / XL），胶囊用 `FULL`。

## 字号

`font`：11 / 12 / 13 / 14 / 16 / 18（XS / SM / BASE / MD / LG / XL）。

## 尺寸

`size`：标题栏 48、窗口 1008×648、logo 与窗口按钮 30、头像 96、输入行 234、图标盒 20/26、图标 14/16/40。

## 动效

| token | 时长 | 使用场景 |
|---|---|---|
| `FAST` | 120ms | hover 覆盖层、下拉淡入 |
| `NORMAL` | 150ms | focus 边框、箭头旋转、页面切换 |
| `SLOW` | 200ms | 主题切换 |

- 缓动统一 `motion::ease`（smoothstep）。
- 入场 0→1，退场 1→0；首次挂载不播放动画（状态 key 为 0 时静态）。
- GPUI 没有 CSS transition：hover/focus 必须“状态 + `with_animation`”，统一走 `hover_layer`，不要逐处手写。

## 交互状态

| 状态 | 规范 |
|---|---|
| hover | `hover_layer` 背景覆盖层，150ms 淡入淡出 |
| focus | 下划线/边框覆盖层，`NORMAL` 过渡 |
| active | 按下态背景加深；按钮可轻微缩放 |
| disabled | opacity 0.4，禁用 hover 与点击 |
| 点击空白 | `window.blur(cx)`，同时关闭浮层 |

## 布局

- 窗口 1008×648 固定，左栏 35%（min 280），右栏自适应。
- 标题栏 48：左 logo、中导航等宽、右窗口按钮。
- 账号区三段：上模式切换（固定）、中头像与控件（`flex_1` 居中）、下启动/实例管理（固定）。

## 图标

- 全部 `Icon::new(IconName::X).size(px(...))`。
- 尺寸：14 次级、16 常规、18 强调、40 启动按钮、96 头像占位。
- 禁止 `▶` `↓` `☰` `⚙` `—` `✕` 之类字符图标。

## 焦点与键盘

- 可聚焦元素：`track_focus(&handle)`；需要 Tab 时 `tab_stop(true)`。
- 弹窗：`role="dialog"` + `aria-modal`，打开时收窄焦点、关闭时恢复。
- 事件传播：需要拦截时显式 `cx.stop_propagation()`（如输入框、浮层）。

## 参考基线

- Material Design 3 Motion：短 100–200ms、中 250–400ms。
- Apple HIG：动画 200–300ms，避免打断用户。
- Fluent 2：hover 150ms、focus 视觉清晰。
- WCAG 2.2：焦点可见、键盘可达、文本对比度 ≥ 4.5:1。

## 交互原语（`ui/motion.rs`）

所有交互反馈统一走这三个 API，不要手写 `with_animation`：

- `self.hoverable(id, HoverConfig::new().bg(base, hover).border(base, hover).radius(r).duration(d), cx)`
  返回可继续 `.child(...)` 的容器；背景/边框按 hover 状态补间。
- `self.focus_line(focused, key, idle, active)`
  下划线焦点态：灰色底线 + 品牌色覆盖层。
- `self.transition(id, duration, element)`
  通用淡入；首次挂载播放 0→1。

约定：

- 动画 key 首次为 0（静态、不播放），状态变化时递增。
- 关闭/切换路由时递增 key，保证退场动画方向正确。
- 点击空白：`window.blur(cx)` + 关闭浮层（容器级 listener）。
