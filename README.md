# `antd-rune`

Native GPU-rendered **Ant Design v6.7.0** component library built directly on [`anomalyco/rune`](https://github.com/anomalyco/rune).

`antd-rune` implements Ant Design's complete 3-tier Design Token architecture (`SeedToken` -> `MapToken` -> `AliasToken` + `ResolvedComponentTokens`), hardware-accurate IEC 61966-2-1 linear-sRGB color conversion, Light / Dark / Compact theme algorithms, built-in vector icon catalog (`AntIcon`), and all **71** Ant Design component families without `rune-kit` or web/DOM overhead (`#![forbid(unsafe_code)]`).

---

## Workspace Crates

| Crate | Purpose |
| --- | --- |
| [`crates/antd-rune`](crates/antd-rune/src/lib.rs) | Core Ant Design v6 token engine + all 7 categories of GPU components & vector icons |
| [`examples/antd-gallery`](examples/antd-gallery/src/lib.rs) | **1:1 Official Ant Design v6.7.0 Documentation & Component Overview Site** — `设计` (5 specification pages + live Token Playground), `组件总览` (71 schematic miniature cards + live underlined search), and dedicated interactive `CodeBox` + `API` + `Design Token` doc pages for all **71** components |
| [`examples/antd-pro`](examples/antd-pro/src/lib.rs) | **Ant Design Pro Enterprise Console** — collapsible `#001529` dark Sider, KPI Dashboard, CRUD Work Orders `Table` (`sel-all`, row `Popconfirm`, `Modal` validation, `Drawer` inspection), 3-Step Release Wizard |
| [`docs/REACT_TO_ANTD_RUNE.md`](docs/REACT_TO_ANTD_RUNE.md) | React `antd` JSX -> `antd-rune` Rust migration guide |

---

## Design Token & Linear-sRGB Pipeline

1. **Seed Tokens (`SeedToken`)**: `color_primary` (`#1677FF`), `color_success` (`#52C41A`), `color_warning` (`#FAAD14`), `color_error` (`#FF4D4F`), `color_info`, `font_size` (`14.0`), `border_radius` (`6.0`), `control_height` (`32.0`), `size_unit`, `size_step`.
2. **Exact Linear-sRGB & HSV Palette Generation (`@ant-design/colors`)**: `hex(0xRRGGBB)` and `rgba(r, g, b, a)` decode sRGB via a 256-entry IEC 61966-2-1 `const fn` LUT for WGPU `Rgba8UnormSrgb` surfaces, while `generate_palette` derives exact 10-step light and dark ramps (`#E6F4FF`..`#001D66`).
3. **Composable Algorithms (`ThemeAlgorithm`)**: Combine `Default`, `Dark`, and `Compact` freely in `ConfigProvider`.

```rust
use antd_rune::prelude::*;

let theme = ConfigProvider::new()
    .primary(PresetColor::Blue.seed())
    .dark(false)
    .compact(false)
    .border_radius(6.0)
    .component_size(ComponentSize::Middle)
    .resolve();
```

---

## Component Coverage (All 71 Ant Design v6 Components across 7 Categories)

| Category | Count | Components |
| --- | --- | --- |
| **通用 General** | 4 | `Button` (+`ButtonGroup`), `FloatButton` (+`FloatButtonGroup`), `Icon` (`AntIcon`), `Typography` (`Title`, `Text`, `Paragraph`, `Link`) |
| **布局 Layout** | 7 | `Divider`, `Flex`, `Grid` (`Row`, `Col`), `Layout` (`Header`, `Sider`, `Content`, `Footer`), `Masonry` (`v6.0`), `Space` (+`SpaceCompact`), `Splitter` |
| **导航 Navigation** | 7 | `Anchor`, `Breadcrumb`, `Dropdown` (+`DropdownButton`), `Menu`, `Pagination`, `Steps`, `Tabs` |
| **数据录入 Data Entry** | 18 | `AutoComplete`, `Cascader`, `Checkbox` (+`CheckboxGroup`), `ColorPicker`, `DatePicker` (+`RangePicker`), `Form` (+`FormItem`), `Input` (+`SearchInput`, `PasswordInput`, `TextArea`, `OtpInput`), `InputNumber`, `Mentions`, `Radio` (+`RadioGroup`), `Rate`, `Select`, `Slider`, `Switch`, `TimePicker`, `Transfer`, `TreeSelect`, `Upload` |
| **数据展示 Data Display** | 21 | `Avatar` (+`AvatarGroup`), `Badge` (+`BadgeRibbon`), `Calendar`, `Card` (+`CardMeta`), `Carousel`, `Collapse`, `Descriptions`, `Empty`, `Image` (`AntImage`), `List`, `Listy` (`v6.0` virtualized), `Popover`, `QRCode` (`QrCode`), `Segmented`, `Statistic` (+`Countdown`), `Table`, `Tag` (+`CheckableTag`), `Timeline`, `Tooltip`, `Tour`, `Tree` |
| **反馈 Feedback** | 11 | `Alert`, `Drawer`, `Message` (`MessageState`), `Modal`, `Notification` (`NotificationState`), `Popconfirm`, `Progress`, `Result` (`ResultView`), `Skeleton`, `Spin`, `Watermark` |
| **其他 Other** | 3 | `Affix`, `App` (`AntApp` + `OverlayLayer` + `BorderBeam`), `ConfigProvider` |

---

## Quick Start & Headless Snapshot Commands

```powershell
# Launch the 1:1 Official Ant Design v6.7.0 Documentation & Component Overview Site
cargo run -p antd-gallery

# Launch the Ant Design Pro Enterprise Console
cargo run -p antd-pro

# Run all unit and headless accessibility/interaction tests (including all 71 doc pages)
cargo test --workspace

# Render headless DX12/WGPU PNG snapshots via Rune's built-in --scene / --snap CLI
cargo run -p antd-gallery -- --scene overview --snap overview-light.png
cargo run -p antd-gallery -- --scene button --snap button-docs.png
cargo run -p antd-gallery -- --scene spec --snap spec-introduce.png
cargo run -p antd-gallery -- --scene dark --snap overview-dark.png
cargo run -p antd-pro -- --scene dashboard --snap pro-dashboard.png
cargo run -p antd-pro -- --scene table --snap pro-table.png
```
