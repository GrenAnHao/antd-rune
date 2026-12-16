# desktop-virtual-data-grid Specification

## Purpose

提供面向桌面大规模本地数据集的高性能虚拟滚动数据表格组件，支持吸顶表头、左右固定列、零漂移列宽拖拽、区间多选与剪贴板导出、单元格内联浮层交互及完整的多语言状态文案。

## Requirements

### Requirement: Virtualized row rendering with sticky header and pinned columns
虚拟数据表格 MUST 仅实例化当前视口及缓冲窗口内的可见数据行以支撑十万行级流畅滚动，同时保持表头吸顶以及左右固定列在水平滚动时的精确对齐与分隔阴影。

#### Scenario: Scrolling 100,000 rows keeps constant mounted row budget
- **WHEN** 虚拟数据表格绑定 100,000 条记录并连续垂直快速滚动至中部任意偏移位置
- **THEN** 仅视口可见区及缓冲区行节点被构建，静止后回落至 0-FPS 待机，且表头始终固定在视口顶部

### Requirement: Zero-drift interactive column resizing and auto-fit
虚拟数据表格的可调宽列头边缘 SHALL 支持按下记录起始列宽、按绝对指针偏移实时调整列宽、`Escape` 取消回滚以及双击分隔线按内容自动适配宽度。

#### Scenario: Dragging column divider and pressing Escape restores original width
- **WHEN** 用户拖动某列右侧分隔线将该列从 `160px` 拉宽至 `280px` 并在松开鼠标前按下 `Escape`
- **THEN** 该列宽度立即无漂移地恢复至初始的 `160px`

### Requirement: Desktop range selection, clipboard export, and context-aware inline cells
虚拟数据表格 SHALL 复用桌面选择模型支持单选、`Mod` 点选、`Shift` 连续区间选与键盘游标导航，支持 `Mod+C` 将选中行/单元格格式化写入宿主剪贴板，并向自定义单元格插槽传递完整渲染上下文以支持内嵌下拉或气泡组件。

#### Scenario: Copying Shift-selected rows to host clipboard
- **WHEN** 用户通过 `Shift` 连选第 10 至第 12 行并按下 `Mod+C`
- **THEN** 这 3 行的可见列文本按制表符分隔格式写入渲染上下文绑定的宿主剪贴板

### Requirement: Localized grid chrome, sort tooltips, and selection summary
虚拟数据表格的空数据占位、排序/筛选操作提示、固定列菜单及底部已选行数统计摘要 MUST 全部从当前渲染上下文的语言包动态解析。

#### Scenario: Selection summary formats count according to active locale
- **WHEN** 用户在虚拟数据表格中选中 5 行且应用语言在 `en-US` 与 `zh-CN` 之间切换
- **THEN** 状态栏摘要分别按当前语言包模板渲染为英文复数统计与简体中文 `"已选择 5 项"`
