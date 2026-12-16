# desktop-host-abstraction Specification

## Purpose

建立纯 Rust 的桌面宿主能力抽象接口与可选原生 Feature 边界，将文件选择、剪贴板和窗口控制与 UI 渲染层解耦以保障无头测试确定性，同时确立桌面优先的双轨制验证契约。

## Requirements

### Requirement: Pure-Rust desktop host provider traits
渲染上下文 MUST 暴露纯 Rust 定义的桌面宿主能力接口（涵盖本地文件/目录选择、剪贴板读写与窗口控制请求），并在未注入操作系统宿主时默认提供零系统弹窗的内存确定性空实现或测试桩。

#### Scenario: Headless test triggers file selection through mock host provider
- **WHEN** 无头测试向渲染上下文注入预置了返回路径列表的内存文件选择桩并触发文件录入控件的选择动作
- **THEN** 控件立即接收到预置的本地文件路径列表并更新文件状态，全程不阻塞线程且不弹出任何操作系统原生对话框

#### Scenario: Window control request dispatches through host interface
- **WHEN** 自定义标题栏或窗口控制组件触发最小化、最大化切换或关闭操作
- **THEN** 请求被结构化转发给当前渲染上下文绑定的窗口控制宿主实现处理

### Requirement: Optional feature boundary for native OS integration
任何对接真实操作系统对话框或系统服务的原生宿主适配器 MUST 通过可选编译特性（Cargo feature）隔离，默认构建不得强制引入会产生阻塞弹窗的系统级依赖，且全工作区 MUST 维持零 `unsafe` 代码约束。

#### Scenario: Default build compiles without native OS dialog dependencies
- **WHEN** 下游工程以默认特性编译并运行组件库与全部无头测试套件
- **THEN** 编译过程不链接外部系统文件对话框库，且无头运行环境保持 100% 纯内存确定性执行

### Requirement: Dual-track desktop and web parity verification governance
质量验证工具链 MUST 严格区分“Tier-1 标准 71 组件官方功能与视觉基准”与“Tier-2 纯桌面新增扩展特性”：严禁将 `tier2-desktop` 豁免用于逃避现有 71 个标准组件的任何非 DOM/CSS 官方功能、逻辑或动效缺口；仅纯桌面新增档位（如 `IdeDense`）与独立桌面新套件可标记为 `tier2-desktop` 免除浏览器像素对拍并改由无头交互测试与原生 GPU 快照验收。

#### Scenario: Running parity check with Tier-2 desktop extensions registered
- **WHEN** 校验流水线扫描到标记为原生桌面扩展或高密度模式的场景与组件演示
- **THEN** Web Playwright 对拍器自动跳过其浏览器 DOM 像素比对而不报错，转由原生无头交互测试与 GPU 快照回归套件执行验收
