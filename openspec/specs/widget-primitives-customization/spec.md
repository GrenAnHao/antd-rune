# widget-primitives-customization Specification

## Purpose

向组件层与外部扩展层公开经过验证的视觉外壳、固定拓扑过渡动效与无头交互原语，并提供动态图标源、富内容插槽与语义部位修饰器三层扩展契约底座，赋能后续组件交互动效对齐与二次定制。

## Requirements

### Requirement: Public visual, shader, and fixed-topology motion primitives
组件库 MUST 将 4 变体表单域外壳、锚定弹出层容器、抗锯齿双圆盘圆环、GPU 圆弧进度以及统一的固定拓扑动效原语（方向性浮层进出场、模态遮罩与边缘滑入退场、内联折叠披露容器、无回弹滑块曲线）作为公开模块导出，且所有动效原语 MUST 遵守 `theme.motion` 开关并在静止后保持 0-FPS 待机。

#### Scenario: Motion primitive falls back to instant transition when motion is disabled
- **WHEN** `theme.motion` 设为 `false` 时组件调用公开的浮层或折叠披露动效原语构建容器
- **THEN** 原语返回零时长的瞬时过渡配置而不产生任何插值动画帧

#### Scenario: Custom domain input reuses four-variant field chrome
- **WHEN** 外部自定义录入控件使用公开的表单域外壳原语分别配置 `Outlined`、`Filled`、`Underlined`、`Borderless` 及校验错误态并获得焦点
- **THEN** 该自定义控件呈现出与内置输入框完全一致的背景切换、边框着色与焦点过渡效果

### Requirement: Desktop multi-selection and zero-drift drag primitives
原语层 SHALL 提供支持单选、修饰键点选切换、连续区间框选/Shift 连选及键盘游标导航的无头选择模型，以及支持按下快照保存与 `Escape` 撤销恢复的零漂移拖拽会话原语。

#### Scenario: Shift range selection and Ctrl toggle in a collection
- **WHEN** 用户在接入无头选择模型的列表中点击第 2 项、按住 `Shift` 点击第 5 项，随后按住 `Ctrl`（或 macOS `Cmd`）点击第 3 项
- **THEN** 选择模型依次产出 `{2, 3, 4, 5}` 的连续选中集合，并精确反选第 3 项得到 `{2, 4, 5}`

#### Scenario: Escape key cancels active drag session to initial value
- **WHEN** 用户按下指针拖动接入零漂移拖拽原语的滑块或分割手柄产生位移，但在释放指针前按下 `Escape` 键
- **THEN** 拖拽会话立即中止并将目标值精确回滚至指针按下瞬间的起始快照值

### Requirement: Dynamic and custom icon sources
所有接收图标属性的组件 SHALL 支持统一的多态图标源抽象，同时兼容编译期静态图标引用、运行时动态加载的矢量图标以及自定义渲染元素。

#### Scenario: Passing runtime-loaded vector icon to button and menu item
- **WHEN** 调用方在运行时构造或从插件资源解析出动态矢量图标对象并传入按钮与菜单项的图标属性
- **THEN** 按钮与菜单项按当前尺寸和前景色正常光栅化该动态图标，且不影响原有静态图标常量的直接传入

### Requirement: Ergonomic slot abstraction with string auto-conversion
原语层 SHALL 提供同时支持纯文本字符串一行式自动转换与上下文自定义元素闭包渲染的富内容插槽（`Slot`）类型，并保留可选纯文本检索索引供过滤与无障碍标签使用。

#### Scenario: Passing plain string literal or custom closure into a Slot API
- **WHEN** 调用方分别向接收 `Slot` 的接口传入静态字符串 `"Confirm"` 与返回复合图标加徽标元素的上下文渲染闭包
- **THEN** 两种调用方式均无需额外包装样板即可通过类型检查并在目标上下文中正确渲染

### Requirement: Zero-overhead typed semantic part modifier contract
原语层 MUST 提供默认零堆分配的类型安全部位修饰器容器（`PartModifiers<P>`）及根容器修饰协议，并在已定型的基准原子控件（如 `Button` 与 `Input`）上完成挂载验证，供其余组件在节点拓扑定型后统一接入。

#### Scenario: Overriding input frame and affix parts via benchmark part hooks
- **WHEN** 调用方通过部位修饰钩子为特定输入框的 `Frame` 与 `Suffix` 部位追加自定义圆角、背景或点击监听
- **THEN** 目标部位精确应用调用方的元素修饰变更，输入框其余部位的默认 4 变体焦点逻辑保持完好
