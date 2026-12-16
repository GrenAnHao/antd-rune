# Proposal

## Why

`antd-rune` 已完成 71 个组件的初版交付，但当前架构建立在“1:1 复刻 Web 版 Ant Design DOM 规范”之上：组件构建签名分裂（`.build(&theme)` vs `.build(&theme, &mut overlays)`）导致表格单元格或复合容器插槽内无法自由嵌套浮层组件；40 个源文件各自维护全局 `thread_local!` 缓存导致多窗口状态串扰与动态节点内存泄漏；30 余个组件在 `::new()` 构造期硬编码了英文默认文案（如 `"Please select"`、`"OK"`、`"Yes"`、`"No data"`）且缺乏全局/局部国际化（i18n）引擎；全封闭的 `String` / `&'static Icon` 构建器与 `pub(crate)` 私有原语阻碍了业务自定义扩展与原生桌面高密度/系统宿主能力的演进。现在需要先完成基座、全量组件国际化与扩展架构改造，确立“保留 Ant Design 色彩/Token 基因、面向原生桌面客户端优先扩展（Desktop-First）”的架构底座。

## What Changes

- **BREAKING**: 将全量 71 个组件及 `AntApp` / `AppFeedback` 的构建终结方法统一收敛为单一 `.build(cx: &UiCtx)` 签名，彻底移除 `.build(&theme)` 与 `.build(&theme, &mut overlays)` 双签名割裂，并同步迁移 `examples/antd-gallery` 与 `examples/antd-pro`。
- 引入统一渲染上下文 `UiCtx`：聚合当前作用域 `AntTheme`、多语言国际化包 `AntLocale`、支持深层任意插槽投递浮层的 `OverlaySink`、窗口级组件状态存储句柄 `WidgetStore` 以及桌面宿主抽象接口 `DesktopHost`，并支持 `cx.with_theme(...)` 与 `cx.with_locale(...)` 局部作用域嵌套。
- 建立覆盖全量 71 个内置组件与未来扩展组件的国际化体系（`AntLocale` & `LocaleExtensions`）：内置 `en-US` 与 `zh-CN` 语言包（含日历星期/月份/周起始日与动态计数模板），将全部组件的默认文案从 `::new()` 急切硬编码改为 `Option<String>` 在 `.build(&UiCtx)` 期惰性回退 `cx.locale()`，并开放基于 `TypeId` 的 `CustomLocale` 扩展槽供桌面套件与第三方组件注册多语言包。
- 引入带帧周期标记-清扫回收（Frame-Epoch GC）的窗口作用域 `WidgetStore`，统一接管非受控组件状态与触发器几何测量缓存，全面替换并移除现有 40 个源文件中的 `thread_local!` 全局静态 `HashMap` 及零散的 `clear_*_cache()` 函数。
- 扩展 `AntTheme` 与 `ConfigProvider`：新增面向原生桌面软件的高密度档位（`DensityProfile::DesktopCompact` / `IdeDense` 及等宽数字排版支持），并开放基于 `TypeId` 的类型安全自定义 Token 派生扩展槽（`ThemeExtensions` / `TokenDeriver`）。
- 抽离并公开 `primitives` 视觉、动效与无头交互原语模块：将统一固定拓扑动效原语（`MotionPrimitives`：方向性浮层进出场、模态遮罩与抽屉滑入退场、平滑内联折叠披露容器、零过冲滑块曲线 `slide_anim`）、悬停防抖触发器辅助（`PopupTriggerController`）、4 态输入框外壳（`FieldChrome`）、锚定浮层框（`PopupFrame`）、抗锯齿同心圆环（`ConcentricRing`）、WGSL 圆弧（`CircularArc`）、零漂移拖拽会话（`DragSession`）以及桌面级多选游标状态机（`SelectionModel`）提升为公开稳定 API。
- 建立零返工的三层扩展协议底座：在原语层就绪 `IconSource`（解除 `&'static rune::Icon` 编译期限制）、`Slot` 富内容插槽与 `PartModifiers<P>` 语义部位修饰器契约，并在结构已定型的基准原子组件（`Button`、`Input`）上率先挂载；其余节点拓扑尚未定型的复杂组件仅在基座阶段完成机械签名/`WidgetStore`/`AntLocale` 迁移，待下一阶段 `component-interaction-motion-alignment` 对齐官方交互与动效、固定节点拓扑后再同步挂载各自的 `Slot` 与 `Part` 钩子。
- 建立桌面宿主抽象与双轨制质量门禁：定义纯 Rust `DesktopHost`（涵盖文件对话框、剪贴板、窗口控制等宿主 Provider Trait，无头测试默认注入零弹窗内存桩，通过可选 Cargo feature 对接 OS 原生实现）；将 `tools/parity` 与工作区校验策略调整为双轨制。
- 建立统一的 Rune 原生自动化测试底座（`RuneTestHarness` 与 `--script`/`--strip` 胶片自动化）：封装多帧真人指针/拖拽回滚/悬停桥接/键盘模拟、动效单调零过冲与稳态 0-FPS 待机断言、`(Light/Dark) × (Standard/IdeDense) × (en-US/zh-CN)` 矩阵巡检、`WidgetStore` 帧纪元 GC 防漏校验，以及无 BOM `--script` JSON 事件回放与 DX12 GPU 快照/胶片自动化工具。

## Capabilities

### New Capabilities
- `ui-render-context`: 统一的 `UiCtx` 渲染上下文、单一 `.build(cx)` 组件构建协议、嵌套局部主题作用域（`with_theme`）及跨层级浮层自动收集（`OverlaySink`）。
- `scoped-widget-state`: 窗口/应用级隔离的 `WidgetStore` 非受控状态与布局测量存储，具备受控/非受控统一接入原语及帧周期未挂载状态自动 GC 机制。
- `theme-density-extensions`: 桌面原生多级密度档位（`DensityProfile`、等宽数字度量）与开放式自定义语义/组件 Token 注册及自动重派生机制（`ThemeExtensions`）。
- `component-i18n-locale`: 全组件惰性国际化语言包引擎（内置 `en-US` / `zh-CN`、日历与复数模板、局部 `with_locale` 覆盖）及面向扩展组件的开放式 `CustomLocale` / `LocaleExtensions` 注册协议。
- `widget-primitives-customization`: 公开的视觉与无头交互原语库（`FieldChrome`、`PopupFrame`、`SelectionModel`、`DragSession` 等）以及组件 `Slot`、`IconSource` 和语义 `Part` 局部修饰扩展接口。
- `desktop-host-abstraction`: 绑定于上下文的纯 Rust 桌面宿主能力 Trait 抽象（文件选择、系统拖放路径、窗口与剪贴板控制）、可选原生 Feature 适配边界及桌面优先双轨制验证契约。
- `rune-automated-test-harness`: 统一的 Rune 无头 `Runtime` 多帧交互/动效/0-FPS/多维主题语言矩阵/GC 防漏自动化断言底座及无 BOM `--script` / `--strip` DX12 GPU 胶片回归自动化工具。

### Modified Capabilities

## Impact

- **核心库 (`crates/antd-rune`)**：
  - 新增上下文、国际化与状态底座模块（`context` / `locale` / `store` / `host` / `primitives`），改造 `app_root.rs`、`overlay.rs`、`theme/`（`seed.rs`、`token.rs`、`algorithm.rs`）与 `ConfigProvider`。
  - 统一改造 `general/`、`layout/`、`navigation/`、`data_entry/`、`data_display/`、`feedback/`、`other/` 下全部 71 个组件的 `.build(cx)` 入口，清理 40 个文件中的 `thread_local!` 静态表，并将所有硬编码默认 UI 文案迁移至 `cx.locale()` 惰性解析。
  - 全量接收图标的组件接入 `IconSource`，`Upload` 接入 `DesktopHost` 文件选择钩子，已在基座定型的基准原子组件（`Button`、`Input`）接入 `Slot` / `Part` 修饰器（复杂组件的细粒度 `Slot`/`Part` 挂载移交后续 `component-interaction-motion-alignment` 在固定拓扑定型时一并完成）。
- **示例与文档 (`examples/antd-gallery`, `examples/antd-pro`, `docs/REACT_TO_ANTD_RUNE.md`)**：
  - 全部视图构建代码与无头交互测试同步迁移至 `UiCtx` + `.build(&cx)` 单一签名。
- **工具链与治理规范 (`AGENTS.md`, `tools/parity`)**：
  - 建立 Tier-1（Web Token 基线对拍）与 Tier-2（原生桌面扩展免 Web DOM 对拍、改走 Headless `Runtime` + DX12 自有快照）双轨门禁配置。
- **外部依赖**：
  - 默认依赖保持零新增 OS 弹窗依赖（`#![forbid(unsafe_code)]` 不变）；OS 原生文件框/剪贴板适配器仅在可选 Cargo feature（如 `native-host`）开启时按需引入。