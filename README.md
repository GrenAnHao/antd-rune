<p align="center"><a href="docs/assets/poster.png"><img src="docs/assets/poster.png" alt="Ant Design Rune Hero Poster" width="100%" /></a></p>

<h1 align="center">Ant Design Rune (<code>antd-rune</code>)</h1>

<p align="center">
  <strong>Native WGPU-rendered Ant Design v6 component suite built on <a href="https://github.com/anomalyco/rune">Rune</a> (All 71 Components · Zero DOM / 100% Safe Rust)</strong><br />
  <sub>Full 3-Tier Design Tokens, Official Vector Icons, High-Refresh GPU Motion &amp; Interactive Parity</sub>
</p>

<p align="center"><strong>English</strong> · <a href="README.zh-CN.md">简体中文</a></p>

<p align="center"><a href="#-key-features"><img src="https://img.shields.io/badge/Ant%20Design-v6.7.3%20Parity-1677FF?style=flat-square" alt="Ant Design v6.7.3 Parity" /></a> <a href="Cargo.toml"><img src="https://img.shields.io/badge/Rust-2024%20Edition-DEA584?style=flat-square&logo=rust&logoColor=white" alt="Rust 2024" /></a> <a href="Cargo.toml"><img src="https://img.shields.io/badge/Safety-100%25%20Safe%20Rust-52C41A?style=flat-square" alt="100% Safe Rust" /></a> <a href="#-live-app-previews"><img src="https://img.shields.io/badge/GPU-DX12%20%7C%20Metal%20%7C%20Vulkan-13C2C2?style=flat-square" alt="WGPU Backends" /></a> <a href="#-all-71-components-showcase"><img src="https://img.shields.io/badge/Components-71%20%2F%2071-722ED1?style=flat-square" alt="71 Components" /></a> <a href="Cargo.toml"><img src="https://img.shields.io/badge/License-MIT-F5222D?style=flat-square" alt="MIT License" /></a></p>

<p align="center">
  <a href="#-key-features">Key Features</a> ·
  <a href="#-live-app-previews">Live Previews</a> ·
  <a href="#-all-71-components-showcase">71 Components</a> ·
  <a href="#-design-tokens-and-linear-srgb-pipeline">Design Tokens</a> ·
  <a href="#-workspace-architecture">Architecture</a> ·
  <a href="#-quick-start-and-snapshots">Quick Start</a>
</p>

---

## ✨ Key Features

| Dimension | Implementation Details |
| --- | --- |
| **1:1 Official Spec & Icons** | Complete Ant Design v6 3-tier Design Token system (`SeedToken` → `MapToken` → `AliasToken` + `ResolvedComponentTokens`), verified against `@ant-design/colors` and official `1024×1024` SVG paths with zero approximated hand-drawn vectors. |
| **Zero-DOM Native GPU Rendering** | Built directly on the [`anomalyco/rune`](https://github.com/anomalyco/rune) WGPU pipeline (DX12 / Metal / Vulkan) with workspace-wide `#![forbid(unsafe_code)]`, `unused_must_use = "deny"`, 0 FPS on idle demand-redraw, and GPU-driven transforms/dirty rects. |
| **Genuine Interaction & Responsive Layout** | Keyboard-only focus rings (`.keyboard_focus_only()`), 1:1 zero-drift pointer drag (`Splitter` / `Slider` / `ColorPicker`), diffused `Button` / `Switch` wave ripples, two-way smooth `Anchor` scroll, and automatic `Drawer` navigation below `768px`. |
| **Automated Web vs Rune Parity** | Includes [`tools/parity`](tools/parity/pyproject.toml) for Playwright vs Rune visual/structural checks, [`tools/dev_watch.ps1`](tools/dev_watch.ps1) for side-by-side hot reload, and [`tools/capture_readme_snaps.py`](tools/capture_readme_snaps.py) for headless DX12 snapshot generation. |

---

## 🖼️ Live App Previews

All previews below are rendered directly on Windows DX12 via headless `--snap` (not Web screenshots):

<table>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/showcase/overview-light.png">
        <img src="docs/assets/showcase/overview-light.png" alt="Component Overview - Light Mode" width="100%" />
      </a><br />
      <strong>Component Overview · Light Theme</strong><br />
      <sub>71 custom vector miniature cards, 1:1 top navigation bar, and instant search filtering (<code>antd-gallery --scene overview</code>)</sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/showcase/overview-dark.png">
        <img src="docs/assets/showcase/overview-dark.png" alt="Component Overview - Dark Mode" width="100%" />
      </a><br />
      <strong>Component Overview · Dark Theme</strong><br />
      <sub>Algorithmic dark palette steps and automatic semantic surface derivation (<code>antd-gallery --scene dark</code>)</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/showcase/spec-introduce.png">
        <img src="docs/assets/showcase/spec-introduce.png" alt="Design Specs & Live Token Playground" width="100%" />
      </a><br />
      <strong>Design Specs &amp; Live Token Playground</strong><br />
      <sub>5 Design Spec sections + interactive primary color, border radius, and size lab (<code>antd-gallery --scene spec</code>)</sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/showcase/overview-mobile.png">
        <img src="docs/assets/showcase/overview-mobile.png" alt="Responsive Mobile View 480x820" width="100%" />
      </a><br />
      <strong>Responsive Mobile Layout (480×820)</strong><br />
      <sub>Collapses side navigation into a Drawer below 768px with adaptive card grid reflow</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/showcase/pro-dashboard.png">
        <img src="docs/assets/showcase/pro-dashboard.png" alt="Ant Design Pro Dashboard" width="100%" />
      </a><br />
      <strong>Ant Design Pro · Monitoring Dashboard</strong><br />
      <sub>Collapsible <code>#001529</code> dark sider, KPI statistic cards, timeline, and calendar (<code>antd-pro --scene dashboard</code>)</sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/showcase/pro-table.png">
        <img src="docs/assets/showcase/pro-table.png" alt="Ant Design Pro Work Orders Table" width="100%" />
      </a><br />
      <strong>Ant Design Pro · Work Orders Table</strong><br />
      <sub>Column sorting, row selection, status tags, Popconfirm, and Drawer/Modal integration (<code>antd-pro --scene table</code>)</sub>
    </td>
  </tr>
</table>

---

## 🧩 All 71 Components Showcase

Full coverage across all **7** Ant Design v6 categories and **71** components (click a category below to jump, or click any card image to view full resolution):

| Category | Count | Components |
| --- | :---: | --- |
| [**General**](#general-4) | 4 | `Button`, `FloatButton`, `Icon`, `Typography` |
| [**Layout**](#layout-7) | 7 | `Divider`, `Flex`, `Grid`, `Layout`, `Masonry`, `Space`, `Splitter` |
| [**Navigation**](#navigation-7) | 7 | `Anchor`, `Breadcrumb`, `Dropdown`, `Menu`, `Pagination`, `Steps`, `Tabs` |
| [**Data Entry**](#data-entry-18) | 18 | `AutoComplete`, `Cascader`, `Checkbox`, `ColorPicker`, `DatePicker`, `Form`, `Input`, `InputNumber`, `Mentions`, `Radio`, `Rate`, `Select`, `Slider`, `Switch`, `TimePicker`, `Transfer`, `TreeSelect`, `Upload` |
| [**Data Display**](#data-display-21) | 21 | `Avatar`, `Badge`, `Calendar`, `Card`, `Carousel`, `Collapse`, `Descriptions`, `Empty`, `Image`, `List`, `Listy`, `Popover`, `QRCode`, `Segmented`, `Statistic`, `Table`, `Tag`, `Timeline`, `Tooltip`, `Tour`, `Tree` |
| [**Feedback**](#feedback-11) | 11 | `Alert`, `Drawer`, `Message`, `Modal`, `Notification`, `Popconfirm`, `Progress`, `Result`, `Skeleton`, `Spin`, `Watermark` |
| [**Other**](#other-3) | 3 | `Affix`, `App`, `ConfigProvider` |

### General (4)

<table>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/button.png">
        <img src="docs/assets/components/button.png" alt="Button" width="100%" />
      </a><br />
      <strong>Button</strong> · <code>ButtonGroup</code><br />
      <sub>Trigger immediate actions with solid, outlined, dashed, filled, text, link, and gradient variants plus wave ripples.</sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/float-button.png">
        <img src="docs/assets/components/float-button.png" alt="FloatButton" width="100%" />
      </a><br />
      <strong>FloatButton</strong> · <code>FloatButtonGroup</code><br />
      <sub>Floating global quick-action buttons pinned to the corner of the viewport.</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/icon.png">
        <img src="docs/assets/components/icon.png" alt="Icon" width="100%" />
      </a><br />
      <strong>Icon</strong> · <code>AntIcon</code><br />
      <sub>Semantic vector icons synced from official Ant Design SVG paths and rasterized directly on the GPU.</sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/typography.png">
        <img src="docs/assets/components/typography.png" alt="Typography" width="100%" />
      </a><br />
      <strong>Typography</strong> · <code>Title · Text · Paragraph · Link</code><br />
      <sub>Basic text writing including headings, paragraphs, code/mark formatting, and copyable text.</sub>
    </td>
  </tr>
</table>

### Layout (7)

<table>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/divider.png">
        <img src="docs/assets/components/divider.png" alt="Divider" width="100%" />
      </a><br />
      <strong>Divider</strong><br />
      <sub>A divider line separating different content sections horizontally or vertically.</sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/flex.png">
        <img src="docs/assets/components/flex.png" alt="Flex" width="100%" />
      </a><br />
      <strong>Flex</strong><br />
      <sub>Flexible box layout container for aligning and distributing child elements.</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/grid.png">
        <img src="docs/assets/components/grid.png" alt="Grid" width="100%" />
      </a><br />
      <strong>Grid</strong> · <code>Row · Col</code><br />
      <sub>24-column responsive grid system built with Row and Col.</sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/layout.png">
        <img src="docs/assets/components/layout.png" alt="Layout" width="100%" />
      </a><br />
      <strong>Layout</strong> · <code>Header · Sider · Content · Footer</code><br />
      <sub>Handling the overall page structure with Header, Sider, Content, and Footer.</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/masonry.png">
        <img src="docs/assets/components/masonry.png" alt="Masonry" width="100%" />
      </a><br />
      <strong>Masonry</strong><br />
      <sub>Multi-column masonry layout that balances cards of uneven heights into the shortest column.</sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/space.png">
        <img src="docs/assets/components/space.png" alt="Space" width="100%" />
      </a><br />
      <strong>Space</strong> · <code>SpaceCompact</code><br />
      <sub>Set consistent spacing between components, including Space.Compact joined controls.</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/splitter.png">
        <img src="docs/assets/components/splitter.png" alt="Splitter" width="100%" />
      </a><br />
      <strong>Splitter</strong><br />
      <sub>Split workspace panes horizontally or vertically with 1:1 zero-drift drag resizing and collapsibles.</sub>
    </td>
    <td width="50%"></td>
  </tr>
</table>

### Navigation (7)

<table>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/anchor.png">
        <img src="docs/assets/components/anchor.png" alt="Anchor" width="100%" />
      </a><br />
      <strong>Anchor</strong><br />
      <sub>Hyperlinks to scroll smoothly to specific page sections with two-way scroll spy synchronization.</sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/breadcrumb.png">
        <img src="docs/assets/components/breadcrumb.png" alt="Breadcrumb" width="100%" />
      </a><br />
      <strong>Breadcrumb</strong><br />
      <sub>Displays the current location within a system hierarchy and allows navigating back up.</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/dropdown.png">
        <img src="docs/assets/components/dropdown.png" alt="Dropdown" width="100%" />
      </a><br />
      <strong>Dropdown</strong> · <code>DropdownButton</code><br />
      <sub>A popup command list supporting hover and click triggers, submenus, and DropdownButton.</sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/menu.png">
        <img src="docs/assets/components/menu.png" alt="Menu" width="100%" />
      </a><br />
      <strong>Menu</strong><br />
      <sub>Versatile inline, vertical, horizontal, and collapsed navigation menu with light/dark themes.</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/pagination.png">
        <img src="docs/assets/components/pagination.png" alt="Pagination" width="100%" />
      </a><br />
      <strong>Pagination</strong><br />
      <sub>Split long lists across pages with page size selector and quick jumper support.</sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/steps.png">
        <img src="docs/assets/components/steps.png" alt="Steps" width="100%" />
      </a><br />
      <strong>Steps</strong><br />
      <sub>Navigation bar that guides users step by step through a multi-stage workflow.</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/tabs.png">
        <img src="docs/assets/components/tabs.png" alt="Tabs" width="100%" />
      </a><br />
      <strong>Tabs</strong><br />
      <sub>Line and card tab views with animated active ink bar and closable/editable tabs.</sub>
    </td>
    <td width="50%"></td>
  </tr>
</table>

### Data Entry (18)

<table>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/auto-complete.png">
        <img src="docs/assets/components/auto-complete.png" alt="AutoComplete" width="100%" />
      </a><br />
      <strong>AutoComplete</strong><br />
      <sub>Autocomplete suggestions dropdown attached directly to text input.</sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/cascader.png">
        <img src="docs/assets/components/cascader.png" alt="Cascader" width="100%" />
      </a><br />
      <strong>Cascader</strong><br />
      <sub>Cascade selection box for drilling down multi-level hierarchical datasets.</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/checkbox.png">
        <img src="docs/assets/components/checkbox.png" alt="Checkbox" width="100%" />
      </a><br />
      <strong>Checkbox</strong> · <code>CheckboxGroup</code><br />
      <sub>Multi-selection control supporting indeterminate states and CheckboxGroup layouts.</sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/color-picker.png">
        <img src="docs/assets/components/color-picker.png" alt="ColorPicker" width="100%" />
      </a><br />
      <strong>ColorPicker</strong><br />
      <sub>HSV saturation/value palette, hue/alpha sliders, preset swatches, and hex input.</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/date-picker.png">
        <img src="docs/assets/components/date-picker.png" alt="DatePicker" width="100%" />
      </a><br />
      <strong>DatePicker</strong> · <code>RangePicker</code><br />
      <sub>Select or input single dates and date ranges via anchored calendar popups.</sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/form.png">
        <img src="docs/assets/components/form.png" alt="Form" width="100%" />
      </a><br />
      <strong>Form</strong> · <code>FormItem</code><br />
      <sub>High-performance form layout supporting horizontal/vertical/inline modes, required marks, and validation feedback.</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/input.png">
        <img src="docs/assets/components/input.png" alt="Input" width="100%" />
      </a><br />
      <strong>Input</strong> · <code>SearchInput · PasswordInput · TextArea · OtpInput</code><br />
      <sub>Fundamental text entry controls including Search, Password toggle, TextArea, allow-clear, and OTP boxes.</sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/input-number.png">
        <img src="docs/assets/components/input-number.png" alt="InputNumber" width="100%" />
      </a><br />
      <strong>InputNumber</strong><br />
      <sub>Enter numeric values within bounds using mouse steppers or keyboard input.</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/mentions.png">
        <img src="docs/assets/components/mentions.png" alt="Mentions" width="100%" />
      </a><br />
      <strong>Mentions</strong><br />
      <sub>Mention people or tags inline with an @-triggered suggestion popup.</sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/radio.png">
        <img src="docs/assets/components/radio.png" alt="Radio" width="100%" />
      </a><br />
      <strong>Radio</strong> · <code>RadioGroup · RadioButton</code><br />
      <sub>Select a single state from multiple options, including Radio.Button groups.</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/rate.png">
        <img src="docs/assets/components/rate.png" alt="Rate" width="100%" />
      </a><br />
      <strong>Rate</strong><br />
      <sub>Star rating component with hover preview and full/half-star (<code>allow_half</code>) selection.</sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/select.png">
        <img src="docs/assets/components/select.png" alt="Select" width="100%" />
      </a><br />
      <strong>Select</strong><br />
      <sub>Dropdown selector supporting single select, multiple tags, search filtering, and allow-clear.</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/slider.png">
        <img src="docs/assets/components/slider.png" alt="Slider" width="100%" />
      </a><br />
      <strong>Slider</strong><br />
      <sub>Drag-based slider input for single values and dual-handle ranges.</sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/switch.png">
        <img src="docs/assets/components/switch.png" alt="Switch" width="100%" />
      </a><br />
      <strong>Switch</strong><br />
      <sub>Toggle between two states with smooth handle animation and wave feedback.</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/time-picker.png">
        <img src="docs/assets/components/time-picker.png" alt="TimePicker" width="100%" />
      </a><br />
      <strong>TimePicker</strong><br />
      <sub>Three-column hour, minute, and second selector panel for entering time values.</sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/transfer.png">
        <img src="docs/assets/components/transfer.png" alt="Transfer" width="100%" />
      </a><br />
      <strong>Transfer</strong><br />
      <sub>Double-column shuttle box for moving items between source and target lists.</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/tree-select.png">
        <img src="docs/assets/components/tree-select.png" alt="TreeSelect" width="100%" />
      </a><br />
      <strong>TreeSelect</strong><br />
      <sub>Tree-structured dropdown selection control.</sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/upload.png">
        <img src="docs/assets/components/upload.png" alt="Upload" width="100%" />
      </a><br />
      <strong>Upload</strong><br />
      <sub>File selection and drag-and-drop (Dragger) upload interface with file list statuses.</sub>
    </td>
  </tr>
</table>

### Data Display (21)

<table>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/avatar.png">
        <img src="docs/assets/components/avatar.png" alt="Avatar" width="100%" />
      </a><br />
      <strong>Avatar</strong> · <code>AvatarGroup</code><br />
      <sub>Represent users or objects with characters, icons, shapes, and stacked AvatarGroup.</sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/badge.png">
        <img src="docs/assets/components/badge.png" alt="Badge" width="100%" />
      </a><br />
      <strong>Badge</strong> · <code>BadgeRibbon</code><br />
      <sub>Small numerical badges, status dots, and corner ribbons (Badge.Ribbon).</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/calendar.png">
        <img src="docs/assets/components/calendar.png" alt="Calendar" width="100%" />
      </a><br />
      <strong>Calendar</strong><br />
      <sub>Container for displaying and selecting dates in a full or card calendar grid.</sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/card.png">
        <img src="docs/assets/components/card.png" alt="Card" width="100%" />
      </a><br />
      <strong>Card</strong> · <code>CardMeta</code><br />
      <sub>Flexible content container with header, extras, actions, loading skeleton, and CardMeta.</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/carousel.png">
        <img src="docs/assets/components/carousel.png" alt="Carousel" width="100%" />
      </a><br />
      <strong>Carousel</strong><br />
      <sub>Slideshow carousel with smooth horizontal transitions and dot navigation.</sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/collapse.png">
        <img src="docs/assets/components/collapse.png" alt="Collapse" width="100%" />
      </a><br />
      <strong>Collapse</strong><br />
      <sub>Expandable and collapsible accordion panels for grouping dense content.</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/descriptions.png">
        <img src="docs/assets/components/descriptions.png" alt="Descriptions" width="100%" />
      </a><br />
      <strong>Descriptions</strong><br />
      <sub>Display multiple read-only label-value fields in structured bordered or plain grids.</sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/empty.png">
        <img src="docs/assets/components/empty.png" alt="Empty" width="100%" />
      </a><br />
      <strong>Empty</strong><br />
      <sub>Vector empty-state placeholder illustration with customizable descriptions and actions.</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/image.png">
        <img src="docs/assets/components/image.png" alt="Image" width="100%" />
      </a><br />
      <strong>Image</strong> · <code>AntImage</code><br />
      <sub>Previewable image frame with lightbox modal, zoom, and rotation controls (AntImage).</sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/list.png">
        <img src="docs/assets/components/list.png" alt="List" width="100%" />
      </a><br />
      <strong>List</strong><br />
      <sub>General list container displaying titles, avatars, descriptions, and item actions.</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/listy.png">
        <img src="docs/assets/components/listy.png" alt="Listy" width="100%" />
      </a><br />
      <strong>Listy</strong><br />
      <sub>High-performance GPU virtual-scrolling list built on Rune <code>virtual_rows</code>.</sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/popover.png">
        <img src="docs/assets/components/popover.png" alt="Popover" width="100%" />
      </a><br />
      <strong>Popover</strong><br />
      <sub>Floating card anchored to a trigger element on click or hover.</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/qrcode.png">
        <img src="docs/assets/components/qrcode.png" alt="QRCode" width="100%" />
      </a><br />
      <strong>QRCode</strong> · <code>QrCode</code><br />
      <sub>Pure Rust ISO/IEC 18004 QR encoder rendered cleanly onto a vector canvas.</sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/segmented.png">
        <img src="docs/assets/components/segmented.png" alt="Segmented" width="100%" />
      </a><br />
      <strong>Segmented</strong><br />
      <sub>Segmented pill switcher for toggling between mutually exclusive options.</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/statistic.png">
        <img src="docs/assets/components/statistic.png" alt="Statistic" width="100%" />
      </a><br />
      <strong>Statistic</strong> · <code>Countdown</code><br />
      <sub>Display KPI metrics, prefixes/suffixes, and live Countdown timers.</sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/table.png">
        <img src="docs/assets/components/table.png" alt="Table" width="100%" />
      </a><br />
      <strong>Table</strong><br />
      <sub>Structured data table with sorting, row selection checkboxes, custom cell rendering, and pagination.</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/tag.png">
        <img src="docs/assets/components/tag.png" alt="Tag" width="100%" />
      </a><br />
      <strong>Tag</strong> · <code>CheckableTag</code><br />
      <sub>Compact tags for categorizing and markup, with 13 presets, semantic statuses, and CheckableTag.</sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/timeline.png">
        <img src="docs/assets/components/timeline.png" alt="Timeline" width="100%" />
      </a><br />
      <strong>Timeline</strong><br />
      <sub>Vertical timeline displaying chronological events, custom dots, and labels.</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/tooltip.png">
        <img src="docs/assets/components/tooltip.png" alt="Tooltip" width="100%" />
      </a><br />
      <strong>Tooltip</strong><br />
      <sub>Lightweight text popup tip anchored dynamically around the target control.</sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/tour.png">
        <img src="docs/assets/components/tour.png" alt="Tour" width="100%" />
      </a><br />
      <strong>Tour</strong><br />
      <sub>Guided step-by-step product spotlight popup for onboarding users.</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/tree.png">
        <img src="docs/assets/components/tree.png" alt="Tree" width="100%" />
      </a><br />
      <strong>Tree</strong><br />
      <sub>Hierarchical tree view with expand/collapse chevrons and tri-state cascading checkboxes.</sub>
    </td>
    <td width="50%"></td>
  </tr>
</table>

### Feedback (11)

<table>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/alert.png">
        <img src="docs/assets/components/alert.png" alt="Alert" width="100%" />
      </a><br />
      <strong>Alert</strong><br />
      <sub>Alert banners for displaying info, success, warning, and error notices inline.</sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/drawer.png">
        <img src="docs/assets/components/drawer.png" alt="Drawer" width="100%" />
      </a><br />
      <strong>Drawer</strong><br />
      <sub>Slide-over overlay panel anchored to screen edges with backdrop scrim.</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/message.png">
        <img src="docs/assets/components/message.png" alt="Message" width="100%" />
      </a><br />
      <strong>Message</strong> · <code>MessageState</code><br />
      <sub>Global lightweight toast feedback messages centered at the top of the viewport.</sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/modal.png">
        <img src="docs/assets/components/modal.png" alt="Modal" width="100%" />
      </a><br />
      <strong>Modal</strong><br />
      <sub>Modal dialog mounted in <code>OverlayLayer::modals</code> with focus trapping and focus return.</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/notification.png">
        <img src="docs/assets/components/notification.png" alt="Notification" width="100%" />
      </a><br />
      <strong>Notification</strong> · <code>NotificationState</code><br />
      <sub>Rich global notification cards stacked cleanly in screen corners.</sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/popconfirm.png">
        <img src="docs/assets/components/popconfirm.png" alt="Popconfirm" width="100%" />
      </a><br />
      <strong>Popconfirm</strong><br />
      <sub>Compact confirmation bubble anchored to the trigger action before destructive changes.</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/progress.png">
        <img src="docs/assets/components/progress.png" alt="Progress" width="100%" />
      </a><br />
      <strong>Progress</strong><br />
      <sub>Display operation progress in Line, Circle, Dashboard, and Steps modes.</sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/result.png">
        <img src="docs/assets/components/result.png" alt="Result" width="100%" />
      </a><br />
      <strong>Result</strong> · <code>ResultView</code><br />
      <sub>Present outcomes for Success, Info, Warning, Error, 403, 404, and 500 states.</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/skeleton.png">
        <img src="docs/assets/components/skeleton.png" alt="Skeleton" width="100%" />
      </a><br />
      <strong>Skeleton</strong><br />
      <sub>Placeholder shimmer skeleton frames while asynchronous content loads.</sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/spin.png">
        <img src="docs/assets/components/spin.png" alt="Spin" width="100%" />
      </a><br />
      <strong>Spin</strong><br />
      <sub>Classic 4-dot Ant Design spinner and nested container loading overlay.</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/watermark.png">
        <img src="docs/assets/components/watermark.png" alt="Watermark" width="100%" />
      </a><br />
      <strong>Watermark</strong><br />
      <sub>Tiled text/image protection watermark layer over any container.</sub>
    </td>
    <td width="50%"></td>
  </tr>
</table>

### Other (3)

<table>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/affix.png">
        <img src="docs/assets/components/affix.png" alt="Affix" width="100%" />
      </a><br />
      <strong>Affix</strong><br />
      <sub>Pin navigation bars or action toolbars inside the visible viewport on scroll.</sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/app.png">
        <img src="docs/assets/components/app.png" alt="App" width="100%" />
      </a><br />
      <strong>App</strong> · <code>AntApp · OverlayLayer · BorderBeam</code><br />
      <sub>Root surface container providing theme background, 4-tier OverlayLayer compositing, and BorderBeam.</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/config-provider.png">
        <img src="docs/assets/components/config-provider.png" alt="ConfigProvider" width="100%" />
      </a><br />
      <strong>ConfigProvider</strong><br />
      <sub>Uniform global configuration for Seed tokens, algorithms, density, and component theming.</sub>
    </td>
    <td width="50%"></td>
  </tr>
</table>

---

## 🎨 Design Tokens and Linear-sRGB Pipeline

1. **Seed Tokens (`SeedToken`)**: `color_primary` (`#1677FF`), `color_success` (`#52C41A`), `color_warning` (`#FAAD14`), `color_error` (`#FF4D4F`), `color_info`, `font_size` (`14.0`), `border_radius` (`6.0`), `control_height` (`32.0`), `size_unit`, and `size_step`.
2. **IEC 61966-2-1 Color & HSV Derivation (`@ant-design/colors`)**: `hex(0xRRGGBB)` and `rgba(r, g, b, a)` convert into WGPU `Rgba8UnormSrgb` linear space via a 256-entry `const fn` LUT; `generate_palette` computes exact 10-step light/dark ramps (`#E6F4FF` .. `#001D66`) in sRGB/HSV space matching CSS output.
3. **Composable Algorithms (`ThemeAlgorithm`)**: freely combine `Default`, `Dark`, and `Compact` via `ConfigProvider`.

```rust
use std::rc::Rc;
use antd_rune::prelude::*;

let theme = ConfigProvider::new()
    .primary(PresetColor::Blue.seed())
    .dark(false)
    .density(DensityProfile::Standard)
    .border_radius(6.0)
    .component_size(ComponentSize::Middle)
    .resolve();

let ui = UiCtx::new(theme, AntLocale::en_us(), store.clone(), Rc::new(NoopHost));
let body = Button::new("Primary Action")
    .primary()
    .on_press(|st: &mut AppState| st.clicked += 1)
    .build(&ui);

AntApp::new(body).build(&ui)
```

---

## 📦 Workspace Architecture

`antd-rune` is structured as a strictly acyclic 6-crate Cargo workspace DAG (plus 2 desktop example applications) with workspace-enforced `#![forbid(unsafe_code)]`, `unused_must_use = "deny"`, and `< 800` lines per `.rs` file:

```text
antd-tokens       (color math, 3-tier tokens, DensityProfile, CustomToken, AntLocale, CustomLocale)
     │
     ▼
antd-primitives   (UiCtx, OverlayCollector, WidgetStore, DesktopHost, AntApp, core icons, primitives/*, testing/*)
     │
     ├───────────────────┐
     ▼                   ▼
antd-widgets       antd-desktop         (71 standard components + full-icons; 6 desktop-native suites + DesktopLocale)
     │                   │
     └─────────┬─────────┘
               ▼
          antd-pro-kit                  (SchemaForm, ProToolbar, CrudToolbar, ProLocale)
               │
               ▼
           antd-rune                    (modular feature-gated umbrella facade)
```

| Path | Role |
| --- | --- |
| [`crates/antd-tokens`](crates/antd-tokens/src/lib.rs) | Pure-Rust linear-sRGB color pipeline, 3-tier Design Tokens, `DensityProfile`, `CustomToken`, `AntLocale`, and `CustomLocale` |
| [`crates/antd-primitives`](crates/antd-primitives/src/lib.rs) | `UiCtx`, 4-tier `OverlayCollector`, frame-GC `WidgetStore`, pure-Rust `DesktopHost`, `AntApp`, core UI icons, `primitives/*`, and optional `testing` (`RuneTestHarness`) |
| [`crates/antd-widgets`](crates/antd-widgets/src/lib.rs) | All 71 standard Ant Design v6 components across 7 feature-gated categories + official `1024×1024` SVG icon catalog |
| [`crates/antd-desktop`](crates/antd-desktop/src/lib.rs) | Desktop-first productivity suites (`TitleBar`/`WindowFrame`, `ContextMenu`, `ShortcutRegistry`, `CommandPalette`, `FilePicker`, `VirtualDataGrid`, `SplitWorkspace`/`DockPanel`) and `DesktopLocale` |
| [`crates/antd-pro-kit`](crates/antd-pro-kit/src/lib.rs) | Enterprise composite builders (`SchemaForm`, `ProToolbar`, `CrudToolbar`) and `ProLocale` |
| [`crates/antd-rune`](crates/antd-rune/src/lib.rs) | Umbrella facade re-exporting enabled workspace layers at crate root and via `antd_rune::prelude::*` |
| [`examples/antd-gallery`](examples/antd-gallery/src/lib.rs) | Interactive gallery & docs site — `Design` (5 spec pages + Token Playground), `Overview` (71 custom miniature cards + search), Desktop Suite docs, and live `CodeBox` + `API` + `Design Token` pages |
| [`examples/antd-pro`](examples/antd-pro/src/lib.rs) | Enterprise console demo — `#001529` dark sider, KPI dashboard, `CrudToolbar` + `SchemaForm` work-orders CRUD, 20k `VirtualDataGrid` + `ProToolbar` + `ContextMenu`, `CommandPalette`, and 3-step release wizard |
| [`docs/CUSTOM_WIDGET_GUIDE.md`](docs/CUSTOM_WIDGET_GUIDE.md) | Extension authoring guide for building custom widgets on `antd-tokens` + `antd-primitives` with `CustomToken`, `CustomLocale`, and `RuneTestHarness` |
| [`docs/REACT_TO_ANTD_RUNE.md`](docs/REACT_TO_ANTD_RUNE.md) | Migration guide from React `antd` JSX to `antd-rune` Rust builders |
| [`tools/capture_readme_snaps.py`](tools/capture_readme_snaps.py) | Python script to batch-render and optimize the 6 showcase previews and 71 component DX12 snapshots |
| [`tools/dev_watch.ps1`](tools/dev_watch.ps1) | Hot-reload watcher across `crates/*/src` and `examples/antd-gallery/src` for side-by-side comparison against official React demos |
| [`tools/parity`](tools/parity/pyproject.toml) | Automated React Web (`Playwright`) vs `antd-rune` pixel and geometry parity gate (see [coverage.md](tools/parity/coverage.md)) |

### Feature Matrix (`antd-rune`)

By default `antd-rune` enables `default = ["widgets-full", "desktop", "full-icons"]`. Lightweight desktop clients can set `default-features = false` and opt into only the layers they use (with zero unused-import warnings):

| Feature | Enables | Notes |
| --- | --- | --- |
| `widgets-full` | `general`, `layout`, `navigation`, `data-entry`, `data-display`, `feedback`, `other` | All 71 standard components from `antd-widgets` |
| `general`, `layout`, `navigation`, `data-entry`, `data-display`, `feedback`, `other`, `tree-transfer` | Granular `antd-widgets` category subsets | Automatically pulls required internal category deps (e.g. `data-entry` enables `general`, `feedback`) |
| `desktop` | `antd-desktop` | Desktop-native suites without requiring `antd-widgets` or `antd-pro-kit` |
| `pro` | `antd-pro-kit` + `desktop` + core widget domains | `SchemaForm`, `ProToolbar`, `CrudToolbar`, `ProLocale` |
| `full-icons` | Full 700+ Ant Design icon catalog (`antd-widgets/full-icons`) | Omit to keep only the lightweight built-in core icon statics |
| `native-host` | `antd-primitives/native-host` (+ `antd-widgets/native-host` when active) | Opt-in native OS dialog/clipboard adapter flag |
| `testing` | `antd-primitives/testing` (and enabled upper-crate test hooks) | Exposes `RuneTestHarness`, `HeadlessHost`, `run_matrix`, and `ScriptBuilder` |

### Custom Widgets & Headless Testing (`antd-primitives/testing`)

External crates can build fully themed, bilingual (`en-US` / `zh-CN`), keyboard-accessible desktop widgets depending **only** on `antd-tokens` and `antd-primitives` (without pulling in `antd-widgets`, `antd-desktop`, or `antd-rune`), and verify them deterministically with `RuneTestHarness` (`features = ["testing"]`):

- Multi-frame interaction drivers (`press_hold_release`, `drag_and_cancel_with_escape`, `hover_bridge`) and contract assertions (`assert_no_duplicate_keys`, `assert_no_sticky_mouse_focus`, `assert_focus_returned`, `assert_motion_curve_and_zero_fps_idle`, `assert_store_gc_clean`).
- 8-way `run_matrix` (`Light/Dark × Standard/IdeDense × en-US/zh-CN`) and BOM-free `ScriptBuilder` (`--script` / `--strip` DX12 filmstrip debugging).
- See [`docs/CUSTOM_WIDGET_GUIDE.md`](docs/CUSTOM_WIDGET_GUIDE.md) and the black-box contract suite [`crates/antd-primitives/tests/custom_widget_contract.rs`](crates/antd-primitives/tests/custom_widget_contract.rs).

---

## 🚀 Quick Start and Snapshots

```powershell
# 1. Launch the interactive 71-component gallery & documentation app
cargo run -p antd-gallery

# 2. Launch the Ant Design Pro enterprise dashboard demo (with ProToolbar, CrudToolbar & SchemaForm)
cargo run -p antd-pro

# 3. Verify modular facade feature subsets (0 warnings) & run all workspace tests
cargo check -p antd-rune --no-default-features
cargo check -p antd-rune --no-default-features --features desktop
cargo check -p antd-rune --no-default-features --features general,data-entry
cargo test --workspace
cargo test --workspace --doc
cargo test -p antd-primitives --features testing --test custom_widget_contract

# 4. Re-render and optimize all 6 showcase + 71 component DX12 snapshots
cargo build --profile test-quick -p antd-gallery --features dev-knobs
cargo build --profile test-quick -p antd-pro
uv run --project tools/parity python tools/capture_readme_snaps.py

# 5. Start single-component hot reload side-by-side & run official parity checks
./tools/dev_watch.ps1 -Component menu -OfficialDemo menu/horizontal -Knobs
uv run --project tools/parity parity check
```

---

## 📄 License and Acknowledgments

- Released under the [MIT License](Cargo.toml).
- Design language, token system, and component patterns are inspired by [`ant-design/ant-design`](https://github.com/ant-design/ant-design); native WGPU rendering and interaction runtime are powered by [`anomalyco/rune`](https://github.com/anomalyco/rune).
