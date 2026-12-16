# feedback-popups-dialogs-motion Specification

## Purpose

对齐所有气泡浮层与反馈对话框组件（文字提示、气泡卡片、气泡确认框、模态框、抽屉、全局消息、通知提醒、警告提示与加载遮罩）的触发延时、遮罩/面板进出场动效、焦点管理与定型后的定制钩子。

## Requirements

### Requirement: Coordinated mask and dialog enter-exit transitions
模态对话框、抽屉、全局消息与通知卡片在打开和关闭时 MUST 在 `theme.motion` 开启下呈现协调的遮罩透明度渐变与面板缩放/边缘滑入滑出退场过渡，且 `Spin` 加载包裹层切换加载态时 MUST 保持固定树深度以避免内容跳动。

#### Scenario: Drawer slides from configured placement edge with synchronized mask fade
- **WHEN** 用户触发右侧或底部抽屉打开随后点击遮罩或按 `Escape` 将其关闭
- **THEN** 背景遮罩执行平滑透明度渐变，同时抽屉面板沿配置边缘方向滑入与滑出，不发生生硬瞬时消失

#### Scenario: Toggling Spin loading state keeps wrapped content topology intact
- **WHEN** 被 `Spin` 包裹的表单或卡片在 `spinning = false` 与 `spinning = true` 之间切换
- **THEN** 内容子树的节点层级保持恒定，不因增删包裹层级触发子控件焦点丢失或意外布局弹簧跳动

### Requirement: Advanced dialog resize, multi-level push, and stateful notice stacks
气泡类浮层 MUST 支持视口边缘碰撞自动平移/翻转（`shift`）防止裁切；抽屉 MUST 支持边缘拖拽调整尺寸、多层子抽屉打开时的父抽屉推挤位移及局部容器内联挂载；模态框 SHALL 支持自定义包裹渲染（含可拖拽标题）与命令式确认队列；全局消息与通知 MUST 支持按 `key` 原地更新内容/状态、超出阈值堆叠折叠，以及通知倒计时进度条与指针悬停暂停计时。

#### Scenario: Notification countdown progress pauses on pointer hover and updates by key
- **WHEN** 带自动关闭进度条的通知卡片弹出后用户将指针移入卡片悬停，或调用方以相同 `key` 更新该通知内容
- **THEN** 悬停期间倒计时进度条立即暂停并在移出后继续计时，同 `key` 更新原地替换标题与图标而不重新触发新卡片闪入

#### Scenario: Opening child Drawer pushes parent Drawer and dragging edge resizes width
- **WHEN** 已打开的一级右侧抽屉内打开二级子抽屉，随后用户关闭子抽屉并拖拽一级抽屉左边缘调整宽度
- **THEN** 二级抽屉打开期间一级抽屉平滑向内推挤留出层级距离，关闭后复位且边缘拖拽实现 1:1 零漂移调宽

### Requirement: Trigger delays, dismissal rules, and focus restoration
气泡提示、气泡卡片与气泡确认框 SHALL 支持悬停/点击/聚焦触发模式及移入移出延时防抖；模态框与抽屉 MUST 严格遵守 `mask_closable`、`keyboard`（`Escape` 关闭）、确认异步 `confirm_loading` 防重入以及关闭后向触发器归还键盘焦点。

#### Scenario: Hovering from trigger onto Popover card within leave delay keeps card open
- **WHEN** 用户从悬停触发按钮移出指针并在离开延时窗口内移入弹出的气泡卡片内部操作按钮
- **THEN** 气泡卡片保持打开状态而不中途闪烁关闭，移出卡片和触发器超过延时后才平滑关闭

### Requirement: Post-stabilization slot and part hooks on dialogs and popups
在对话框、抽屉、气泡卡片与通知组件的动效节点拓扑定型后，组件 MUST 开放头部、主体、底部与图标区域的 `Slot` 定制以及针对遮罩层、容器卡片和内容区的语义 `Part` 修饰钩子。

#### Scenario: Customizing modal mask and body chrome via part modifiers
- **WHEN** 调用方通过部位修饰钩子为模态框的 `Mask` 与 `Body` 部位自定义背景色与零内边距
- **THEN** 模态框在完整保留缩放淡入进出场动效与 `Escape` 焦点归还的同时精确呈现自定义遮罩与主体布局
