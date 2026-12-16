# Design

## Context

动机见 `proposal.md` - Why，行为契约见 `specs/` 下 3 个能力规范。本变更是架构演进路线图的最终收官阶段（Phase 4），在 `desktop-first-extensible-foundation`（统一 `UiCtx`、`WidgetStore`、`primitives`、`AntLocale`）与 `desktop-native-widget-suite`（`desktop/*` 六大套件）已在模块级解耦的基础上，执行物理 Crate 拆分与编译特性矩阵落地。

## Goals / Non-Goals

**Goals:**
- 利用 Cargo 包边界将单向依赖图固化为编译器级约束：`antd-tokens`（零 UI 节点构建依赖，仅色彩/Token/Locale 数据与算法）-> `antd-primitives`（`UiCtx`、`WidgetStore`、`DesktopHost`、无头控制器、视觉外壳、基础图标类型）-> `antd-widgets` / `antd-desktop` -> `antd-pro-kit` -> `antd-rune`（门面重导出）。
- 细粒度控制图标与组件域编译开销：把 700+ 官方矢量图标划分为核心高频内置图标（供内部组件箭头、关闭、校验勾选使用）与可选 `full-icons` 扩展包，显著降低最小客户端二进制体积与编译耗时。
- 保证跨包 i18n 与自定义 Token 体验零断层：`AntLocale` 与 `LocaleExtensions` 下沉至 `antd-tokens`，任何上层包或第三方包均通过 `CustomLocale` 自动挂载语言包。

**Non-Goals:**
- **不在本阶段改变前序阶段已定型的组件 `.build(&UiCtx)` 公开调用语义**：物理拆包属于模块搬迁与门面重导出，下游通过 `antd_rune::prelude::*` 的业务代码保持源码兼容。

## Decisions

### Decision 1: 严格无环五层包职责切分与核心图标最小集剥离

- **方案**：
  - `antd-tokens`：仅依赖 `rune` 基础 `Color`/`Shadow`/`TextStyle`（及可选 `serde`），包含 `types`（sRGB LUT 与色彩混合）、`theme`（`SeedToken`、`AntTheme`、`DensityProfile`、`CustomToken`/`ThemeExtensions`）与 `locale`（`AntLocale`、`en-US`/`zh-CN` 基础文案、`CustomLocale`/`LocaleExtensions`）。
  - `antd-primitives`：依赖 `antd-tokens` + `rune` + `rune-headless`，包含 `UiCtx`、`OverlayLayer`/`OverlaySink`、`WidgetStore`、`DesktopHost`（及可选 `native-host` 适配）、`motion`、`wave`、`primitives/*`（`FieldChrome`、`PopupFrame`、`ConcentricRing`、`CircularArc`、`SelectionModel`、`DragSession`、`IconSource`、`Slot`、`PartModifiers`）以及组件内部必需的约 30 个核心系统 UI 图标（`CoreIcon`），避免原语与组件强依赖全量 700+ 图标表。
  - `antd-widgets`：71 个标准组件（按 `general`、`layout`、`navigation`、`data-entry`、`data-display`、`feedback`、`other` 划分 Cargo features，组件间内部跨类复用通过 feature `dep` 自动声明，例如 `Table` 依赖 `pagination` 与 `checkbox` 所在子特性）。
  - `antd-desktop`：依赖 `antd-tokens` + `antd-primitives`（必要时依赖 `antd-widgets` 的基础 `general` 特性），承载 6 大桌面组件与 `DesktopLocale`。
  - `antd-pro-kit`：承载可复用的 `SchemaForm`、`CrudToolbar` 等企业级复合构建器与 `ProLocale`。
- **备选方案对比**：
  - *备选 A：每个组件拆一个独立微包（70+ Crates）* —— **放弃**。会导致 Cargo 元数据解析缓慢、版本发布地狱与跨组件共享辅助类型困难。

### Decision 2: `antd-rune` 门面包 Feature 矩阵与条件编译零警告保障

- **方案**：
  - `crates/antd-rune/Cargo.toml` 定义 `default = ["widgets-full", "desktop", "full-icons"]`，同时暴露细粒度开关 `general`、`layout`、`navigation`、`data-entry`、`data-display`、`feedback`、`other`、`desktop`、`pro`、`native-host`、`full-icons`。
  - 在 CI / 本地验证脚本中加入多组特征组合矩阵检查（`--no-default-features`、`--features general,data-entry`、`--features desktop`、`--all-features`），杜绝条件编译遗漏导致的 `unused import` 或断裂引用。

### Decision 3: 公开 `antd-primitives/testing` 自动化测试特性并以独立黑盒契约测试兜底

- **方案**：
  - 将 `RuneTestHarness` 置于 `antd-primitives` 的可选 `testing` Cargo feature 下（生产构建默认不编译测试桩代码，下游在 `[dev-dependencies]` 开启 `features = ["testing"]` 即可开箱复用全部多帧指针、动效曲线、8 维主题/密度/i18n 矩阵与 `--script` 构造器）。
  - 在 `crates/antd-primitives/tests/custom_widget_contract.rs` 中模拟外部第三方开发者：仅导入 `antd_tokens` 与 `antd_primitives`（含 `testing`），完整实现一个带 `CustomToken`、`CustomLocale`（中英文双语）、`FieldChrome`、`PopupFrame`、`SelectionModel` 和 `WidgetStore` 的自定义组件，并直接用公开的 `RuneTestHarness` 执行多帧交互、动效 0-FPS 收敛、8 维矩阵与 GC 回收自动化断言，作为 `docs/CUSTOM_WIDGET_GUIDE.md` 的活文档验证。

## Risks / Trade-offs

- **[Risk] `antd-widgets` 内部分类之间存在交叉引用（如 `Table` 用了 `Checkbox`、`Pagination`、`Spin`、`Empty`），单独开启 `data-display` feature 时编译失败** → **Mitigation**: 在 `antd-widgets/Cargo.toml` 中精确梳理并声明内部特性依赖链（例如 `data-display = ["general", "feedback-core", ...]` 或提炼基础子特性），并通过特性矩阵编译测试自动化兜底。
- **[Risk] 物理搬迁几百个文件导致 `tools/sync_antd_assets.py` 等脚本路径失效** → **Mitigation**: 同步更新 `tools/sync_antd_assets.py`、`tools/capture_readme_snaps.py` 与 `tools/dev_watch.ps1` 中的源码与图标输出路径配置，并在任务清单中逐一执行脚本验证。