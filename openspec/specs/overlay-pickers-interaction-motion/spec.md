# overlay-pickers-interaction-motion Specification

## Purpose

对齐所有带锚定下拉或选择面板的数据录入组件（选择器、级联、树选择、自动完成、提及、日期/时间与颜色选择器）的官方键盘与指针交互状态机、方向性进出场动效，并在节点拓扑稳定后开放插槽与部位定制。

## Requirements

### Requirement: Complete keyboard and focus loop for overlay pickers
所有下拉与面板型录入组件 MUST 实现完整的官方键盘交互闭环：未展开时按 `Enter`、`Space` 或 `ArrowDown` 展开面板；展开后按方向键跳过禁用项移动高亮游标（多列级联/时间面板支持左右切换列）、按 `Enter` 确认选择、按 `Escape` 关闭浮层且将键盘焦点精确归还触发器。

#### Scenario: Cascader multi-column keyboard drill-down and Escape focus return
- **WHEN** 用户聚焦级联选择器按 `ArrowDown` 展开首列、按 `ArrowRight` 钻取进入子级列并按 `Escape` 取消
- **THEN** 弹出层关闭且当前输入值保持不变，键盘焦点归还至级联触发器节点而无残留粘滞焦点环

#### Scenario: Multi-frame pointer press on popup option or clear button preserves focus
- **WHEN** 用户在支持搜索过滤的选择器或日期面板中按下鼠标并跨越多个渲染帧后释放以点击选项或清除按钮
- **THEN** 输入框在按下期间不会提前触发失焦关闭浮层，选项点击或一键清除动作被可靠执行

### Requirement: Official advanced picker and numeric input functional capabilities
选择器 MUST 支持虚拟化大选项列表、自动输入分词、响应式最大标签折叠及自定义下拉头尾；级联选择器 MUST 支持多选勾选回填策略（父级或子级汇总）、悬停展开、关键字搜索与内联面板模式；时间选择器 MUST 支持时间范围选择、12 小时制与步进间隔；颜色选择器 MUST 支持线性渐变多色标编辑；数字输入与滑块 SHALL 支持滚轮步进、越界警示及多手柄增删拖拽。

#### Scenario: Multi-select Cascader searches options and applies parent summary strategy
- **WHEN** 多选级联选择器启用父级汇总回填策略时用户勾选某父节点下全部子项或通过搜索框筛选勾选路径
- **THEN** 触发器标签栏自动将该父节点折叠汇总为单个父级标签，搜索列表高亮匹配路径并支持键盘回车切换勾选

#### Scenario: Gradient ColorPicker edits multi-stop linear gradient
- **WHEN** 处于渐变模式的颜色选择器添加第二个色标并拖动调整色标位置与角度
- **THEN** 渐变预览条与输出色值实时更新多色标线性渐变，按下 `Escape` 可回滚当次色标拖拽偏移

### Requirement: Directional popup enter and exit motion honoring motion token
所有锚定选择面板在 `theme.motion` 开启时 SHALL 采用与实际弹出方位匹配的缩放或轻微位移伴随透明度进出场过渡，在 `theme.motion` 关闭时立即切换且静止帧保持 0-FPS 待机。

#### Scenario: Popup opens with directional transition and idles at zero FPS
- **WHEN** `theme.motion` 为 `true` 时用户点击选择器展开下拉面板并等待过渡时长结束
- **THEN** 面板在过渡窗口内平滑插值呈现进场动画，动画结束后渲染循环回落至无持续唤醒的静止状态

### Requirement: Post-stabilization slot and part hooks on overlay pickers
在各浮层录入组件的固定节点拓扑与进出场动效稳定后，组件 MUST 暴露选项/节点自定义 `Slot` 渲染器以及针对触发器外壳、弹出面板和选项行的类型安全 `Part` 修饰钩子。

#### Scenario: Customizing option row rendering without breaking keyboard search
- **WHEN** 调用方为选择器或树选择器配置自定义选项插槽（含图标与副标题）并通过搜索框输入过滤关键字
- **THEN** 下拉列表按选项语义文本正常过滤并保持上下键高亮导航，同时匹配项按自定义插槽元素渲染
