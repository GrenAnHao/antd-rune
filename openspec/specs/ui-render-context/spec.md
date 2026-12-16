# ui-render-context Specification

## Purpose

提供统一的渲染上下文协议，使所有组件采用单一上下文参数完成构建，并统一承载主题、国际化语言包、作用域状态、桌面宿主、局部作用域覆盖、跨插槽浮层收集与子树记忆化重放。

## Requirements

### Requirement: Single context build contract
组件库中的所有可视组件、应用根容器与全局反馈控制器 MUST 统一使用单一渲染上下文完成构建，不再区分普通组件与浮层组件的终结方法签名。

#### Scenario: Building leaf and overlay-bearing widgets uniformly
- **WHEN** 调用方在同一视图中分别构建普通按钮组件与带下拉浮层的选择器组件
- **THEN** 两个组件均通过单一渲染上下文参数完成构建并产出各自的元素节点

#### Scenario: Legacy dual-parameter build signature is rejected
- **WHEN** 下游代码尝试调用旧版仅传主题或分开传主题与浮层容器的构建方法
- **THEN** 编译阶段直接拒绝旧签名，确保全工作区构建契约唯一

### Requirement: Deeply nested overlay emission
渲染上下文 SHALL 允许在任意深度的容器插槽、自定义单元格或复合组件回调内部投递浮层，无需中间容器显式透传浮层集合参数。

#### Scenario: Overlay widget inside a data table cell
- **WHEN** 数据表格的自定义单元格渲染回调内部构建处于展开态的选择器或气泡确认框
- **THEN** 触发器在单元格内正常布局，而其弹出面板被自动收集到应用根部的对应浮层层级中按序合成

#### Scenario: Four-tier overlay z-order preservation
- **WHEN** 不同嵌套深度的组件在同一帧内先后投递普通气泡、模态框、通知卡片与全局消息
- **THEN** 根容器按 `popups -> modals -> notifications -> messages` 的固定遮挡与命中顺序合成所有浮层

### Requirement: Scoped sub-theme and locale overrides
渲染上下文 SHALL 支持在任意子树创建局部主题或局部语言包作用域，使子树内部组件及其投递的浮层读取派生后的局部主题与语言包，同时保持与父级上下文共享同一浮层收集器、状态存储和宿主环境。

#### Scenario: Dark sidebar nested inside a light application window
- **WHEN** 浅色主窗口在侧边栏区域开启深色子主题作用域并在其中构建菜单与弹出子菜单
- **THEN** 侧边栏及其投递到根浮层的弹出子菜单均采用深色主题渲染，而主内容区组件保持浅色主题不变

### Requirement: Memoized subtree overlay replay
渲染上下文在包裹记忆化（memoized）子树时 MUST 一并缓存并重放该子树产出的活跃浮层，避免缓存命中跳过闭包执行时丢失浮层。

#### Scenario: Cache hit on a memoized subtree with an active overlay
- **WHEN** 某个记忆化子树的依赖键在下一帧未发生变化且该子树上一帧投递了可见浮层
- **THEN** 缓存命中帧依然将该可见浮层完整重放到当前帧的根浮层集合中
