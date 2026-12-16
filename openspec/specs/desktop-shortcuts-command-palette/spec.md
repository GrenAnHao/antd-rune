# desktop-shortcuts-command-palette Specification

## Purpose

建立跨平台桌面快捷键注册、冲突检测与本地化按键展示系统，并提供支持模糊搜索、最近使用记录、分类分组与完整国际化的全局命令面板组件。

## Requirements

### Requirement: Scoped and global shortcut registry with conflict detection
快捷键系统 MUST 支持声明全局快捷键与焦点作用域快捷键（包括平台自适应主修饰键 `Mod`），按“最内层活跃焦点作用域优先于全局作用域”分发按键事件，并能检测同一作用域下的重复键位冲突。

#### Scenario: Focused pane shortcut overrides global shortcut with same chord
- **WHEN** 全局与当前聚焦的数据表格面板均注册了 `Mod+F` 快捷键且用户在聚焦表格时按下该组合键
- **THEN** 系统优先触发数据表格面板内的局部查找动作，而不误触发全局动作

### Requirement: Platform-aware and localized keybinding display formatting
快捷键系统 SHALL 根据目标平台与当前上下文语言包格式化快捷键提示文本（如在 macOS 渲染标准符号 `⌘⇧P`，在 Windows/Linux 渲染本地化或标准键名 `Ctrl+Shift+P`）。

#### Scenario: Formatting primary modifier chord across platforms
- **WHEN** 同一条声明为 `Mod+Shift+K` 的命令分别在 Windows 与 macOS 视图配置下格式化快捷键标签
- **THEN** Windows 视图输出 `"Ctrl+Shift+K"`，macOS 视图输出 `"⌘⇧K"`

### Requirement: Fuzzy-searchable localized command palette
全局命令面板组件 MUST 支持通过快捷键（如 `Mod+K` 或 `Mod+Shift+P`）唤起，提供即时模糊过滤、分组展示、最近执行置顶、上下方向键与 `Enter`/`Escape` 键盘闭环，且搜索占位符、空结果提示与分组默认标题全部由当前上下文语言包驱动。

#### Scenario: Filtering and executing command in localized command palette
- **WHEN** 当前语言为 `zh-CN` 时用户唤起命令面板输入关键字并按 `Enter` 执行首条匹配命令
- **THEN** 搜索框未输入时显示中文占位提示，无匹配时显示中文空结果文案，匹配执行后自动关闭面板并记录进最近执行列表
