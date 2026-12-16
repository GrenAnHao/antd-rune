# Design

## Context

背景动机参见 `proposal.md` - Why，行为契约参见 `specs/` 下 7 个能力规范。当前工作区在工程落地时受以下硬性约束塑造：

1. **Rune 视图与事件模型约束**：Rune 应用采用纯函数视图 `view(s: &S, cx: &mut Cx<S>) -> El`（仅持有 `&S` 共享引用），而通用组件库必须通过类型擦除处理器（`TxHandler::from_erased`、`DragHandler::any`、`StateAccess`）抹平具体业务 `S` 类型，不能给 71 个组件结构体附加 `<S>` 泛型传染。
2. **渲染与代码卫生红线**：全工作区强制 `#![forbid(unsafe_code)]`、`unused_must_use = "deny"`、零编译警告、静态页面 0-FPS 待机，且每个 `.rs` 源文件严格控制在 **800 行以内**（目前已有 `pagination_parts.rs`、`steps.rs`、`dropdown_menu.rs`、`token.rs` 等 15 个文件处于 700~788 行区间，不能靠往现有大文件硬塞代码实现扩展）。
3. **记忆化（Memo）跳过副作用**：`examples/antd-gallery` 等大规模视图广泛使用 `rune::memo(key, deps, || ...)` 缓存静态子树。若子树内通过上下文旁路投递了浮层，当下一帧 `deps` 命中跳过闭包执行时，直接用简单 `Vec<El>` 收集浮层会导致该帧浮层丢失。

## Goals / Non-Goals

**Goals:**
- 在单包 `crates/antd-rune` 内确立清晰的内部模块分层（`context`、`store`、`host`、`primitives`、`theme`、7 大组件域），为未来物理拆包预留零环依赖边界。
- 用单一 `&UiCtx` 构建协议统一全量 71 个组件、`AntApp`、`AppFeedback` 以及 `antd-gallery` / `antd-pro` 示例，一步到位消除双签名历史包袱。
- 在不给组件引入 `<S>` 泛型、不使用 `unsafe`、不依赖任何 `thread_local!` 的前提下，实现实例隔离且带帧级自动 GC 的 `WidgetStore`。
- 提供零破坏人体工学的扩展接口：原有传 `&str` 文案和 `&'static rune::Icon` 的调用点无需改写即可通过 `From` 自动适配新的 `Slot` 与 `IconSource`。

**Non-Goals:**
- **不在本次变更中进行 Cargo Workspace 多 Crate 物理拆分**：保持 `crates/antd-rune` 单包导出结构，避免物理拆包与 71 个组件签名迁移同时发生造成过大的 Git 冲突面。
- **不给内部节点拓扑尚未定型的复杂组件提前硬绑细粒度 `Part` 钩子**：复杂组件（如 `Collapse`、`Modal`、`Drawer`、`Select`、`Tree`、`Tabs`）在补齐官方固定拓扑动效时会重排内部 `El` 层级；本次仅在原语层交付 `Slot` / `PartModifiers<P>` 并在已定型的 `Button`、`Input` 上挂载验收，其余组件留待紧随其后的 `component-interaction-motion-alignment` 在节点拓扑定型时同步开槽，杜绝二次返工。
- **不在本次变更中开发全套 `antd-desktop` 独立重型新组件**（排在 `component-interaction-motion-alignment` 之后的 Step 3）。
- **不引入默认开启的外部 OS 弹窗依赖**：默认构建不链接外部原生对话框库，仅定义 `DesktopHost` Trait、内存测试桩及可选 `native-host` feature 扩展点。

## Decisions

### Decision 1: 采用共享引用 `&UiCtx` + 内部可变 `OverlaySink` + `cx.memo` 浮层重放

- **方案**：
  - `UiCtx` 定义为轻量可克隆句柄（内部包含 `theme: Rc<AntTheme>`、`locale: Rc<AntLocale>`、`overlays: Rc<RefCell<OverlayCollector>>`、`store: WidgetStore`、`host: Rc<dyn DesktopHost>`、`scope: Rc<str>`），支持 `with_theme`、`with_locale` 与 `with_scope` 无损派生。
  - 所有组件统一终结为 `pub fn build(self, cx: &UiCtx) -> El`（纯浮层挂载型如 `Modal` / `Drawer` 亦统一接受 `cx: &UiCtx`，按自身语义投递到 `cx.push_modal(...)` 或返回空占位/内联节点）。
  - `cx.with_theme(sub_theme)` 与 `cx.with_scope("sub")` 返回派生 `UiCtx` 值（共享同一个 `overlays`、`store` 与 `host`，仅替换 `theme` 或追加 `scope` 前缀），因此深色局部侧边栏中弹出的菜单浮层在构建时即捕获深色 `sub_theme`。
  - 提供 `cx.memo(key, deps, |sub_cx| -> El)` 包装 `rune::memo`：执行闭包时在 `OverlayCollector` 中开启临时帧切片捕获该子树产生的四层浮层并存入 `WidgetStore`；当后续帧 `rune::memo` 缓存命中未执行闭包时，`cx.memo` 自动从 `WidgetStore` 取出缓存的浮层切片重放到当前帧 `OverlayCollector` 并刷新存活帧号。
- **备选方案对比**：
  - *备选 A：`build(self, cx: &mut UiCtx)` 可变借用* —— **放弃**。在 `Card::new().extra(Dropdown::new(...).build(cx)).child(Select::new(...).build(cx)).build(cx)` 等链式嵌套表达式及 `Rc<dyn Fn(&T, usize, &UiCtx) -> El>` 表格列渲染回调中，`&mut` 会引发严重的借用检查器冲突与重借用样板代码。
  - *备选 B：线程局部隐式上下文（类似 React Context 全局栈）* —— **放弃**。隐式全局栈在单元测试并发/嵌套渲染时脆弱，且违背显式数据流原则。

### Decision 2: 基于 `Rc<RefCell<WidgetStoreInner>>` 句柄与帧纪元（Epoch GC）的非受控状态存储

- **方案**：
  - `WidgetStore` 封装 `Rc<RefCell<WidgetStoreInner>>`（单线程 UI 句柄，`Clone` 仅增加引用计数，100% Safe Rust）。应用状态 `S` 持有一个 `WidgetStore` 字段（如 `GalleryState { ui_store: WidgetStore, ... }`）；对于无需跨帧保留非受控状态的纯静态快照测试，提供 `UiCtx::standalone(&theme)` 即时创建独立临时 `WidgetStore`。
  - **解决类型擦除回调写回难题**：在 `view` 阶段，非受控组件（如未传 `on_choose` 的 `Select` 或未传 `on_expand` 的 `Tree`）从 `cx.store()` 克隆该窗口专属的 `WidgetStore` 句柄捕获进 `TxHandler::from_erased(move |_, _| { store.update(...); })`。事件触发时回调直接更新该窗口实例的 `WidgetStore`，无需知道宿主 `S` 的具体类型，也彻底断绝了跨窗口/跨测试实例的 `thread_local!` 污染。
  - **存储键与 Epoch GC**：内部以 `(Rc<str> /* scope */, String /* widget_key */, TypeId)` 为键存储 `(u64 /* last_seen_epoch */, Box<dyn Any>)`。每次 `AntApp::build(&cx)`（或 `cx.finish_frame()`）递增 `epoch`，清扫 `epoch - last_seen_epoch > GC_GRACE_EPOCHS`（默认 4 帧宽限期，容忍瞬态条件分支切换与退场过渡）的所有未访问条目。
- **备选方案对比**：
  - *备选 A：要求所有非受控状态显式写入用户 `S` 结构体* —— **放弃**。拥有 20 个折叠面板、树和下拉框的页面（如 `antd-gallery` 几百个 Demo）若每个微交互都必须在顶层 `State` 手写字段，状态样板代码会膨胀数倍，且违背 `AGENTS.md` “No Static Stubs（省略回调时必须自带非受控真实交互）”原则。
  - *备选 B：保留 `thread_local!` 但加窗口 ID 前缀* —— **放弃**。无法自动感知窗口销毁，且仍需手动维护几十个分散静态表。

### Decision 3: 桌面多密度档位（`DensityProfile`）与 `TypeId` 开放式扩展 Token

- **方案**：
  - 在 `theme/` 下新增 `DensityProfile`（`Standard` 32px、`Compact` 28px、`DesktopCompact` 26px、`IdeDense` 24px），解耦单一 `bool` 型的 `compact` 标志（保留 `.compact(true)` 映射至 `DensityProfile::Compact`）。高密度档位按比例同步缩放 `control_height*`、`padding*`、`margin*`、`font_size_sm`、菜单项高与表格行内边距。
  - 在 `AntTheme` 上新增 `font_tabular(&self, size: f32) -> TextStyle` 等宽数字辅助方法，供 `Table`、`Statistic`、`Slider`、`Pagination`、`Progress` 等数值展示控件统一调用。
  - 新增 `CustomToken` trait（`fn derive(theme: &AntTheme) -> Self`）与 `ThemeConfig::register_token::<T>()`。`AntTheme` 内部持有 `extensions: HashMap<TypeId, Rc<dyn Any>>`：已注册的扩展在 `from_config` 时随主题一次性预派生；未预注册但被组件调用 `theme.ext::<T>()` 时按 `T::derive(theme)` 即时派生返回 `Cow` / `Rc<T>`，保证永不 panic。
  - 为防止 `theme/token.rs`（当前 780 行）超限，将密度缩放与扩展 Token 容器拆分至独立的 `theme/density.rs` 与 `theme/ext.rs`。
- **备选方案对比**：
  - *备选 A：用 `HashMap<String, f32/Color>` 动态键值表存自定义 Token* —— **放弃**。失去编译期类型检查、重构安全性差且每次读取需字符串哈希查找。

### Decision 4: 原语层抽离（`primitives/`）与 `IconSource` / `Slot` / `Part` 零负担人体工学

- **方案**：
  - 新建公开模块 `crates/antd-rune/src/primitives/`：
    - `motion.rs`：统一封装固定拓扑动效原语——`popup_transition(placement, theme)`（12 方位弹出缩放/位移淡入退场）、`modal_transition(theme)` 与 `drawer_transition(placement, theme)`（遮罩淡入淡出 + 面板进出场保留）、`animated_disclosure_box(theme)`（在主视图 `.instant_changes()` 下精准开启局部平滑折叠过渡并双轴裁剪）以及零过冲 `slide_anim(theme)`，全部受 `theme.motion` 控制且稳态 0-FPS。
    - `field_chrome.rs`：从 `data_entry/select_chrome.rs` 与 `input_styles.rs` 提炼 4 变体（`Outlined`/`Filled`/`Underlined`/`Borderless`）+ 校验状态色 + `focus_within` 外壳原语。
    - `popup_frame.rs`：提炼圆角浮层卡片、阴影、触发器宽度测量同步（改存 `WidgetStore`）、悬停间隙桥接辅助（`PopupTriggerController`）与锚定辅助。
    - `rings.rs`：公开双圆盘抗锯齿同心圆环与 `feedback/circular_arc` WGSL 圆弧构建器。
    - `selection.rs`：实现桌面级 `SelectionModel`（支持 `Single`、`Multiple`、`Ctrl/Cmd` 反选、`Shift` 锚点连续区间选、上下键游标及首字母匹配）。
    - `drag.rs`：封装 `Phase::Down` 起点快照绑定与 `d.cancelled()`（`Escape`）自动回滚的零漂移拖拽辅助。
  - **人体工学多态输入与分阶段开槽边界**：
    - `IconSource` 实现 `From<&'static rune::Icon>` 与 `From<Arc<rune::Icon>>`，并提供 `IconSource::custom(|cx, size, color| ...)`。现有 `.icon(AntIcon::Plus)` 零改动编译通过。
    - `Slot` 实现 `From<&str>`、`From<String>`、`From<&String>`，并提供 `Slot::render(|cx| -> El)` 及可选 `search_text`。
    - 引入轻量 `PartModifiers<P>`（内部 `Vec<(P, Rc<dyn Fn(El, &AntTheme) -> El>)>`，默认空 `Vec` 零堆分配）。本阶段仅在节点结构已完全定型的 `Button`（`ButtonPart`）与 `Input`（`InputPart`）上绑定验收；其余复杂组件仅做机械 `.build(&UiCtx)` 签名统一，留待 `component-interaction-motion-alignment` 定型拓扑时挂载。

### Decision 5: `DesktopHost` 纯 Rust 宿主接口与双轨制验证门禁

- **方案**：
  - 新建 `crates/antd-rune/src/host.rs`，定义 `DesktopHost` trait（包含 `pick_files`、`pick_folder`、`read_clipboard_text`、`write_clipboard_text`、`window_action` 等同步/回调式请求接口），默认实现为 `HeadlessHost`（无弹窗、可预置队列供无头测试断言）。在 `Cargo.toml` 预留可选 `native-host` feature 边界。
  - 改造 `Upload` 组件：当点击触发且未提供受控 `on_trigger` 时，优先向 `cx.host().pick_files(...)` 请求文件；若在演示模式回退桩下仍保持确定性非受控交互。
  - 升级 `tools/parity` 与 `AGENTS.md`：在 `tools/parity` 配置中正式支持 `tier2-desktop` 豁免分类，使桌面高密度场景、插槽化定制演示与宿主交互直接走 `cargo test` 无头交互断言与原生 DX12 快照校验，不再受限于 Web React DOM 结构。

### Decision 6: 零硬编码惰性 `AntLocale` 与 `TypeId` 开放国际化扩展槽（`LocaleExtensions`）

- **方案**：
  - 新建 `crates/antd-rune/src/locale/` 子目录（拆分为 `mod.rs`、`en_us.rs`、`zh_cn.rs`、`ext.rs`，单文件远低于 800 行）。`AntLocale` 包含 `lang_tag`（如 `"en-US"`、`"zh-CN"`）以及覆盖内置组件域的结构化子表（`common` `OK/Cancel/Yes/No`、`empty`、`select`、`modal`、`popconfirm`、`pagination`、`date_picker` / `calendar` 含星期简称、月份名、`first_day_of_week`、年月标题顺序模板、`time_picker`、`table`、`transfer`、`upload`、`tour`、`typography`、`image`、`qrcode`、`form`）。
  - **构建期惰性解析取代构造期硬编码**：将 `Select::placeholder`、`Popconfirm::ok_text`、`Modal::ok_text`、`DatePicker::placeholder` 等字段从 `String` 改为 `Option<String>`（`::new()` 默认为 `None`），在 `.build(cx: &UiCtx)` 内部通过 `self.placeholder.as_deref().unwrap_or(&cx.locale().select.placeholder)` 解析，确保顶层或局部 `with_locale` 切换时无需修改任何组件调用代码即可生效，且显式传参始终优先。
  - **开放式 `CustomLocale` 扩展协议**：镜像 `ThemeExtensions` 设计，在 `AntLocale` 内置 `LocaleExtensions`（`HashMap<TypeId, Rc<dyn Any>>`）与 `CustomLocale` trait（`fn for_locale(lang_tag: &str) -> Self`）。后续 `antd-desktop` 的 `DesktopLocale` 及外部业务组件通过 `cx.locale_ext::<MyWidgetLocale>()` 按活跃 `lang_tag` 自动获得对应语种包或用户显式注册的自定义翻译，无需膨胀核心 `AntLocale`。
- **备选方案对比**：
  - *备选 A：使用全局单例 `set_locale()` + `fluent/gettext` 字符串键查找* —— **放弃**。全局单例无法支持同一页面内局部子树的双语并排预览（如 Gallery 文档页与局部英文/中文组件对照），且动态字符串键缺乏编译期字段完整性检查。

### Decision 7: 标准化 `RuneTestHarness` 与 DX12 `--script` / `--strip` 自动化测试管线

- **方案**：
  - 新建 `crates/antd-rune/src/testing/`（通过 `#[cfg(test)]` 或可选 `testing` Cargo feature 对集成测试与下游开放），封装 `RuneTestHarness<S>`（内建 `Runtime<S>` + `WidgetStore` + `HeadlessHost`）：
    1. **多帧交互驱动**：提供 `press_hold_release(key, frames)`、`drag_and_cancel_with_escape(key, delta)`、`hover_bridge(from_key, to_key, step_dt)`，替代脆弱的单帧瞬时点击，精准暴露提前失焦和悬停闪烁缺陷。
    2. **渲染与动效不变量断言**：封装 `assert_invariants()`（零 `duplicate_keys`、点击后 `!has_focus()` 零粘滞焦点）、`assert_motion_curve(key, duration)`（逐帧采样 `rt.presented(key)` 校验单调无过冲、固定节点数无幽灵残留、结算后 0-FPS 待机，以及 `motion = false` 瞬切）与 `assert_store_gc_clean(baseline)`。
    3. **多维矩阵巡检器**：`run_matrix(view_fn)` 自动跑通 `Light/Dark × Standard/IdeDense × en-US/zh-CN` 8 种组合。
    4. **GPU 实机脚本与胶片自动化**：提供无 BOM UTF-8 `ScriptBuilder`（生成 `{"events": [...]}`）与 Python/Rust 批量执行辅助，驱动 `--profile test-quick --features dev-knobs` 构建产物自动产出 `--snap` 与 `--strip` 序列帧胶片校验着色器与抗锯齿。

## Risks / Trade-offs

- **[Risk] 一次性将 71 个组件与两个示例应用迁移至 `.build(&cx)` 涉及约 100+ 文件改动，中途容易使工作区处于不可编译状态** → **Mitigation**: 按模块分批推进，先落地 `UiCtx` / `WidgetStore` / `primitives` 新模块，再按 `general -> layout -> feedback -> navigation -> data_entry -> data_display -> other` 顺序逐域替换签名，最后一次性同步 `antd-gallery` 与 `antd-pro` 并跑通 `cargo check --workspace --all-targets`。
- **[Risk] 现有 15 个组件文件已接近 780 行上限，直接塞入 `Slot` 与 `PartModifiers` 逻辑会突破 800 行红线** → **Mitigation**: 抽离公共 `select_chrome` / `input_styles` 到 `primitives/` 本身可为原文件减负；对 >720 行的文件（如 `token.rs`、`menu.rs`、`steps.rs`、`dropdown_menu.rs`）在添加扩展钩子前先拆分子模块（如 `theme/density.rs`、`theme/ext.rs`）。
- **[Risk] `Slot` 自定义渲染后，`Select` / `Tree` 原有的基于 `label: String` 的关键字搜索过滤失去文本依据** → **Mitigation**: 数据项（如 `SelectOption`、`TreeNode`）保留语义 `label: String`（或 `search_text`）作为搜索过滤、无障碍读屏与回填标签的纯文本索引，`Slot` 作为可选覆盖的可视呈现层（`render: Option<SlotRenderer>`）。
- **[Risk] 帧级 Epoch GC 在某个折叠面板或后台 Tab 暂时隐藏子组件时误回收其内部非受控状态** → **Mitigation**: ① 默认 4 帧宽限期覆盖瞬态布局切换；② 在 `WidgetStore` 提供可选 `.preserve_scope(prefix)` / 持久标记策略，供需要跨 Tab 切换保留内部非受控状态的容器按需开启。

## Migration Plan

0. **工作区净空前置检查（Step 0）**：将当前工作区正在进行的组件交互与动效在途修改全部测试通过并提交为干净 Git 基线，绝不在脏工作区上混入全局 `.build(&UiCtx)` 签名替换。
1. **底座先行**：新建 `theme/density.rs`、`theme/ext.rs`、`locale/`（`en_us.rs`、`zh_cn.rs`、`ext.rs`）、`store.rs`、`host.rs`、`context.rs` 与 `primitives/` 模块，编写独立单元测试验证 `WidgetStore` 实例隔离、Epoch GC、`cx.memo` 浮层重放、`ThemeExtensions`、`AntLocale` / `CustomLocale` 派生、`SelectionModel` 与 `DragSession`。
2. **清除全局静态缓存、硬编码文案与统一签名**：逐分类改造 71 个组件的 `.build(&cx)` 签名，同步拔除全部 40 个文件中的 `thread_local!` 静态表与全部硬编码默认英文 UI 文案，统一替换为 `cx.store()` 与 `cx.locale()` 惰性读取。
3. **原语与基准钩子注入**：为接收图标的组件接入 `IconSource`，为 `Upload` 接入 `DesktopHost` 文件选择钩子，并在基准控件 `Button` 与 `Input` 上完成 `PartModifiers` 挂载验证（其余复杂组件的 `Slot`/`Part` 移交下一阶段 `component-interaction-motion-alignment`）。
4. **应用、文档与门禁收口**：迁移 `examples/antd-gallery`（含 `cx.memo` 侧边栏与桌面高密度预览能力）、`examples/antd-pro` 及全部无头测试，更新 `docs/REACT_TO_ANTD_RUNE.md`、`AGENTS.md` 与 `tools/parity` 双轨制配置，通过全工作区零警告编译、无头测试与 DX12 快照校验。