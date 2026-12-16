# Proposal

## Why

当前 71 个标准组件虽已具备基础视觉骨架，但对照 `.ref/ant-design` v6.7.3（`tools/parity/mapping.toml` 与 `coverage.md`），整体覆盖率仅 50.9%，仍有 **60 个组件共 375 个官方场景处于 `missing = true`**：不仅缺少键盘闭环与细腻过渡动效，还缺失大量用户可感知的**官方实际业务功能**（如 `QRCode` 状态遮罩与嵌标、`Image` 多图预览缩放旋转工具栏、`BorderBeam` 动态光束、`Notification` 倒计时进度条与悬停暂停、`Message` 按 Key 原地更新、`Select` 虚拟长列表/分词/自定义底栏、`Cascader` 多选策略与悬停/搜索、`TimePicker` 范围与 12 小时制、`ColorPicker` 渐变色标、`Drawer` 拖拽调宽与多层推挤、`Form` 动态 `FormList` 与字段依赖校验、`Tree` 搜索高亮与拖拽重排、`Table` 多列排序/筛选浮层/展开行/树形行/固定列/行列合并等）。在 `desktop-first-extensible-foundation` 就绪底座原语后，必须在进入桌面新套件前，把现有 71 个标准组件（除纯 Web CSS/DOM 专属废案外）的**实际业务功能、交互逻辑与固定拓扑动效**全量补齐，并在节点拓扑定型后同步挂载 `Slot` 与 `Part` 扩展钩子。

## What Changes

- 对照 `.ref/ant-design` v6.7.3 与 `tools/parity/mapping.toml`，分 5 大批次系统补齐现有 71 个标准组件除纯 Web CSS/DOM API（如 `style-class` / `_semantic` / DOM `getPopupContainer`）之外的**全部官方实际功能、交互状态机与固定拓扑动效**：
  1. **浮层录入与数值/滑块组**（`Select`、`AutoComplete`、`Cascader`、`TreeSelect`、`DatePicker`、`TimePicker`、`ColorPicker`、`Mentions`、`InputNumber`、`Slider`、`Rate`、`Radio`）：补齐 `Select` 虚拟大列表/自动分词/自定义选项与底栏、`Cascader` 多选勾选策略/悬停展开/搜索/内联面板、`TimePicker` 时间范围/12 小时制/步进间隔/滚轮切换、`ColorPicker` 线性渐变多色标、`InputNumber` 滚轮步进与越界着色、`Slider` 多手柄/可增删手柄及全套键盘与方向性弹出动效。
  2. **气泡浮层、弹窗抽屉与反馈组**（`Tooltip`、`Popover`、`Popconfirm`、`Modal`、`Drawer`、`Message`、`Notification`、`Alert`、`Spin`、`Progress`、`Result`、`Skeleton`、`Watermark`）：补齐视口边缘防裁切偏移（`shift`/`force-align`）、`Modal` 自定义渲染/可拖拽与确认队列、`Drawer` 边缘拖拽调宽/多层父子推挤/容器内联渲染、`Message` 按 `key` 原地更新（`loading -> success`）与堆叠、`Notification` 倒计时进度条与悬停暂停及堆叠折叠、`Alert` 平滑关闭折叠与轮播横幅、`Spin` 延迟防抖与固定树深、`Progress` 分段色、`Skeleton` 流光动画、`Watermark` 多行与图片水印。
  3. **折叠披露、滑块导航与漫游组**（`Collapse`、`Tabs`、`Segmented`、`Menu`、`Dropdown`、`Pagination`、`Steps`、`Carousel`、`Tour`、`Anchor`、`Breadcrumb`）：补齐 `Collapse` 平滑高度展开/嵌套/无箭头/自定义图标、`Tabs` 自定义标签栏与零过冲折返墨水条、`Segmented` 胶囊圆角/纯图标/多行自定义与动态滑块跟随、`Carousel` 渐隐切换/箭头/圆点计时进度、`Tour` 非模态漫游/聚光灯平滑位移与自定义动作区、`Anchor` `targetOffset`。
  4. **表单引擎与重型数据集合组**（`Form`、`Table`、`Tree`、`List`/`Listy`、`Transfer`、`Upload`）：补齐 `Form` 状态级联/`FormList` 动态增删拖拽排序/字段依赖联动/校验触发时机/滚至首个错误项、`Table` 多列优先级排序/树形与自定义筛选浮层/可展开行与树形数据/吸顶表头与左右固定列/行列合并（`colSpan`/`rowSpan`）/行列拖拽排序/虚拟行、`Tree` 节点拖拽重排指示线/关键字搜索高亮自动展开/虚拟滚动与 `scrollTo`/异步加载、`List`&`Listy` 栅格卡片/拖拽排序/无限加载、`Transfer` 表格穿梭与树穿梭、`Upload` 目录/粘贴/头像裁剪预览与自定义进度。
  5. **媒体预览、图形编码、排版特效与通用布局组**（`Image`、`QRCode`、`Badge`、`Tag`、`Avatar`、`Typography`、`BorderBeam`、`FloatButton`、`Card`、`Calendar`、`Timeline`、`Descriptions`、`Space`、`Grid`、`Layout`、`Affix`、`ConfigProvider`）：补齐 `Image` 多图 `PreviewGroup` 与缩放/滚轮/平移/旋转/翻转工具栏、`QRCode` 四态遮罩与中心图标及纠错级别、`Badge` 数字翻牌滚动动画、`Tag` 增删动画与拖拽、`AvatarGroup` `+N` 溢出气泡、`Typography` 行内编辑/受控省略后缀/流光 `shimmer`、`BorderBeam` 沿框流光着色器、`FloatButton` 拖拽与进度环，以及其余通用布局缺失特性。
- **节点拓扑定型后同步开槽**：每完成一批组件的固定节点拓扑（Fixed-Topology）重构与动效验收，即在该批已定型的结构上绑定富内容 `Slot` 渲染器与类型安全的语义 `Part` 局部修饰钩子，杜绝结构重排引发的二次返工。

## Capabilities

### New Capabilities
- `overlay-pickers-interaction-motion`: 浮层选择与日期/时间/颜色录入组件的官方交互状态机、键盘闭环、方向性弹出退场动效及定型后的 `Slot`/`Part` 扩展钩子。
- `feedback-popups-dialogs-motion`: 气泡提示、模态对话框、抽屉、全局消息通知与加载遮罩的官方延时交互、遮罩/面板进出场动效、焦点归还与定型后的 `Slot`/`Part` 扩展钩子。
- `disclosure-navigation-motion`: 折叠面板、标签页、分段控制器、菜单、分页、走马灯与漫游引导的固定拓扑展开/滑块动效、键盘导航与定型后的 `Slot`/`Part` 扩展钩子。
- `form-collection-interaction-alignment`: 表单引擎（含动态列表与依赖联动）、数据表格、树形控件、列表、穿梭框与上传控件的官方全量实际功能、交互状态机、节点动效及定型后的 `Slot`/`Part` 钩子。
- `display-media-utility-feature-parity`: 图片预览组、二维码、徽标翻牌、可编辑/流光排版、边框光束、可拖拽悬浮按钮及卡片/日历/时间轴/布局容器的官方实际功能与动效补齐。

### Modified Capabilities

## Impact

- **核心组件域 (`crates/antd-rune/src/{data_entry, data_display, feedback, navigation}/`)**：
  - 在不动摇 `.build(&UiCtx)` 公开签名的前提下，用 `primitives::motion`、`FieldChrome`、`PopupFrame`、`SelectionModel` 重整组件内部固定节点拓扑，并在结构稳定后补齐 `Slot` 与 `PartModifiers` 挂载点（保持每文件 `< 800` 行）。
- **Rune 全链路自动化测试 (`crates/antd-rune/tests/*`, `tools/parity/scenarios/*.yaml`, `examples/antd-gallery/tests/*`)**：
  - 全面采用基座 `RuneTestHarness` 为 5 大批次补齐多帧指针/拖拽回滚/键盘闭环、动效单调零过冲与 0-FPS 待机、以及 `Light/Dark × en-US/zh-CN` 矩阵自动化测试；将 `tools/parity/scenarios/*.yaml`（目前仅 16 个 P0 组件）与无 BOM `--script` / `--strip` DX12 动效序列帧胶片自动化扩展至全部交互与着色器组件。
- **前后序变更衔接**：
  - 承接 `desktop-first-extensible-foundation`（Step 1），作为启动 `desktop-native-widget-suite`（Step 3）与 `workspace-layered-crate-split`（Step 4）的前置质量基线。