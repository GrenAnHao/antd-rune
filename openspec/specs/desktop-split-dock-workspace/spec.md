# desktop-split-dock-workspace Specification

## Purpose

提供面向专业桌面多面板软件的嵌套拆分与停靠面板工作区容器，支持分割条双击复位、最小阈值吸附折叠、多页签工具面板切换及操作提示国际化。

## Requirements

### Requirement: Nested split panes with double-click reset and snap collapse
拆分工作区容器 MUST 支持多层水平/垂直嵌套面板，允许拖拽分割条零漂移调整比例、双击分割条复位至默认初始比例，以及在拖过最小折叠阈值时自动吸附收起并在两个方向完整裁剪溢出内容。

#### Scenario: Double-clicking splitter sash resets pane ratio to default
- **WHEN** 用户将默认 `30% : 70%` 的侧栏分割条拖拽至 `48% : 52%`，随后双击该分割条
- **THEN** 两侧面板比例精确复位至初始的 `30% : 70%`

#### Scenario: Dragging past snap threshold collapses side panel cleanly
- **WHEN** 开启可折叠吸附的面板被拖拽至低于最小折叠阈值宽度
- **THEN** 面板自动吸附至完全折叠态且内部元素在双轴上严格裁剪不外溢，点击展开触发器后恢复折叠前宽度

### Requirement: Tabbed dock panels with layout state serialization
停靠面板容器 SHALL 支持在同一面板区承载多个可切换、可关闭、可单面板最大化聚焦的工具页签，并支持将面板拆分比例与激活页签结构导出/导入为可序列化的布局快照数据。

#### Scenario: Restoring workspace from serialized layout snapshot
- **WHEN** 应用保存当前多面板比例、折叠态与各停靠区激活页签为布局快照并在新会话中重新加载该快照
- **THEN** 工作区精确还原与保存前一致的面板树比例、折叠状态及激活工具页签

### Requirement: Localized workspace and dock panel control tooltips
工作区与停靠面板上的折叠、展开、最大化面板、还原面板及关闭页签按钮的所有提示文案与无障碍标签 MUST 从当前渲染上下文的桌面语言包动态解析。

#### Scenario: Dock panel header action tooltips follow context locale
- **WHEN** 停靠面板在 `zh-CN` 语言环境下渲染面板右上角的最大化与关闭操作按钮
- **THEN** 按钮悬浮提示分别显示中文 `"最大化面板"`（或还原态 `"还原面板"`）与 `"关闭"`
