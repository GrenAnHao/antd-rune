# Proposal

## Why

完成 `desktop-first-extensible-foundation` 与 `desktop-native-widget-suite` 后，单包 `crates/antd-rune` 将同时承载色彩/Token/国际化引擎、底层交互原语、71 个标准组件以及 6 大桌面专属组件（总规模超过 5 万行代码）。单包结构无法从编译器层面阻止底层原语向上反向依赖业务组件，也会迫使仅需少量核心控件的轻量桌面客户端全量编译所有组件与图标，且缺少面向第三方扩展包作者的公开契约验证与开发指南。本变更旨在完成 Workspace 五层物理拆包、按需 Feature 编译裁剪与第三方扩展组件（含主题与 i18n 扩展）契约闭环。

## What Changes

- 将单包 `crates/antd-rune` 物理拆分为职责清晰、严格单向无环依赖（DAG）的 5 个 Workspace 子包：
  1. `crates/antd-tokens`：线性 sRGB 色彩算法、三层 Design Token、桌面密度档位、`CustomToken` 扩展槽，以及 `AntLocale` / `CustomLocale` 国际化核心契约与基础语言包。
  2. `crates/antd-primitives`：`UiCtx`、`WidgetStore`、`DesktopHost`、矢量图标基座，以及 `FieldChrome`、`PopupFrame`、`ConcentricRing`、`CircularArc`、`SelectionModel`、`DragSession`、`IconSource`、`Slot`、`PartModifiers`。
  3. `crates/antd-widgets`：基于 `antd-tokens` 与 `antd-primitives` 构建的 71 个标准组件（支持按 7 大分类 Cargo feature 独立裁剪）。
  4. `crates/antd-desktop`：6 大桌面原生专属套件与 `DesktopLocale` 语言包。
  5. `crates/antd-pro-kit`：面向企业桌面应用的高阶复合模板（如 `SchemaForm`、`ProToolbar` / 数据管理组合视图）及 `ProLocale` 多语言包。
- 将 `crates/antd-rune` 转型为伞状门面包（Umbrella Facade Crate）：默认重导出常用标准层以保持 `use antd_rune::prelude::*;` 零摩擦体验，并提供细粒度 Cargo features（按组件域、`desktop`、`pro`、`native-host`、`full-icons` 等）支持最小化编译裁剪。
- 对外公开 `RuneTestHarness`（通过 `antd-primitives` 的 `testing` Cargo feature 及门面重导出）并建立外部扩展组件契约验证套件与《自定义组件、国际化与 Rune 自动化测试指南》（`docs/CUSTOM_WIDGET_GUIDE.md`）：通过独立黑盒集成测试验证第三方仅依赖 `antd-tokens` + `antd-primitives`（开启 `testing`）即可构建并自动化测试具备主题自适应、多语言 `CustomLocale`、非受控状态 GC 与动效 0-FPS 合规的自定义桌面组件。

## Capabilities

### New Capabilities
- `layered-workspace-crates`: 五层物理拆分的 Cargo Workspace 包架构（`antd-tokens`、`antd-primitives`、`antd-widgets`、`antd-desktop`、`antd-pro-kit`），强制执行单向无环依赖边界与跨层主题/国际化契约。
- `facade-feature-gating`: `antd-rune` 门面包的模块化 Cargo Feature 裁剪矩阵，支持轻量客户端仅编译所需组件域与图标集，同时保持默认导入路径稳定。
- `extension-authoring-contract`: 面向外部业务包与第三方组件作者的公开原语、自定义 Token 及自定义 `CustomLocale` 多语言扩展契约、黑盒集成验收测试与开发文档。

### Modified Capabilities

## Impact

- **Cargo Workspace (`Cargo.toml` 及 `crates/*`)**：
  - `Cargo.toml` `members` 扩展为 `crates/antd-tokens`、`crates/antd-primitives`、`crates/antd-widgets`、`crates/antd-desktop`、`crates/antd-pro-kit`、`crates/antd-rune` 以及 `examples/antd-gallery`、`examples/antd-pro`。
  - 所有新建 Crate 继承 `[workspace.lints.rust]`（`unsafe_code = "forbid"`, `unused_must_use = "deny"`）及单文件 `< 800` 行约束。
- **示例与测试 (`examples/antd-gallery`, `examples/antd-pro`, CI/本地校验命令)**：
  - 验证默认特性集与最小特性集（`--no-default-features` 组合）均可零警告编译通过，且中英文 i18n 语言切换跨所有子包无缝联动。
- **文档 (`docs/CUSTOM_WIDGET_GUIDE.md`, `README.md`, `README.zh-CN.md`, `AGENTS.md`)**：
  - 同步更新多包架构图、Feature 裁剪说明及自定义组件（含 Token 派生与 i18n 语言包注册）实战指南。