# scoped-widget-state Specification

## Purpose

提供窗口与应用实例级隔离的组件状态与布局测量存储，统一受控与非受控状态读写协议，并通过帧周期垃圾回收防止动态节点卸载后的内存泄漏，彻底取代进程/线程全局静态缓存。

## Requirements

### Requirement: Instance-isolated widget state storage
所有组件的非受控交互状态与触发器几何测量数据 MUST 存储在绑定于当前应用/窗口实例的作用域状态容器中，不得使用线程级或进程级全局静态映射表。

#### Scenario: Two independent windows render widgets with identical keys
- **WHEN** 同一线程内的两个独立窗口或无头运行时实例同时挂载键名均为 `"status-filter"` 的非受控下拉选择器并操作其中一个
- **THEN** 仅被操作实例中的选择器展开并更新选中值，另一实例中同键名选择器的状态完全不受影响

### Requirement: Unified controlled and uncontrolled state resolution
状态容器 SHALL 为组件开发者提供统一的受控/非受控双模状态解析协议：当调用方显式传入受控值或变更回调时优先以受控数据源为准，未提供时自动回退至作用域存储中的非受控状态。

#### Scenario: Uncontrolled widget interactive fallback
- **WHEN** 调用方构建树形控件、折叠面板或选择器时省略受控选中值与状态变更回调
- **THEN** 用户点击或键盘操作依然能在作用域存储中持久化状态并驱动真实交互刷新

#### Scenario: Controlled widget delegates truth to caller state
- **WHEN** 调用方显式绑定受控值与变更回调并在回调内拦截或拒绝某次变更
- **THEN** 组件下一帧严格按调用方传入的受控值渲染，不出现内部非受控副本覆盖受控值的情况

### Requirement: Frame-epoch garbage collection of unmounted keys
作用域状态容器 MUST 跟踪各组件键名的最近活跃帧周期，并在连续超过配置保留阈值的帧周期未再访问时自动清理已卸载动态组件的状态与几何缓存条目。

#### Scenario: Dynamic tab or list row unmount reclaims state memory
- **WHEN** 动态创建并交互过的 1000 个带独立键名的行内下拉菜单从视图树中卸载并经历垃圾回收帧窗口
- **THEN** 状态容器自动回收这 1000 个未再访问键名的存储条目，容器活跃条目数回落至当前挂载组件规模

#### Scenario: Scoped prefix namespace prevents sibling collision
- **WHEN** 同一视图内两个不同业务模块分别在各自命名的子作用域下渲染相同局部键名的非受控组件
- **THEN** 状态容器按完整作用域路径隔离两者的内部状态，不发生键名覆盖或类型转换冲突
