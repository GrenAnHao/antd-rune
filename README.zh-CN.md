<p align="center"><a href="docs/assets/poster.png"><img src="docs/assets/poster.png" alt="Ant Design Rune Hero Poster" width="100%" /></a></p>

<h1 align="center">Ant Design Rune (<code>antd-rune</code>)</h1>

<p align="center">
  <strong>基于 <a href="https://github.com/anomalyco/rune">Rune</a> 原生 GPU 引擎构建的 Ant Design v6 组件库（71 个全量组件 · 零 DOM / 100% Safe Rust）</strong><br />
  <sub>Native WGPU-rendered Ant Design v6 Component Suite in Pure Safe Rust — Full 3-Tier Design Tokens, Vector Icons &amp; Interactive Parity</sub>
</p>

<p align="center"><a href="README.md">English</a> · <strong>简体中文</strong></p>

<p align="center"><a href="#-核心特性"><img src="https://img.shields.io/badge/Ant%20Design-v6.7.3%20Parity-1677FF?style=flat-square" alt="Ant Design v6.7.3 Parity" /></a> <a href="Cargo.toml"><img src="https://img.shields.io/badge/Rust-2024%20Edition-DEA584?style=flat-square&logo=rust&logoColor=white" alt="Rust 2024" /></a> <a href="Cargo.toml"><img src="https://img.shields.io/badge/Safety-100%25%20Safe%20Rust-52C41A?style=flat-square" alt="100% Safe Rust" /></a> <a href="#-应用与主题实机预览"><img src="https://img.shields.io/badge/GPU-DX12%20%7C%20Metal%20%7C%20Vulkan-13C2C2?style=flat-square" alt="WGPU Backends" /></a> <a href="#-71-个组件全览快照"><img src="https://img.shields.io/badge/Components-71%20%2F%2071-722ED1?style=flat-square" alt="71 Components" /></a> <a href="Cargo.toml"><img src="https://img.shields.io/badge/License-MIT-F5222D?style=flat-square" alt="MIT License" /></a></p>

<p align="center">
  <a href="#-核心特性">核心特性</a> ·
  <a href="#-应用与主题实机预览">应用预览</a> ·
  <a href="#-71-个组件全览快照">71 个组件快照</a> ·
  <a href="#-design-token-与-linear-srgb-管线">Design Token</a> ·
  <a href="#-工作区架构">工作区架构</a> ·
  <a href="#-快速开始热开发与快照生成">快速开始</a>
</p>

---

## ✨ 核心特性

| 维度 | 实现细节 |
| --- | --- |
| **1:1 官方设计规范与图标** | 完整复刻 Ant Design v6 三层 Design Token（`SeedToken` → `MapToken` → `AliasToken` + `ResolvedComponentTokens`），严格校验 `@ant-design/colors` 与官方 `1024×1024` SVG 矢量图标，无近似手绘路径。 |
| **零 DOM 原生 GPU 渲染** | 直接构建于 [`anomalyco/rune`](https://github.com/anomalyco/rune) WGPU 渲染管线（DX12 / Metal / Vulkan），全工作区启用 `#![forbid(unsafe_code)]` 与 `unused_must_use = "deny"`，静止按需 0 FPS，高频动画直连 GPU 旋转与局部脏矩形。 |
| **真实交互与响应式体验** | 仅键盘触发焦点环（`.keyboard_focus_only()`）、`1:1` 拖拽零漂移（`Splitter` / `Slider` / `ColorPicker`）、`Button` / `Switch` 弥散波纹、`Anchor` 双向绑定平滑滚动、`< 768px` 自动收起为 `Drawer` 侧栏。 |
| **Web vs Rune 自动化对拍** | 内置 [`tools/parity`](tools/parity/pyproject.toml) 自动化 Playwright vs Rune 对比流水线、[`tools/dev_watch.ps1`](tools/dev_watch.ps1) 热重载并排对照与 [`tools/capture_readme_snaps.py`](tools/capture_readme_snaps.py) 全量无头快照脚本。 |

---

## 🖼️ 应用与主题实机预览

以下画面均由 Windows DX12 后端通过 `--snap` 无头实机渲染生成（非 Web 截图）：

<table>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/showcase/overview-light.png">
        <img src="docs/assets/showcase/overview-light.png" alt="组件总览 · Light 模式" width="100%" />
      </a><br />
      <strong>组件总览 · 浅色主题 (Light)</strong><br />
      <sub>71 个自定义矢量微缩卡片、1:1 官方顶栏与即时搜索过滤（<code>antd-gallery --scene overview</code>）</sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/showcase/overview-dark.png">
        <img src="docs/assets/showcase/overview-dark.png" alt="组件总览 · Dark 模式" width="100%" />
      </a><br />
      <strong>组件总览 · 深色主题 (Dark)</strong><br />
      <sub>暗色色板梯度与语义表面自动派生（<code>antd-gallery --scene dark</code>）</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/showcase/spec-introduce.png">
        <img src="docs/assets/showcase/spec-introduce.png" alt="设计规范与 Token Playground" width="100%" />
      </a><br />
      <strong>设计规范 &amp; 实时 Token Playground</strong><br />
      <sub>5 个设计规范页签 + 主色/圆角/尺寸实时派生实验室（<code>antd-gallery --scene spec</code>）</sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/showcase/overview-mobile.png">
        <img src="docs/assets/showcase/overview-mobile.png" alt="响应式窄屏视图 480x820" width="100%" />
      </a><br />
      <strong>响应式窄屏重构 (480×820)</strong><br />
      <sub>低于 768px 自动切换移动导航抽屉与自适应卡片网格</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/showcase/pro-dashboard.png">
        <img src="docs/assets/showcase/pro-dashboard.png" alt="Ant Design Pro Dashboard" width="100%" />
      </a><br />
      <strong>Ant Design Pro · 监控概览台</strong><br />
      <sub>深色 <code>#001529</code> 可折叠侧栏、KPI 统计卡片、时间轴与日历（<code>antd-pro --scene dashboard</code>）</sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/showcase/pro-table.png">
        <img src="docs/assets/showcase/pro-table.png" alt="Ant Design Pro Work Orders Table" width="100%" />
      </a><br />
      <strong>Ant Design Pro · 工单管理表格</strong><br />
      <sub>排序、全选/反选、状态标签、Popconfirm 与 Drawer/Modal 联动（<code>antd-pro --scene table</code>）</sub>
    </td>
  </tr>
</table>

---

## 🧩 71 个组件全览快照

全量覆盖 Ant Design v6 全部 **7** 大分类、**71** 个组件（点击下方分类可快速跳转，点击任意卡片图片可查看大图）：

| 分类 | 数量 | 包含组件 |
| --- | :---: | --- |
| [**通用 General**](#通用-general-4) | 4 | `Button`, `FloatButton`, `Icon`, `Typography` |
| [**布局 Layout**](#布局-layout-7) | 7 | `Divider`, `Flex`, `Grid`, `Layout`, `Masonry`, `Space`, `Splitter` |
| [**导航 Navigation**](#导航-navigation-7) | 7 | `Anchor`, `Breadcrumb`, `Dropdown`, `Menu`, `Pagination`, `Steps`, `Tabs` |
| [**数据录入 Data Entry**](#数据录入-data-entry-18) | 18 | `AutoComplete`, `Cascader`, `Checkbox`, `ColorPicker`, `DatePicker`, `Form`, `Input`, `InputNumber`, `Mentions`, `Radio`, `Rate`, `Select`, `Slider`, `Switch`, `TimePicker`, `Transfer`, `TreeSelect`, `Upload` |
| [**数据展示 Data Display**](#数据展示-data-display-21) | 21 | `Avatar`, `Badge`, `Calendar`, `Card`, `Carousel`, `Collapse`, `Descriptions`, `Empty`, `Image`, `List`, `Listy`, `Popover`, `QRCode`, `Segmented`, `Statistic`, `Table`, `Tag`, `Timeline`, `Tooltip`, `Tour`, `Tree` |
| [**反馈 Feedback**](#反馈-feedback-11) | 11 | `Alert`, `Drawer`, `Message`, `Modal`, `Notification`, `Popconfirm`, `Progress`, `Result`, `Skeleton`, `Spin`, `Watermark` |
| [**其他 Other**](#其他-other-3) | 3 | `Affix`, `App`, `ConfigProvider` |

### 通用 General (4)

<table>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/button.png">
        <img src="docs/assets/components/button.png" alt="Button 按钮" width="100%" />
      </a><br />
      <strong>Button 按钮</strong> · <code>ButtonGroup</code><br />
      <sub>按钮用于开始一个即时操作。</sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/float-button.png">
        <img src="docs/assets/components/float-button.png" alt="FloatButton 悬浮按钮" width="100%" />
      </a><br />
      <strong>FloatButton 悬浮按钮</strong> · <code>FloatButtonGroup</code><br />
      <sub>悬浮于页面右下角的全局快捷操作按钮。</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/icon.png">
        <img src="docs/assets/components/icon.png" alt="Icon 图标" width="100%" />
      </a><br />
      <strong>Icon 图标</strong> · <code>AntIcon</code><br />
      <sub>语义化的矢量图形，零系统字体依赖由 GPU 直接光栅化。</sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/typography.png">
        <img src="docs/assets/components/typography.png" alt="Typography 排版" width="100%" />
      </a><br />
      <strong>Typography 排版</strong> · <code>Title · Text · Paragraph · Link</code><br />
      <sub>文本的基本格式，包含标题、正文、段落、代码标记与可复制文本。</sub>
    </td>
  </tr>
</table>

### 布局 Layout (7)

<table>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/divider.png">
        <img src="docs/assets/components/divider.png" alt="Divider 分割线" width="100%" />
      </a><br />
      <strong>Divider 分割线</strong><br />
      <sub>区隔内容的分割线。</sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/flex.png">
        <img src="docs/assets/components/flex.png" alt="Flex 弹性布局" width="100%" />
      </a><br />
      <strong>Flex 弹性布局</strong><br />
      <sub>用于对齐与分布子元素的弹性盒布局容器。</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/grid.png">
        <img src="docs/assets/components/grid.png" alt="Grid 栅格" width="100%" />
      </a><br />
      <strong>Grid 栅格</strong> · <code>Row · Col</code><br />
      <sub>24 栅格系统（Row / Col）。</sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/layout.png">
        <img src="docs/assets/components/layout.png" alt="Layout 布局" width="100%" />
      </a><br />
      <strong>Layout 布局</strong> · <code>Header · Sider · Content · Footer</code><br />
      <sub>协助进行页面级整体布局（Header / Sider / Content / Footer）。</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/masonry.png">
        <img src="docs/assets/components/masonry.png" alt="Masonry 瀑布流" width="100%" />
      </a><br />
      <strong>Masonry 瀑布流</strong><br />
      <sub>用于展示高度不均的多列卡片瀑布流布局。</sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/space.png">
        <img src="docs/assets/components/space.png" alt="Space 间距" width="100%" />
      </a><br />
      <strong>Space 间距</strong> · <code>SpaceCompact</code><br />
      <sub>设置组件之间的间距，支持 Space.Compact 紧凑组合模式。</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/splitter.png">
        <img src="docs/assets/components/splitter.png" alt="Splitter 分隔面板" width="100%" />
      </a><br />
      <strong>Splitter 分隔面板</strong><br />
      <sub>自由切分并拖拽调整尺寸的工作区面板。</sub>
    </td>
    <td width="50%"></td>
  </tr>
</table>

### 导航 Navigation (7)

<table>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/anchor.png">
        <img src="docs/assets/components/anchor.png" alt="Anchor 锚点" width="100%" />
      </a><br />
      <strong>Anchor 锚点</strong><br />
      <sub>用于跳转到页面指定位置的目录导航。</sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/breadcrumb.png">
        <img src="docs/assets/components/breadcrumb.png" alt="Breadcrumb 面包屑" width="100%" />
      </a><br />
      <strong>Breadcrumb 面包屑</strong><br />
      <sub>显示当前页面在系统层级结构中的位置，并能向上返回。</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/dropdown.png">
        <img src="docs/assets/components/dropdown.png" alt="Dropdown 下拉菜单" width="100%" />
      </a><br />
      <strong>Dropdown 下拉菜单</strong> · <code>DropdownButton</code><br />
      <sub>向下弹出的命令菜单列表，包含 DropdownButton 分体按钮。</sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/menu.png">
        <img src="docs/assets/components/menu.png" alt="Menu 导航菜单" width="100%" />
      </a><br />
      <strong>Menu 导航菜单</strong><br />
      <sub>为页面和功能提供导航的菜单列表。</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/pagination.png">
        <img src="docs/assets/components/pagination.png" alt="Pagination 分页" width="100%" />
      </a><br />
      <strong>Pagination 分页</strong><br />
      <sub>采用分页的形式分隔长列表，每次只加载一个页面。</sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/steps.png">
        <img src="docs/assets/components/steps.png" alt="Steps 步骤条" width="100%" />
      </a><br />
      <strong>Steps 步骤条</strong><br />
      <sub>引导用户按照流程完成任务的导航条。</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/tabs.png">
        <img src="docs/assets/components/tabs.png" alt="Tabs 标签页" width="100%" />
      </a><br />
      <strong>Tabs 标签页</strong><br />
      <sub>选项卡切换组件。</sub>
    </td>
    <td width="50%"></td>
  </tr>
</table>

### 数据录入 Data Entry (18)

<table>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/auto-complete.png">
        <img src="docs/assets/components/auto-complete.png" alt="AutoComplete 自动完成" width="100%" />
      </a><br />
      <strong>AutoComplete 自动完成</strong><br />
      <sub>输入框自动完成功能。</sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/cascader.png">
        <img src="docs/assets/components/cascader.png" alt="Cascader 级联选择" width="100%" />
      </a><br />
      <strong>Cascader 级联选择</strong><br />
      <sub>级联选择框，逐级钻取树形分类集合。</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/checkbox.png">
        <img src="docs/assets/components/checkbox.png" alt="Checkbox 多选框" width="100%" />
      </a><br />
      <strong>Checkbox 多选框</strong> · <code>CheckboxGroup</code><br />
      <sub>收集用户的多项选择，支持半选（indeterminate）与 CheckboxGroup。</sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/color-picker.png">
        <img src="docs/assets/components/color-picker.png" alt="ColorPicker 颜色选择器" width="100%" />
      </a><br />
      <strong>ColorPicker 颜色选择器</strong><br />
      <sub>用于选择和预览品牌与主题颜色的控件。</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/date-picker.png">
        <img src="docs/assets/components/date-picker.png" alt="DatePicker 日期选择框" width="100%" />
      </a><br />
      <strong>DatePicker 日期选择框</strong> · <code>RangePicker</code><br />
      <sub>输入或选择日期/日期范围（DatePicker &amp; RangePicker）的控件。</sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/form.png">
        <img src="docs/assets/components/form.png" alt="Form 表单" width="100%" />
      </a><br />
      <strong>Form 表单</strong> · <code>FormItem</code><br />
      <sub>高性能表单控件，自带布局切换、必填星号与无障碍实时校验提示。</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/input.png">
        <img src="docs/assets/components/input.png" alt="Input 输入框" width="100%" />
      </a><br />
      <strong>Input 输入框</strong> · <code>SearchInput · PasswordInput · TextArea · OtpInput</code><br />
      <sub>通过鼠标或键盘输入内容，是最基础的表单域包装（含 Search / Password / TextArea / OTP）。</sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/input-number.png">
        <img src="docs/assets/components/input-number.png" alt="InputNumber 数字输入框" width="100%" />
      </a><br />
      <strong>InputNumber 数字输入框</strong><br />
      <sub>通过鼠标步进按钮或键盘直接输入标准数值。</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/mentions.png">
        <img src="docs/assets/components/mentions.png" alt="Mentions 提及" width="100%" />
      </a><br />
      <strong>Mentions 提及</strong><br />
      <sub>用于在输入中提及某人或某事（@ 触发候选浮层）。</sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/radio.png">
        <img src="docs/assets/components/radio.png" alt="Radio 单选框" width="100%" />
      </a><br />
      <strong>Radio 单选框</strong> · <code>RadioGroup · RadioButton</code><br />
      <sub>用于在多个备选项中选中单个状态（含 Radio.Button 按钮式单选组合）。</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/rate.png">
        <img src="docs/assets/components/rate.png" alt="Rate 评分" width="100%" />
      </a><br />
      <strong>Rate 评分</strong><br />
      <sub>评分组件，支持整星与半星（allow_half）精确点击评分。</sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/select.png">
        <img src="docs/assets/components/select.png" alt="Select 选择器" width="100%" />
      </a><br />
      <strong>Select 选择器</strong><br />
      <sub>下拉选择器，支持单选、多选标签（Multiple）、搜索过滤与一键清除。</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/slider.png">
        <img src="docs/assets/components/slider.png" alt="Slider 滑动输入条" width="100%" />
      </a><br />
      <strong>Slider 滑动输入条</strong><br />
      <sub>滑动型输入器，展示当前值和可选范围。</sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/switch.png">
        <img src="docs/assets/components/switch.png" alt="Switch 开关" width="100%" />
      </a><br />
      <strong>Switch 开关</strong><br />
      <sub>使用开关切换两种状态。</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/time-picker.png">
        <img src="docs/assets/components/time-picker.png" alt="TimePicker 时间选择框" width="100%" />
      </a><br />
      <strong>TimePicker 时间选择框</strong><br />
      <sub>当用户需要输入一个时间（时 / 分 / 秒）时点击弹出三列选择面板。</sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/transfer.png">
        <img src="docs/assets/components/transfer.png" alt="Transfer 穿梭框" width="100%" />
      </a><br />
      <strong>Transfer 穿梭框</strong><br />
      <sub>双栏穿梭选择框。</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/tree-select.png">
        <img src="docs/assets/components/tree-select.png" alt="TreeSelect 树选择" width="100%" />
      </a><br />
      <strong>TreeSelect 树选择</strong><br />
      <sub>树型下拉选择控件。</sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/upload.png">
        <img src="docs/assets/components/upload.png" alt="Upload 上传" width="100%" />
      </a><br />
      <strong>Upload 上传</strong><br />
      <sub>文件选择上传和拖拽上传（Dragger）控件。</sub>
    </td>
  </tr>
</table>

### 数据展示 Data Display (21)

<table>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/avatar.png">
        <img src="docs/assets/components/avatar.png" alt="Avatar 头像" width="100%" />
      </a><br />
      <strong>Avatar 头像</strong> · <code>AvatarGroup</code><br />
      <sub>用来代表用户或事物，支持字符、图标及 AvatarGroup 叠放组合。</sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/badge.png">
        <img src="docs/assets/components/badge.png" alt="Badge 徽标数" width="100%" />
      </a><br />
      <strong>Badge 徽标数</strong> · <code>BadgeRibbon</code><br />
      <sub>图标右上角的圆形徽标数字、状态点或卡片缎带（Badge.Ribbon）。</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/calendar.png">
        <img src="docs/assets/components/calendar.png" alt="Calendar 日历" width="100%" />
      </a><br />
      <strong>Calendar 日历</strong><br />
      <sub>按照日历形式展示数据的容器。</sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/card.png">
        <img src="docs/assets/components/card.png" alt="Card 卡片" width="100%" />
      </a><br />
      <strong>Card 卡片</strong> · <code>CardMeta</code><br />
      <sub>通用卡片容器，支持标题栏、操作区、骨架加载与 CardMeta。</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/carousel.png">
        <img src="docs/assets/components/carousel.png" alt="Carousel 走马灯" width="100%" />
      </a><br />
      <strong>Carousel 走马灯</strong><br />
      <sub>旋转木马，一组轮播的区域。</sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/collapse.png">
        <img src="docs/assets/components/collapse.png" alt="Collapse 折叠面板" width="100%" />
      </a><br />
      <strong>Collapse 折叠面板</strong><br />
      <sub>可以折叠/展开的内容区域。</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/descriptions.png">
        <img src="docs/assets/components/descriptions.png" alt="Descriptions 描述列表" width="100%" />
      </a><br />
      <strong>Descriptions 描述列表</strong><br />
      <sub>成组展示多个只读字段。</sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/empty.png">
        <img src="docs/assets/components/empty.png" alt="Empty 空状态" width="100%" />
      </a><br />
      <strong>Empty 空状态</strong><br />
      <sub>空状态时的展示占位图。</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/image.png">
        <img src="docs/assets/components/image.png" alt="Image 图片" width="100%" />
      </a><br />
      <strong>Image 图片</strong> · <code>AntImage</code><br />
      <sub>可预览与缩放的图片展示组件（AntImage）。</sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/list.png">
        <img src="docs/assets/components/list.png" alt="List 列表" width="100%" />
      </a><br />
      <strong>List 列表</strong><br />
      <sub>通用列表，承载文字、列表项头像、描述与操作按钮。</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/listy.png">
        <img src="docs/assets/components/listy.png" alt="Listy 虚拟列表" width="100%" />
      </a><br />
      <strong>Listy 虚拟列表</strong><br />
      <sub>基于 Rune virtual_rows 的高性能 GPU 虚拟滚动长列表。</sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/popover.png">
        <img src="docs/assets/components/popover.png" alt="Popover 气泡卡片" width="100%" />
      </a><br />
      <strong>Popover 气泡卡片</strong><br />
      <sub>点击或触发元素，弹出气泡式的卡片浮层。</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/qrcode.png">
        <img src="docs/assets/components/qrcode.png" alt="QRCode 二维码" width="100%" />
      </a><br />
      <strong>QRCode 二维码</strong> · <code>QrCode</code><br />
      <sub>纯 Rust ISO/IEC 18004 编码并由矢量画布渲染的二维码组件。</sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/segmented.png">
        <img src="docs/assets/components/segmented.png" alt="Segmented 分段控制器" width="100%" />
      </a><br />
      <strong>Segmented 分段控制器</strong><br />
      <sub>分段控制器，用于展示多个选项并允许用户选择其中单个选项。</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/statistic.png">
        <img src="docs/assets/components/statistic.png" alt="Statistic 统计数值" width="100%" />
      </a><br />
      <strong>Statistic 统计数值</strong> · <code>Countdown</code><br />
      <sub>展示统计数值与倒计时（Countdown）。</sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/table.png">
        <img src="docs/assets/components/table.png" alt="Table 表格" width="100%" />
      </a><br />
      <strong>Table 表格</strong><br />
      <sub>展示行列数据，支持列排序、全选/单选复选框、自定义单元格渲染与分页。</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/tag.png">
        <img src="docs/assets/components/tag.png" alt="Tag 标签" width="100%" />
      </a><br />
      <strong>Tag 标签</strong> · <code>CheckableTag</code><br />
      <sub>进行标记和分类的小标签（含 13 种预设色彩、状态标签与 CheckableTag）。</sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/timeline.png">
        <img src="docs/assets/components/timeline.png" alt="Timeline 时间轴" width="100%" />
      </a><br />
      <strong>Timeline 时间轴</strong><br />
      <sub>垂直展示的时间流信息。</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/tooltip.png">
        <img src="docs/assets/components/tooltip.png" alt="Tooltip 文字提示" width="100%" />
      </a><br />
      <strong>Tooltip 文字提示</strong><br />
      <sub>简单的文字提示气泡框。</sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/tour.png">
        <img src="docs/assets/components/tour.png" alt="Tour 漫游式引导" width="100%" />
      </a><br />
      <strong>Tour 漫游式引导</strong><br />
      <sub>用于分步引导用户了解产品功能的气泡组件。</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/tree.png">
        <img src="docs/assets/components/tree.png" alt="Tree 树形控件" width="100%" />
      </a><br />
      <strong>Tree 树形控件</strong><br />
      <sub>多层次的结构列表，支持展开/收起与父子三态级联勾选。</sub>
    </td>
    <td width="50%"></td>
  </tr>
</table>

### 反馈 Feedback (11)

<table>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/alert.png">
        <img src="docs/assets/components/alert.png" alt="Alert 警告提示" width="100%" />
      </a><br />
      <strong>Alert 警告提示</strong><br />
      <sub>警告提示，展现需要关注的信息。</sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/drawer.png">
        <img src="docs/assets/components/drawer.png" alt="Drawer 抽屉" width="100%" />
      </a><br />
      <strong>Drawer 抽屉</strong><br />
      <sub>屏幕边缘滑出的浮层面板。</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/message.png">
        <img src="docs/assets/components/message.png" alt="Message 全局提示" width="100%" />
      </a><br />
      <strong>Message 全局提示</strong> · <code>MessageState</code><br />
      <sub>全局展示操作反馈信息（顶部居中轻量气泡）。</sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/modal.png">
        <img src="docs/assets/components/modal.png" alt="Modal 对话框" width="100%" />
      </a><br />
      <strong>Modal 对话框</strong><br />
      <sub>模态对话框，挂载于 OverlayLayer::modals 并支持焦点陷阱与焦点归还。</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/notification.png">
        <img src="docs/assets/components/notification.png" alt="Notification 通知提醒框" width="100%" />
      </a><br />
      <strong>Notification 通知提醒框</strong> · <code>NotificationState</code><br />
      <sub>全局展示通知提醒信息（右上角富卡片）。</sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/popconfirm.png">
        <img src="docs/assets/components/popconfirm.png" alt="Popconfirm 气泡确认框" width="100%" />
      </a><br />
      <strong>Popconfirm 气泡确认框</strong><br />
      <sub>点击元素，弹出气泡式的确认框。</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/progress.png">
        <img src="docs/assets/components/progress.png" alt="Progress 进度条" width="100%" />
      </a><br />
      <strong>Progress 进度条</strong><br />
      <sub>展示操作的当前进度（Line / Circle / Dashboard / Steps）。</sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/result.png">
        <img src="docs/assets/components/result.png" alt="Result 结果" width="100%" />
      </a><br />
      <strong>Result 结果</strong> · <code>ResultView</code><br />
      <sub>用于反馈一系列操作任务的处理结果（Success / Info / Warning / Error / 403 / 404 / 500）。</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/skeleton.png">
        <img src="docs/assets/components/skeleton.png" alt="Skeleton 骨架屏" width="100%" />
      </a><br />
      <strong>Skeleton 骨架屏</strong><br />
      <sub>在需要等待加载内容的位置提供一个占位图形组合。</sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/spin.png">
        <img src="docs/assets/components/spin.png" alt="Spin 加载中" width="100%" />
      </a><br />
      <strong>Spin 加载中</strong><br />
      <sub>用于页面和区块的加载中状态（经典四瓣圆点指示器）。</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/watermark.png">
        <img src="docs/assets/components/watermark.png" alt="Watermark 水印" width="100%" />
      </a><br />
      <strong>Watermark 水印</strong><br />
      <sub>给页面的某个区域加上平铺防截屏水印。</sub>
    </td>
    <td width="50%"></td>
  </tr>
</table>

### 其他 Other (3)

<table>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/affix.png">
        <img src="docs/assets/components/affix.png" alt="Affix 固钉" width="100%" />
      </a><br />
      <strong>Affix 固钉</strong><br />
      <sub>将页面元素钉在可视范围。</sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/app.png">
        <img src="docs/assets/components/app.png" alt="App 包裹组件" width="100%" />
      </a><br />
      <strong>App 包裹组件</strong> · <code>AntApp · OverlayLayer · BorderBeam</code><br />
      <sub>提供应用级根表面背景色与四层 OverlayLayer 浮层合成容器（AntApp + BorderBeam）。</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/config-provider.png">
        <img src="docs/assets/components/config-provider.png" alt="ConfigProvider 全局化配置" width="100%" />
      </a><br />
      <strong>ConfigProvider 全局化配置</strong><br />
      <sub>为组件提供统一的全局化设计与三层 Design Token 派生配置。</sub>
    </td>
    <td width="50%"></td>
  </tr>
</table>


---

## 🎨 Design Token 与 Linear-sRGB 管线

1. **Seed Tokens (`SeedToken`)**：`color_primary`（`#1677FF`）、`color_success`（`#52C41A`）、`color_warning`（`#FAAD14`）、`color_error`（`#FF4D4F`）、`color_info`、`font_size`（`14.0`）、`border_radius`（`6.0`）、`control_height`（`32.0`）、`size_unit`、`size_step`。
2. **IEC 61966-2-1 精确色彩与 HSV 派生（`@ant-design/colors`）**：`hex(0xRRGGBB)` 与 `rgba(r, g, b, a)` 通过 256 项 `const fn` LUT 转入 WGPU `Rgba8UnormSrgb` 线性空间；`generate_palette` 在 sRGB/HSV 空间完成与 CSS 完全一致的 10 阶明暗色板计算（`#E6F4FF` .. `#001D66`）。
3. **可组合算法（`ThemeAlgorithm`）**：在 `ConfigProvider` 中自由组合 `Default`、`Dark` 与 `Compact`。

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

let ui = UiCtx::new(theme, AntLocale::zh_cn(), store.clone(), Rc::new(NoopHost));
let body = Button::new("Primary Action")
    .primary()
    .on_press(|st: &mut AppState| st.clicked += 1)
    .build(&ui);

AntApp::new(body).build(&ui)
```

---

## 📦 工作区架构

`antd-rune` 采用严格单向无环（DAG）的 **6 包分层 Cargo Workspace**（外加 2 个桌面示例应用），全工作区统一开启 `#![forbid(unsafe_code)]`、`unused_must_use = "deny"` 与单文件 `< 800` 行约束：

```text
antd-tokens       (线性 sRGB 色彩、三层 Token、DensityProfile、CustomToken、AntLocale、CustomLocale)
     │
     ▼
antd-primitives   (UiCtx、四层 OverlayCollector、WidgetStore、DesktopHost、AntApp、核心图标、primitives/*、testing/*)
     │
     ├───────────────────┐
     ▼                   ▼
antd-widgets       antd-desktop         (71 个标准组件 + full-icons；6 大桌面原生套件 + DesktopLocale)
     │                   │
     └─────────┬─────────┘
               ▼
          antd-pro-kit                  (SchemaForm、ProToolbar、CrudToolbar、ProLocale)
               │
               ▼
           antd-rune                    (模块化 Cargo Feature 裁剪伞状门面包)
```

| 路径 | 职责说明 |
| --- | --- |
| [`crates/antd-tokens`](crates/antd-tokens/src/lib.rs) | 纯 Rust 线性 sRGB 色彩算法、三层 Design Token、`DensityProfile`、`CustomToken`、`AntLocale` 与 `CustomLocale` |
| [`crates/antd-primitives`](crates/antd-primitives/src/lib.rs) | `UiCtx`、四层 `OverlayCollector`、帧代 GC `WidgetStore`、纯 Rust `DesktopHost`、`AntApp`、核心系统图标、`primitives/*` 与可选 `testing` 套件（`RuneTestHarness`） |
| [`crates/antd-widgets`](crates/antd-widgets/src/lib.rs) | 7 大分类共 71 个标准 Ant Design v6 GPU 组件与官方 `1024×1024` SVG 矢量图标目录 |
| [`crates/antd-desktop`](crates/antd-desktop/src/lib.rs) | 原生桌面生产力套件（`TitleBar`/`WindowFrame`、`ContextMenu`、`ShortcutRegistry`、`CommandPalette`、`FilePicker`、`VirtualDataGrid`、`SplitWorkspace`/`DockPanel`）及 `DesktopLocale` |
| [`crates/antd-pro-kit`](crates/antd-pro-kit/src/lib.rs) | 企业级高阶复合组件（`SchemaForm`、`ProToolbar`、`CrudToolbar`）与 `ProLocale` 多语言包 |
| [`crates/antd-rune`](crates/antd-rune/src/lib.rs) | 顶层伞状门面包，在根模块与 `antd_rune::prelude::*` 按需重导出已启用的组件与原语层 |
| [`examples/antd-gallery`](examples/antd-gallery/src/lib.rs) | 文档与组件展示站点 — `设计`（5 篇设计规范 + Token Playground）、`组件总览`（71 个定制微缩预览 + 搜索）、桌面套件文档与交互式 `CodeBox` + `API` + `Design Token` 文档页 |
| [`examples/antd-pro`](examples/antd-pro/src/lib.rs) | 企业级控制台示例 — `#001529` 可折叠深色侧栏、KPI 看板、`CrudToolbar` + `SchemaForm` 工单 CRUD、2 万行 `VirtualDataGrid` + `ProToolbar` + `ContextMenu`、`CommandPalette` 与三步发布向导 |
| [`docs/CUSTOM_WIDGET_GUIDE.md`](docs/CUSTOM_WIDGET_GUIDE.md) | 自定义组件扩展开发指南：基于 `antd-tokens` + `antd-primitives` 实现 `CustomToken`、`CustomLocale` 与 `RuneTestHarness` 自动化测试 |
| [`docs/REACT_TO_ANTD_RUNE.md`](docs/REACT_TO_ANTD_RUNE.md) | React `antd` JSX → `antd-rune` Rust 迁移对照指南 |
| [`tools/capture_readme_snaps.py`](tools/capture_readme_snaps.py) | 自动化批量渲染并优化本 README 展示图与 71 个组件 DX12 快照的 Python 脚本 |
| [`tools/dev_watch.ps1`](tools/dev_watch.ps1) | 监听 `crates/*/src` 与 `examples/antd-gallery/src` 自动编译重启，配合官方 Demo 并排热调试 |
| [`tools/parity`](tools/parity/pyproject.toml) | 官方 React Web (`Playwright`) vs `antd-rune` 像素与几何结构自动化对比门禁（详见 [coverage.md](tools/parity/coverage.md)） |

### Cargo Feature 裁剪矩阵（`antd-rune`）

`antd-rune` 默认开启 `default = ["widgets-full", "desktop", "full-icons"]`。轻量级桌面客户端可配置 `default-features = false` 并仅勾选所需特性（所有合法特性子集均零警告编译）：

| Feature | 启用内容 | 说明 |
| --- | --- | --- |
| `widgets-full` | `general`, `layout`, `navigation`, `data-entry`, `data-display`, `feedback`, `other` | `antd-widgets` 全部 71 个标准组件 |
| `general`, `layout`, `navigation`, `data-entry`, `data-display`, `feedback`, `other`, `tree-transfer` | 细粒度标准组件分类子集 | 自动按需拉取必要内部依赖分类（如 `data-entry` 自动开启 `general`、`feedback`） |
| `desktop` | `antd-desktop` | 原生桌面专属套件，不拉取 `antd-widgets` 或 `antd-pro-kit` |
| `pro` | `antd-pro-kit` + `desktop` + 核心标准组件域 | `SchemaForm`、`ProToolbar`、`CrudToolbar`、`ProLocale` |
| `full-icons` | 700+ 全量官方图标目录（`antd-widgets/full-icons`） | 省略时仅保留内置核心 UI 图标静态定义 |
| `native-host` | `antd-primitives/native-host`（并向已启用的 `antd-widgets` 透传） | 可选原生系统对话框/剪贴板宿主适配开关 |
| `testing` | `antd-primitives/testing`（并透传至已启用的上层测试支持） | 公开 `RuneTestHarness`、`HeadlessHost`、`run_matrix` 与 `ScriptBuilder` |

### 自定义组件扩展与无头自动化测试（`antd-primitives/testing`）

第三方或业务扩展包可仅依赖 `antd-tokens` 与 `antd-primitives`（无需引入 `antd-widgets`、`antd-desktop` 或 `antd-rune`），即可构建完整支持 `CustomToken`、中英文 `CustomLocale` 联动、4 变体 `FieldChrome`、锚定 `PopupFrame` 与 `WidgetStore` 的自定义组件，并在 `[dev-dependencies]` 开启 `antd-primitives/testing` 使用 `RuneTestHarness`：

- 多帧指针交互驱动（`press_hold_release`、`drag_and_cancel_with_escape`、`hover_bridge`）与核心合规断言（`assert_no_duplicate_keys`、`assert_no_sticky_mouse_focus`、`assert_focus_returned`、`assert_motion_curve_and_zero_fps_idle`、`assert_store_gc_clean`）。
- 8 维矩阵巡检 `run_matrix`（`Light/Dark × Standard/IdeDense × en-US/zh-CN`）与无 BOM `ScriptBuilder`（配合 `--script` / `--strip` 导出 DX12 动效胶片条）。
- 详见 [`docs/CUSTOM_WIDGET_GUIDE.md`](docs/CUSTOM_WIDGET_GUIDE.md) 与黑盒契约测试 [`crates/antd-primitives/tests/custom_widget_contract.rs`](crates/antd-primitives/tests/custom_widget_contract.rs)。

---

## 🚀 快速开始、热开发与快照生成

```powershell
# 1. 启动文档与 71 组件展示站点
cargo run -p antd-gallery

# 2. 启动 Ant Design Pro 企业级控制台示例（集成 ProToolbar / CrudToolbar / SchemaForm）
cargo run -p antd-pro

# 3. 校验模块化 Feature 裁剪矩阵（0 警告）并运行工作区全量测试
cargo check -p antd-rune --no-default-features
cargo check -p antd-rune --no-default-features --features desktop
cargo check -p antd-rune --no-default-features --features general,data-entry
cargo test --workspace
cargo test --workspace --doc
cargo test -p antd-primitives --features testing --test custom_widget_contract

# 4. 一键重新渲染并优化 README 全部 6 张 Showcase + 71 张组件 DX12 快照
cargo build --profile test-quick -p antd-gallery --features dev-knobs
cargo build --profile test-quick -p antd-pro
uv run --project tools/parity python tools/capture_readme_snaps.py

# 5. 启动单组件热开发并排对照 & 运行官方一致性校验
./tools/dev_watch.ps1 -Component menu -OfficialDemo menu/horizontal -Knobs
uv run --project tools/parity parity check
```

---

## 📄 开源协议与致谢

- 基于 [MIT License](Cargo.toml) 开源。
- 设计语言、Token 体系与组件范式致敬 [`ant-design/ant-design`](https://github.com/ant-design/ant-design)；原生 WGPU 渲染与交互运行时由 [`anomalyco/rune`](https://github.com/anomalyco/rune) 强力驱动。
