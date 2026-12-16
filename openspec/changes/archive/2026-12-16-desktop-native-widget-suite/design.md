# Design

## Context

动机见 `proposal.md` - Why，行为契约见 `specs/` 下 6 个桌面能力规范。本变更是路线图的 **Step 3**，建立在 `desktop-first-extensible-foundation`（Step 1 基座、动效原语与 i18n 引擎）以及 `component-interaction-motion-alignment`（Step 2 全量基础组件官方交互逻辑与固定拓扑动效达标）均已完成并验证稳定的基础之上。所有新增代码必须继续遵守 `#![forbid(unsafe_code)]`、单文件 `< 800` 行以及静态界面 0-FPS 待机红线。

## Goals / Non-Goals

**Goals:**
- 在 `crates/antd-rune/src/desktop/` 下构建独立内聚的桌面专属组件模块群（仅依赖 `context`、`store`、`host`、`theme`、`locale`、`primitives` 与基础 `icons`，不反向污染通用组件内部私有模块），使 Phase 4 能够零改动直接抽离为 `antd-desktop` Crate。
- 通过 `DesktopLocale`（注册于 `LocaleExtensions`）统一管理全部 6 大桌面组件的内置 `en-US` / `zh-CN` 与自定义语种文案，确保零硬编码字符串。
- 在高密度桌面档位（`DesktopCompact` / `IdeDense`）与标准档位下均保持一致的像素级对齐、抗锯齿与无抖动动画（`.frame_motion(Anim::INSTANT)` 用于动态面板缩放内部容器）。

**Non-Goals:**
- **不直接耦合特定操作系统的 Win32 / Cocoa 底层窗口句柄**：窗口拖动、最大化/最小化与原生文件选择统一通过 `UiCtx::host()`（`DesktopHost` Trait）转发，确保无头测试与跨平台渲染层纯净。
- **不实现跨独立操作系统窗口的浮动面板撕裂（Tear-off Multi-OS-Window Docking）**：`DockPanel` 本阶段聚焦单主窗口内的嵌套拆分、折叠、多页签切换与单面板最大化。

## Decisions

### Decision 1: 通过 `CustomLocale` 扩展机制实现自包含的 `DesktopLocale`

- **方案**：
  - 定义 `DesktopLocale` 结构体（涵盖 `window_chrome`、`context_menu`、`shortcuts`、`command_palette`、`file_picker`、`data_grid`、`dock_workspace` 七组子文案与复数/计数格式化闭包），实现 `CustomLocale` trait：当上下文语言标签匹配 `zh*` 时自动派生简体中文包，否则回退 `en-US` 包，同时允许调用方通过 `ConfigProvider` 注册自定义语种覆盖。
  - 所有桌面组件的 Builder 文案字段均设为 `Option<String>`，在 `.build(cx: &UiCtx)` 时惰性回退到 `cx.locale_ext::<DesktopLocale>()`，彻底杜绝 `::new()` 构造期写死英文。
- **备选方案对比**：
  - *备选 A：把所有桌面专属文案塞回基础 `AntLocale` 核心大结构体* —— **放弃**。违反分层解耦原则，会导致未来拆分 `antd-tokens` 与 `antd-desktop` 时底层语言包被迫知道上层全部业务组件字段。

### Decision 2: 指针坐标锚定与视口防溢出的 `ContextMenu` 协议

- **方案**：
  - 在 `WidgetStore` 中以作用域键维护当前打开的 `ContextMenuState { anchor_xy: (f32, f32), active_path: Vec<String>, trigger_focus_key: Option<String> }`。
  - 提供 `ContextMenuExt` trait 为 `rune::El`（或 `ContextMenuArea` 包装容器）绑定右键（Secondary Press）与键盘菜单键监听：触发时记录窗口内指针坐标 `(x, y)`，向 `cx.overlays()` 的 `popups` 层投递绝对定位菜单卡片。
  - 利用 `cx.theme().viewport_width` 与窗口尺寸在布局回调中执行边界钳制（右/下溢出时自动向左/上翻转子菜单展开方向），配合 `rune_headless::scrim_handler` 实现点击外部瞬时关闭。
- **备选方案对比**：
  - *备选 A：复用 `Dropdown` 的元素包围盒 `.anchored_fit(trigger_key)`* —— **放弃**。桌面画布、多行表格或空白工作区很大，包围盒锚定会把菜单弹在容器底部而非鼠标点击坐标处。

### Decision 3: `ShortcutRegistry` 焦点栈匹配与 `CommandPalette` 统一命令模型

- **方案**：
  - 定义统一的 `CommandSpec { id, title: Slot/LocaleKey, category, chord: Option<KeyChord>, icon: Option<IconSource>, handler }`。
  - `KeyChord` 使用逻辑主修饰键 `Mod`（在 `cfg!(target_os = "macos")` 或显式平台配置下映射 `Meta/⌘`，其余平台映射 `Ctrl`）。`ShortcutRegistry` 按“当前焦点所在作用域 -> 父作用域 -> 全局作用域”顺序匹配按键并检测同级冲突。
  - `CommandPalette` 直接消费同一份 `CommandSpec` 列表：在 `OverlaySink::modals` 层渲染顶部居中搜索面板，复用 `WidgetStore` 保存最近执行命令 ID 队列（LRU）与当前高亮游标，搜索匹配使用大小写无关子序列打分并支持按纯文本检索索引过滤（兼容中英文命令名）。

### Decision 4: `VirtualDataGrid` 的虚拟行 + 固定列三栏同步管线

- **方案**：
  - 将 `desktop/data_grid/` 拆分为 `mod.rs`（Builder & 列定义）、`header_resize.rs`（吸顶表头与 `DragSession` 列宽拖拽/双击自适应）、`virtual_body.rs`（基于 Rune `virtual_rows` 的左固定/中滚动/右固定三区同步行渲染）和 `clipboard.rs`（`SelectionModel` 区间选中行提取 TSV 写 `cx.host().write_clipboard_text(...)`），确保每个文件均远低于 800 行。
  - 列宽状态优先读取调用方受控列宽映射，未受控时存入 `cx.store()`，配合 `AntTheme::font_tabular` 保证十万行滚动时数值列零水平抖动；自定义单元格签名为 `Fn(&T, usize, &UiCtx) -> El`，天然支持单元格内打开 `Select` 或挂载右键 `ContextMenu`。
- **备选方案对比**：
  - *备选 A：直接在现有 `data_display/table.rs` 上堆叠虚拟滚动与固定列* —— **放弃**。现有 `Table` 面向自适应行高与分页文档表格设计，强行混入固定行高十万行虚拟视口与三栏裁剪会使单组件复杂度失控并突破 800 行限制。

### Decision 5: `SplitWorkspace` 零抖动面板缩放与 ` serde` 布局快照

- **方案**：
  - 节点树定义为可 `Serialize / Deserialize` 的递归枚举 `WorkspaceNode::Split { axis, ratios, default_ratios, min_sizes, collapsible, children } | WorkspaceNode::Dock { tabs, active_tab, maximized }`。
  - 所有面板内部包裹层统一附加 `.frame_motion(Anim::INSTANT)` 与双轴裁剪（`.clip()`），确保拖拽分割条实时缩放或拖过最小阈值吸附折叠时无弹簧回弹残影；双击分割条时直接将 `ratios[i..=i+1]` 重置为 `default_ratios`。

## Risks / Trade-offs

- **[Risk] 10 万行 `VirtualDataGrid` 在同时存在左/右固定列与中间水平滚动列时出现垂直滚动帧偏移不一致** → **Mitigation**: 采用外层单一垂直虚拟滚动容器包裹每一行的 `[LeftPinnedCells | HorizontalClippedCenterCells | RightPinnedCells]` 复合行结构（共享同一个垂直滚动偏移，仅中间列区响应水平偏移），从根源上杜绝左右固定列与主表体的垂直撕裂。
- **[Risk] `TitleBar` 自定义拖拽区拦截了内嵌按钮或页签的指针点击** → **Mitigation**: 拖拽手柄仅绑定在标题栏的背景填充弹性空白区（`drag_spacer`）上，内嵌插槽作为兄弟独立交互节点排列，无需穿透复杂事件冒泡。
- **[Risk] 桌面套件新增大量文件导致单模块膨胀** → **Mitigation**: 按 6 大能力拆分子目录（`desktop/data_grid/`、`desktop/dock/` 等），严格执行每文件 `< 800` 行检查。
- **[Risk] 右键坐标翻转、快捷键作用域抢占与十万行虚拟滚动在手工测试中易漏测边界** → **Mitigation**: 全部 6 大桌面模块强制接入 `RuneTestHarness`（扩展右键辅键事件、`Mod` 组合键注入、`HeadlessHost` 文件/剪贴板/窗口桩断言、10 万行快速滚动恒定挂载节点预算断言）以及自动化无 BOM `--script` + `--strip` DX12 胶片回归测试。