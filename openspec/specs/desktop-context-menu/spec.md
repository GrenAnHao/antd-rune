# desktop-context-menu Specification

## Purpose

提供可挂载于任意界面区域或画布元素的原生级指针坐标右键上下文菜单，支持视口防溢出翻转、多级子菜单、勾选/单选项、快捷键对齐展示以及内置标准编辑菜单的国际化。

## Requirements

### Requirement: Pointer-anchored context menu on arbitrary elements
组件库 MUST 提供元素级右键菜单绑定能力，允许任意容器、列表行或画布空白区响应右键（辅键）点击或上下文菜单按键，在指针坐标处打开弹出菜单而无需额外包裹下拉触发器组件。

#### Scenario: Right-clicking near bottom-right viewport edge flips menu inward
- **WHEN** 用户在靠近窗口右下角边缘的区域点击鼠标右键且菜单宽高超出剩余边缘空间
- **THEN** 上下文菜单在根浮层中自动向左上内侧翻转/钳制坐标，保证菜单主体与子菜单完整处于可视窗口内

### Requirement: Cascading submenus, checkable items, and keyboard navigation
上下文菜单 SHALL 支持分隔线、分组标题、带勾选框/单选圆点的状态项、右侧对齐的快捷键提示列以及多级级联子菜单，并支持上下左右方向键、`Enter` 执行与 `Escape` 关闭并归还焦点。

#### Scenario: Keyboard traversal across parent menu and submenu
- **WHEN** 上下文菜单打开后用户按 `ArrowDown` 选中含子菜单的条目、按 `ArrowRight` 展开子菜单并按 `Enter` 激活子项
- **THEN** 对应子项动作被执行，全部打开的上下文菜单层级一并关闭并将焦点归还至触发区域

### Requirement: Localized built-in standard edit actions
上下文菜单提供的内置预设编辑动作项（如剪切、复制、粘贴、全选、删除、重命名）MUST 从当前渲染上下文的语言包读取显示文案与平台快捷键提示。

#### Scenario: Preset edit context menu renders in active Chinese locale
- **WHEN** 输入框或数据区域挂载内置编辑预设右键菜单且当前上下文语言为 `zh-CN`
- **THEN** 菜单项文案自动显示为 `"剪切"`、`"复制"`、`"粘贴"`、`"全选"`，并附带当前操作系统对应的快捷键格式提示
