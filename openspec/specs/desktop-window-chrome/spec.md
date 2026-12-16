# desktop-window-chrome Specification

## Purpose

为原生桌面客户端提供无边框窗口框架与自定义标题栏组件，支持系统拖拽区与内嵌交互插槽协同、跨平台控制按钮样式切换、宿主窗口动作派发以及多语言控制提示。

## Requirements

### Requirement: Composable custom title bar with drag and interactive regions
自定义标题栏组件 MUST 支持同时承载窗口拖拽空白区与内嵌交互插槽（如应用图标、菜单栏、多页签栏、全局搜索触发器与右侧工具区），确保点击内嵌交互元素时不会误触发窗口拖动。

#### Scenario: Clicking embedded tab inside title bar vs dragging empty title bar area
- **WHEN** 用户点击标题栏中部内嵌的标签页切换按钮，随后在标题栏空白拖拽区按下指针拖动
- **THEN** 标签页点击仅触发视图切换而不通知宿主移动窗口，空白区按下则通过桌面宿主接口发起窗口拖动请求

### Requirement: Platform-styled window caption controls and focus tinting
标题栏与窗口框架 SHALL 支持 Windows 样式（右置最小化/最大化-还原/关闭按钮，关闭悬停红底高亮）与 macOS 样式（左置红黄绿圆点控制组），并根据窗口激活/失焦状态自动切换前景与背景对比度。

#### Scenario: Maximized state toggles restore icon and dispatches host action
- **WHEN** 窗口处于已最大化状态且用户点击标题栏的还原按钮
- **THEN** 按钮图标呈现还原态图形，点击后向渲染上下文绑定的桌面宿主发送窗口还原请求

### Requirement: Localized window control tooltips and accessibility labels
标题栏控制按钮的所有悬浮提示与无障碍读屏标签 MUST 从当前渲染上下文的桌面语言包动态解析，不得硬编码单一语种文本。

#### Scenario: Switching locale updates caption button tooltips
- **WHEN** 应用语言环境从英文（`en-US`）切换为简体中文（`zh-CN`）且用户悬停于最小化、最大化与关闭按钮
- **THEN** 悬浮提示与无障碍名称自动从 `"Minimize"` / `"Maximize"` / `"Close"` 切换为 `"最小化"` / `"最大化"` / `"关闭"`
