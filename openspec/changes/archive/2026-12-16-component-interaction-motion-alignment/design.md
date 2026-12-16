# Design

## Context

动机见 `proposal.md` - Why，行为契约见 `specs/` 下 5 个能力规范。本变更是架构演进路线图中的 **Step 2（核心组件交互逻辑与动效对齐阶段）**：紧接在 `desktop-first-extensible-foundation`（Step 1）完成最小核心底座（`UiCtx`、`WidgetStore`、`AntLocale`、共享动效与交互原语）之后、在 `desktop-native-widget-suite`（Step 3）与 `workspace-layered-crate-split`（Step 4）之前执行。

当前大量组件存在两类核心欠账：
1. **动效缺失或因动态增删节点拓扑引发跳动**：例如 `Collapse` 直接按条件分支省略未展开面板导致零过渡动画；部分弹窗/浮层在 `open == false` 时直接 `return` 跳过节点，或包裹层（如 `Spin`）随状态改变树深度。
2. **交互状态机与键盘细节不完整**：如 `FormItem` 尚未通过上下文向内嵌控件自动下发 `ValidateStatus` / `disabled`，多列面板（`Cascader`/`TimePicker`）和树形控件（`Tree`）键盘闭环尚未统一，悬停浮层移入卡片本体的延时防抖需统一。

## Goals / Non-Goals

**Goals:**
- 依托基座 `primitives::motion` 提供的统一过渡曲线（方向性浮层过渡、遮罩+边缘滑入退场、固定拓扑折叠容器、零过冲 `slide_anim`），分 4 批将现有 71 个组件的交互状态机与动效提升至官方生产级手感，同时严守静态 0-FPS 待机。
- 严格践行 **“先定型固定节点拓扑（Fixed-Topology），后挂载 `Slot` / `PartModifiers`”** 原则，保证每个组件的扩展钩子绑在最终稳定的 `El` 层级上，彻底避免二次返工。
- 在 `UiCtx` 中增加轻量表单域级联状态切片（`FieldContext { status, disabled, size }`），一次性打通 `FormItem` 到所有 `data_entry` 控件的零样板状态继承。

**Non-Goals:**
- **精准剔除纯 Web CSS/DOM 专属废案，但对实际业务功能执行 100% 严格对齐**：仅剔除 `tools/parity/mapping.toml` 中明确属于纯 CSS 类名模型（`style-class` / `_semantic`）、DOM 容器挂载（`getPopupContainer`）或第三方云 OSS 脚本上传的 Web 专属项；其余全部官方实际业务功能、属性组合、受控/非受控状态机与动效均以 `.ref/ant-design` v6.7.3 为权威基准补齐，并通过 `tools/parity`（`coverage.md` 目标非跳过功能覆盖率 >= 90%~100%）量化闭环。
- **不在此阶段新增 `antd-desktop` 独立新套件或拆分物理 Crate**（留待 Step 3 与 Step 4）。

## Decisions

### Decision 1: 统一基于 Rune `Transition` 与固定层级的四类动效模式

- **方案**：
  1. **浮层进出场（`OverlayLayer` 四层容器）**：由于 `AntApp` 对主文档流设置 `.instant_changes()` 而保留 `OverlayLayer` 子节点动画，所有挂载到 `OverlaySink` 的浮层根节点必须携带稳定 `key` 并统一绑定 `primitives::motion::popup_transition(placement, theme)`（基于弹出方向结合 `Transition::opacity()` 与轻微位移/缩放）或 `drawer_transition(placement, theme)` / `modal_transition(theme)`。利用 Rune 对带 `Transition` 卸载节点的退场保留机制，确保 `open: true -> false` 时播放完整退场动画而不瞬时闪断。
  2. **内联折叠披露（`Collapse`、内联 `Menu` 子菜单、`Tree` 子树）**：即使在 `.instant_changes()` 的主视图内，需要对折叠区包裹容器显式开启 `.animated_changes()`（或尺寸过渡曲线 `slide_anim(theme)`）并配合 `.clip()` 双轴裁剪与固定 keyed 头部/箭头节点（箭头通过旋转角或固定双态过渡），严禁在展开与收起态之间改变外层容器的树嵌套深度。
  3. **包裹态遮罩（`Spin`、加载态 `Card`/`Table`）**：始终保持 `[ContentLayer,PinnedOverlayMaskLayer]` 的双层固定拓扑，仅通过可见度/透明度与指针拦截属性切换 `spinning` 状态，杜绝切换加载态时重挂载内部表单导致输入框失焦。
  4. **滑块与指示条（`Tabs`、`Segmented`、`Steps`、`Switch`）**：全面复用 `Curve::tween_proportional(SLIDE_DURATION, SLIDE_EASING)`，保证连续快速点击或方向键切换时中途丝滑折返、零弹簧过冲。

### Decision 2: 共享 `PopupTriggerController` 统一悬停延时与焦点闭环

- **方案**：
  - 在 `primitives` 中提供统一的悬停/聚焦/点击触发状态辅助（依托 `WidgetStore` 记录 `hover_trigger`、`hover_popup` 与时间戳/延时定时器）：解决 `Tooltip`、`Popover`、`Dropdown`、`Menu` 浮层从触发器移向弹出卡片本体时因几像素间隙闪烁关闭的顽疾，并统一处理 `.preserve_focus_on_press(true)`（仅用于输入型浮层选项与清除钮，绝不污染独立切换按钮）和 `Escape` 焦点归还。

### Decision 3: 通过 `UiCtx` 派生 `FieldScope` 实现 `FormItem` 零样板状态级联

- **方案**：
  - 在 `UiCtx` 上提供 `cx.with_field_context(FieldScope { status, disabled, size })`（`FormItem` 构建子内容时若采用闭包接受 `&UiCtx` 则自动注入）。所有 `data_entry` 组件在 `.build(cx)` 时按 `self.status.or(cx.field_status())`、`self.disabled || cx.field_disabled()`、`self.size.or(cx.field_size()).unwrap_or(cx.theme().component_size)` 优先级合并，完美对齐官方 `<Form disabled size="small">` 与 `<Form.Item validateStatus="error">` 的级联行为。

### Decision 4: 按“批次定型 -> 即时开槽 -> Rune 三层自动化测试闭环”推进，严控 800 行上限

- **方案**：
  - 每一批组件按四步闭环完成：① 重整内部固定拓扑与状态机并补齐缺失官方功能 -> ② 在定型后的节点挂载 `Slot` 和 `PartModifiers` -> ③ 基于 `RuneTestHarness` 落地无头多帧交互、动效零过冲/0-FPS 待机与 `en-US`/`zh-CN` 矩阵自动化测试 -> ④ 补齐该批组件的 `tools/parity/scenarios/<component>.yaml` 交互剧本及 DX12 `--script` + `--strip` 序列帧胶片回归（特别是 `BorderBeam`、`Typography::shimmer`、`Collapse`、`Drawer`、`Image` 旋转缩放等 GPU 敏感特性）；对超过 720 行的源文件先拆分子模块再施工。

## Risks / Trade-offs

- **[Risk] 主视图 `.instant_changes()` 抑制了内联组件（如 `Collapse`、`Alert` 关闭、`FormItem` 错误提示）的局部过渡动效** → **Mitigation**: 在 `primitives::motion` 中提供 `animated_disclosure_box(theme)` 封装，在 `theme.motion == true` 时精准对局部披露容器开启 `.animated_changes()` 与无回弹 `Curve::tween_proportional` 布局动画，既恢复细腻局部动效，又不会让整页普通排版产生意外弹簧漂移。
- **[Risk] 悬停延时定时器在静止状态下持续唤醒 `AppSpec::poll` 破坏 0-FPS 待机** → **Mitigation**: 仅在存在尚未到期的单次延时开关请求时注册精确截止时刻，到期触发状态翻转后立即清空待处理计时器，确保稳态严格 0-FPS。