# Proposal

## Why

在 `desktop-first-extensible-foundation` 完成统一渲染上下文（`UiCtx`）、作用域状态存储（`WidgetStore`）、桌面宿主抽象（`DesktopHost`）、无头交互原语与国际化底座后，组件库仍缺少真正面向原生桌面客户端生产力场景的核心控件：目前顶栏仅是网页 `Header`、右键菜单被迫依赖包裹单个元素的 `Dropdown`、缺少跨平台快捷键系统与 `Ctrl+K` 命令面板、`<Upload>` 仍停留在 Web HTTP 上传隐喻、`Table` 依赖分页而非十万行级虚拟滚动与列宽拖拽，且缺少可停靠/双击复位的工作区面板。本变更旨在落地完整的原生桌面专属组件套件，并强制要求所有新增桌面组件 100% 接入上下文国际化（i18n）体系，零硬编码界面文案。

## What Changes

- 新增无边框窗口框架与自定义标题栏组件（`TitleBar` / `WindowFrame`）：支持系统拖拽区、标题栏内嵌标签页/工具栏/全局搜索槽位、Windows 与 macOS 风格窗口控制按钮、焦点/失焦状态着色，并通过 `DesktopHost` 派发窗口控制动作，所有无障碍标签与悬浮提示接入 `DesktopLocale` 国际化。
- 新增任意区域右键上下文菜单（`ContextMenu` 及元素级 `.context_menu(...)` 扩展）：支持基于指针坐标锚定与视口边缘自动翻转、多级级联子菜单、勾选/单选菜单项、快捷键提示列、完整键盘导航，以及内置标准编辑菜单项（剪切/复制/粘贴/全选）的多语言自动本地化。
- 新增跨平台快捷键注册中心与全局命令面板（`ShortcutRegistry` & `CommandPalette`）：支持组合键解析、作用域/全局优先级分发、冲突检测、按目标平台自动格式化按键文案（Windows `Ctrl+Shift+P` / macOS `⌘⇧P` 及本地化修饰键名），以及 `Ctrl+K` 模糊检索命令面板。
- 新增原生本地文件与目录交互组件（`FilePicker`、`DirectoryPicker`、`PathInput`、`FileDropZone`）：基于 `DesktopHost` 直接产出本地路径集合（`PathBuf`）、支持扩展名过滤器与系统文件拖入高亮反馈，所有按钮、拖拽引导语与过滤器标签均由 `DesktopLocale` 驱动，与 Web 远程任务队列式的 `Upload` 职责解耦。
- 新增桌面级高性能虚拟数据表格（`VirtualDataGrid`）：基于 Rune 虚拟滚动、`SelectionModel` 与 `DragSession` 实现 10 万行级 60-FPS 滚动、吸顶表头、左右固定列、指针拖拽调整列宽与双击自适应、行/单元格 `Ctrl` 与 `Shift` 区间多选、`Ctrl+C` TSV 剪贴板复制、单元格内嵌任意 `UiCtx` 交互控件，以及排序/筛选/空状态/多选计数摘要的完整国际化。
- 新增多面板拆分与停靠工作区（`SplitWorkspace` & `DockPanel`）：支持嵌套水平/垂直多面板拆分、分割条双击复位、最小尺寸吸附折叠/展开、多页签工具面板头（关闭/最大化/折叠动作）及布局快照序列化，全部操作提示走 `DesktopLocale` 国际化。

## Capabilities

### New Capabilities
- `desktop-window-chrome`: 无边框窗口自定义标题栏与窗口框架组件，支持内嵌交互插槽、平台风格控制按钮、`DesktopHost` 窗口动作联动及多语言提示。
- `desktop-context-menu`: 支持挂载于任意容器或画布区域的指针坐标右键上下文菜单，具备视口防溢出翻转、多级子菜单、快捷键展示与内置编辑项国际化。
- `desktop-shortcuts-command-palette`: 跨平台快捷键注册、冲突检测、平台自适应按键格式化以及全面支持 i18n 的全局模糊检索命令面板（`CommandPalette`）。
- `desktop-file-drop-picker`: 对接 `DesktopHost` 的本地文件选择器、目录选择器、路径输入框与系统文件拖放区组件，具备完整的 `DesktopLocale` 多语言文案支持。
- `desktop-virtual-data-grid`: 面向大规模本地数据的虚拟滚动表格，支持固定列、列宽拖拽、区间多选、剪贴板导出、内联交互单元格与完整 i18n 文案。
- `desktop-split-dock-workspace`: 支持双击复位、吸附折叠、多页签停靠面板及布局状态序列化的桌面工作区容器系统，所有控制动作均支持国际化。

### Modified Capabilities

## Impact

- **核心桌面模块 (`crates/antd-rune/src/desktop/` 或后续独立 `antd-desktop`)**：
  - 新增 `locale.rs`（通过 `CustomLocale` / `LocaleExtensions` 注册 `DesktopLocale` 内置 `zh-CN` / `en-US` 语言包及自定义覆盖接口）。
  - 新增 `window_chrome.rs`、`context_menu.rs`、`shortcuts.rs`、`command_palette.rs`、`file_picker.rs`、`data_grid/`、`dock_workspace/` 模块（单文件严格 `< 800` 行）。
- **示例应用 (`examples/antd-gallery`, `examples/antd-pro`)**：
  - 在 `antd-gallery` 增加 Desktop 专属分类演示页（支持中英文实时切换验证）；在 `antd-pro` 工单与控制台视图接入 `VirtualDataGrid`、`ContextMenu` 与 `CommandPalette`。
- **测试与验证门禁**：
  - 全部归入 Tier-2 原生桌面验证轨道：使用 Headless `Runtime` 验证右键坐标定位、快捷键触发、列宽零漂移拖拽、十万行虚拟滚动、多选/复制及中英文 Locale 切换，并生成 DX12 基准快照。