# disclosure-navigation-motion Specification

## Purpose

对齐折叠面板、标签页、分段控制器、导航菜单、下拉菜单、分页器、步骤条、走马灯与漫游引导的固定拓扑展开/收起过渡、无回弹滑块跟随动效、键盘漫游逻辑以及结构定型后的扩展钩子。

## Requirements

### Requirement: Smooth fixed-topology disclosure and arrow rotation motion
折叠面板与内联子菜单在展开和收起时 MUST 采用固定节点拓扑配合平滑尺寸裁剪过渡与展开箭头角度旋转动画，避免直接整棵挂载/卸载内容节点造成的突兀跳变或内部焦点闪断。

#### Scenario: Accordion Collapse smoothly transitions between sibling panels
- **WHEN** 手风琴模式下的折叠面板从第 1 项点击或按 `Enter` 切换展开第 2 项
- **THEN** 第 1 项内容平滑折叠裁剪且箭头旋回关闭角度，同时第 2 项平滑展开且箭头旋转至展开角度，全程无弹性过冲抖动

### Requirement: Complete official variants for Collapse, Segmented, Carousel, and Tour
折叠面板 SHALL 支持多层嵌套、无边框/幽灵态、隐藏箭头及自定义展开图标位置；分段控制器 SHALL 支持胶囊圆角、纯图标、多行自定义节点及动态增删项时的滑块宽度自适应；走马灯 SHALL 支持渐隐（`fade`）切换、前后导航箭头与圆点自动轮播计时进度；漫游引导 SHALL 支持非模态模式、聚光灯目标平滑滑动切换与自定义底部动作区。

#### Scenario: Tour spotlight glides between target elements in modal and non-modal modes
- **WHEN** 用户在漫游引导中点击“下一步”从目标按钮 A 切换到目标卡片 B
- **THEN** 遮罩镂空聚光框平滑插值移动并缩放至目标 B 的包围盒（非模态模式下不渲染阻断遮罩且允许直接操作页面）

### Requirement: Zero-overshoot sliding active indicators and keyboard roving navigation
标签页、分段控制器与导航菜单的活动指示条/滑块背板 MUST 采用支持中途反向无缝衔接的零过冲减速曲线平滑滑行，且全部导航组件（含分页快速跳转与漫游引导步进）SHALL 支持方向键/`Home`/`End`/`Enter` 完整键盘操作。

#### Scenario: Rapidly switching Tabs reverses ink bar smoothly mid-flight
- **WHEN** 用户在标签页指示条尚未滑行到位时立即点击或用方向键切回前一个标签页
- **THEN** 指示条从当前中间几何位置无回跳、无过冲地平滑折返至新目标标签页下方

### Requirement: Post-stabilization slot and part hooks on navigation and disclosure widgets
在折叠面板、标签页、分段控制器、菜单与下拉菜单的固定拓扑与滑块层定型后，组件 MUST 提供标签头/菜单项/面板头 `Slot` 自定义渲染器与针对导航栏、活动滑块及内容面板的 `Part` 修饰钩子。

#### Scenario: Rendering custom badge and close action inside TabPane header slot
- **WHEN** 调用方为标签页项传入含状态徽标与操作按钮的自定义标题插槽并切换激活页签
- **THEN** 标签页底部活动墨水条依然按该自定义标题槽的实际测量宽度精确对齐并平滑滑行
