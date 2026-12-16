# display-media-utility-feature-parity Specification

## Purpose

补齐媒体预览、图形编码、徽标标签、排版特效、动态光束、悬浮按钮及辅助布局容器等全部剩余标准组件的官方 Ant Design v6 实际业务功能、交互逻辑与动效，并在结构定型后开放定制钩子。

## Requirements

### Requirement: Interactive Image preview group and zoom-rotate-flip toolbar
图片组件 MUST 支持单图及多图分组预览（`PreviewGroup` 左右切换与 `1 / N` 计数）、控制态 `open`/`current`、自定义遮罩与加载占位，并提供完整的缩放（含滚轮缩放与拖拽平移）、左右旋转、水平/垂直翻转与复位工具栏交互。

#### Scenario: Rotating, zooming, and switching images inside PreviewGroup
- **WHEN** 用户点击多图预览组中的第 1 张缩略图打开预览层，执行放大与右旋 90 度后点击下一张按钮
- **THEN** 第 1 张图按变换矩阵实时放大旋转，切换至第 2 张图时计数更新为 `2 / N` 并重置为新图的初始视口变换

### Requirement: QRCode status masks, center icon overlay, and error-correction levels
二维码组件 MUST 支持 `Active`、`Expired`（过期遮罩与刷新触发）、`Loading`（加载旋转指示）与 `Scanned`（已扫描确认）四种状态及自定义状态渲染槽、中心 `IconSource` 嵌标、`L/M/Q/H` 纠错等级和自定义前背景色。

#### Scenario: Expired QRCode renders localized mask and triggers refresh callback
- **WHEN** 二维码处于 `Expired` 状态且用户点击遮罩上的刷新动作按钮
- **THEN** 二维码上方覆盖半透明模糊遮罩与当前语言包的过期文案，点击刷新立即触发 `on_refresh` 回调

### Requirement: Animated Badge counters, draggable Tags, and AvatarGroup overflow popover
徽标组件 SHALL 支持数字增减时的滚轮翻牌过渡动效、独立无包裹模式、自定义偏移与多彩预设；标签组件 SHALL 支持增删进出场过渡与拖拽排序；头像组 SHALL 支持超出 `max_count` 时折叠为 `+N` 悬停气泡展示剩余头像。

#### Scenario: Incrementing Badge count animates digit roll and AvatarGroup shows overflow
- **WHEN** 徽标数值从 `9` 递增为 `10` 且设置了 `max_count = 3` 的 5 人头像组被指针悬停于 `+2` 头像上
- **THEN** 徽标数字执行平滑上下滚动翻牌过渡，同时头像组弹出包含剩余 2 个头像的气泡层

### Requirement: Rich Typography inline editing, controlled ellipsis, and shimmer sweep
排版组件 MUST 支持行内点击/图标触发编辑态（`Enter` 提交、`Escape` 取消回滚）、自定义复制文案与多语言反馈、多行受控省略展开/收起切换与固定后缀（`suffix`），以及文本流光扫掠（`shimmer`）着色效果。

#### Scenario: Inline editable Typography commits on Enter and cancels on Escape
- **WHEN** 用户点击可编辑文本进入输入框修改内容，分别按 `Escape` 或修改后按 `Enter`
- **THEN** 按 `Escape` 恢复原文本并退出编辑态，按 `Enter` 提交新文本触发变更回调并切回静态可选中文本

### Requirement: BorderBeam shader, draggable FloatButton progress, and layout parity
边框光束组件 MUST 支持可配置光束数量、周期时长、尺寸、线宽与自定义色彩的沿边框循环流光；悬浮按钮 SHALL 支持磁吸/自由拖拽、环形进度指示与菜单组展开动效；卡片、日历、时间轴、描述列表、栅格与空间紧凑布局 SHALL 补齐官方缺失变体。

#### Scenario: Draggable FloatButton with progress ring expands action group smoothly
- **WHEN** 带环形进度的可拖拽悬浮按钮组被拖动到新视口位置后点击展开子按钮菜单
- **THEN** 拖动过程保持 1:1 零漂移（`Escape` 可回滚位置），点击后子按钮组沿设定方向平滑展开且环形进度准确渲染
