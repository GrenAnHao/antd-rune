//! Canonical Ant Design v6.7.0 71-Component Catalog & Design Specification metadata.

/// Category grouping metadata (`通用`, `布局`, `导航`, `数据录入`, `数据展示`, `反馈`, `其他`).
#[derive(Clone, Copy, Debug)]
pub struct CategoryMeta {
    pub key: &'static str,
    pub zh: &'static str,
    pub en: &'static str,
    pub count: usize,
}

pub const CATEGORY_GROUPS: [CategoryMeta; 7] = [
    CategoryMeta { key: "general", zh: "通用", en: "General", count: 4 },
    CategoryMeta { key: "layout", zh: "布局", en: "Layout", count: 7 },
    CategoryMeta { key: "navigation", zh: "导航", en: "Navigation", count: 7 },
    CategoryMeta { key: "data-entry", zh: "数据录入", en: "Data Entry", count: 18 },
    CategoryMeta { key: "data-display", zh: "数据展示", en: "Data Display", count: 21 },
    CategoryMeta { key: "feedback", zh: "反馈", en: "Feedback", count: 11 },
    CategoryMeta { key: "other", zh: "其他", en: "Other", count: 3 },
];

/// Design specification sidebar pages (`设计` mode).
pub const SPEC_PAGES: [(&str, &str, &str); 5] = [
    ("introduce", "介绍", "Ant Design Rune 企业级设计体系"),
    ("values", "设计价值观", "确定性 · 意义感 · 生长性 · 自然"),
    ("colors", "全局样式 - 色彩", "10 级 HSV 动态调色板与中性色梯度"),
    ("typography", "字体与排版", "字阶与行高律动系统"),
    ("layout", "布局与栅格", "8px 空间模度与 24 栅格系统"),
];

/// Canonical metadata for each of the 71 Ant Design v6 components.
#[derive(Clone, Copy, Debug)]
pub struct ComponentMeta {
    pub slug: &'static str,
    pub en: &'static str,
    pub zh: &'static str,
    pub category: &'static str,
    pub version_tag: Option<&'static str>,
    pub summary: &'static str,
    pub when_to_use: &'static [&'static str],
    pub keywords: &'static str,
}

impl ComponentMeta {
    pub fn display_title(&self) -> String {
        format!("{} {}", self.en, self.zh)
    }

    pub fn matches_query(&self, q: &str) -> bool {
        let q = q.trim().to_ascii_lowercase();
        if q.is_empty() {
            return true;
        }
        self.slug.contains(&q)
            || self.en.to_ascii_lowercase().contains(&q)
            || self.zh.contains(&q)
            || self.keywords.to_ascii_lowercase().contains(&q)
    }
}

pub fn find_component(slug: &str) -> Option<&'static ComponentMeta> {
    if slug == "border-beam" {
        Some(&crate::catalog_more::BORDER_BEAM_META)
    } else {
        let canon = if slug == "qr-code" { "qrcode" } else { slug };
        ALL_COMPONENTS.iter().find(|c| c.slug == canon)
    }
}

/// Compile-time verified Part A (`36` components: General 4 + Layout 7 + Navigation 7 + Data Entry 18).
const PART_A: [ComponentMeta; 36] = [
    // ── 通用 General (4) ───────────────────────────────────────────────────────
    ComponentMeta {
        slug: "button",
        en: "Button",
        zh: "按钮",
        category: "general",
        version_tag: None,
        summary: "按钮用于开始一个即时操作。",
        when_to_use: &[
            "标记了一个（或封装一组）操作命令，响应用户点击行为，触发相应的业务逻辑。",
            "主按钮：用于主行动点，一个操作区域只能有一个主按钮。",
            "默认按钮：用于没有主次之分的一组行动点。",
            "虚线按钮：常用于添加操作；文本按钮与链接按钮用于次级或外链导航行动点。",
            "4 种状态属性与上面配合使用：危险（删除/修改权限）、幽灵（复杂背景）、禁用、加载中。",
        ],
        keywords: "button group solid outlined dashed filled text link primary danger ghost",
    },
    ComponentMeta {
        slug: "float-button",
        en: "FloatButton",
        zh: "悬浮按钮",
        category: "general",
        version_tag: None,
        summary: "悬浮于页面右下角的全局快捷操作按钮。",
        when_to_use: &[
            "需要在页面中提供全局性的快捷操作（如客服帮助、回到顶部、快捷文档入口）。",
            "希望按钮不随局部容器滚动而保持固定视觉锚点时使用。",
        ],
        keywords: "floatbutton backtop fab group floating",
    },
    ComponentMeta {
        slug: "icon",
        en: "Icon",
        zh: "图标",
        category: "general",
        version_tag: None,
        summary: "语义化的矢量图形，零系统字体依赖由 GPU 直接光栅化。",
        when_to_use: &[
            "需要清晰传达操作含义、状态提示或导航分类时使用。",
            "所有图标均直接复用官方 @ant-design/icons-svg 1024×1024 标准矢量路径，支持任意字号缩放、主题色染色与旋转动效。",
        ],
        keywords: "anticon svg vector glyph outlined filled",
    },
    ComponentMeta {
        slug: "typography",
        en: "Typography",
        zh: "排版",
        category: "general",
        version_tag: None,
        summary: "文本的基本格式，包含标题、正文、段落、代码标记与可复制文本。",
        when_to_use: &[
            "当需要展示标题、段落、列表内容时使用，如文章、博客、文档与后台详情页。",
            "当需要一列基于文本的基础操作时，如拷贝、键盘快捷键标识、高亮标记。",
        ],
        keywords: "title text paragraph link copyable code mark keyboard",
    },

    // ── 布局 Layout (7) ────────────────────────────────────────────────────────
    ComponentMeta {
        slug: "divider",
        en: "Divider",
        zh: "分割线",
        category: "layout",
        version_tag: None,
        summary: "区隔内容的分割线。",
        when_to_use: &[
            "对不同章节的文本段落进行分割。",
            "对行内文字/链接进行垂直分割，如表格的操作列。",
        ],
        keywords: "divider line horizontal vertical dashed orientation",
    },
    ComponentMeta {
        slug: "flex",
        en: "Flex",
        zh: "弹性布局",
        category: "layout",
        version_tag: None,
        summary: "用于对齐与分布子元素的弹性盒布局容器。",
        when_to_use: &[
            "需要设置元素之间的水平或垂直间距、主轴分布和交叉轴对齐方式时。",
            "适合单维度的工具栏、卡片头部与表单操作行排布。",
        ],
        keywords: "flex row column justify align gap wrap",
    },
    ComponentMeta {
        slug: "grid",
        en: "Grid",
        zh: "栅格",
        category: "layout",
        version_tag: None,
        summary: "24 栅格系统（Row / Col）。",
        when_to_use: &[
            "在业务信息区块中基于 24 等分比例构建严整的二维页面版式。",
            "通过 Row 的 gutter 与 Col 的 span 控制列宽与留白节奏。",
        ],
        keywords: "grid row col 24 span gutter",
    },
    ComponentMeta {
        slug: "layout",
        en: "Layout",
        zh: "布局",
        category: "layout",
        version_tag: None,
        summary: "协助进行页面级整体布局（Header / Sider / Content / Footer）。",
        when_to_use: &[
            "构建企业级中后台系统的顶部导航、侧边可折叠深浅色导航与主内容工作区。",
            "尺寸计算遵循黄金比例与 8px 空间模度。",
        ],
        keywords: "layout header sider content footer shell",
    },
    ComponentMeta {
        slug: "masonry",
        en: "Masonry",
        zh: "瀑布流",
        category: "layout",
        version_tag: None,
        summary: "用于展示高度不均的多列卡片瀑布流布局。",
        when_to_use: &[
            "Ant Design v6 新增组件：展示不等高卡片、图片画廊或指标看板，最大化利用垂直空间。",
            "自动按最短列均衡分配子项。",
        ],
        keywords: "masonry waterfall columns tiles v6",
    },
    ComponentMeta {
        slug: "space",
        en: "Space",
        zh: "间距",
        category: "layout",
        version_tag: None,
        summary: "设置组件之间的间距，支持 Space.Compact 紧凑组合模式。",
        when_to_use: &[
            "避免组件紧贴在一起，拉开统一的空间（Small / Middle / Large）。",
            "需要把多个按钮或输入框无缝拼接成紧凑控件组时使用 SpaceCompact。",
        ],
        keywords: "space compact gap split direction",
    },
    ComponentMeta {
        slug: "splitter",
        en: "Splitter",
        zh: "分隔面板",
        category: "layout",
        version_tag: None,
        summary: "自由切分并拖拽调整尺寸的工作区面板。",
        when_to_use: &[
            "需要水平或垂直切分工作区，并允许用户实时拖拽手柄调整两侧区域比例时。",
            "常见于代码编辑器、监控分屏与主从详情工作台。",
        ],
        keywords: "splitter resize pane drag divider",
    },

    // ── 导航 Navigation (7) ────────────────────────────────────────────────────
    ComponentMeta {
        slug: "anchor",
        en: "Anchor",
        zh: "锚点",
        category: "navigation",
        version_tag: None,
        summary: "用于跳转到页面指定位置的目录导航。",
        when_to_use: &[
            "需要展现当前页面上可供跳转的锚点链接，以及快速在各个章节之间切换。",
            "支持垂直大纲导航与水平顶部锚点条两种形态。",
        ],
        keywords: "anchor toc scroll outline link",
    },
    ComponentMeta {
        slug: "breadcrumb",
        en: "Breadcrumb",
        zh: "面包屑",
        category: "navigation",
        version_tag: None,
        summary: "显示当前页面在系统层级结构中的位置，并能向上返回。",
        when_to_use: &[
            "当系统拥有超过两级以上的层级结构时。",
            "需要告知用户『你在哪里』并支持一键返回上级层级时。",
        ],
        keywords: "breadcrumb path hierarchy route",
    },
    ComponentMeta {
        slug: "dropdown",
        en: "Dropdown",
        zh: "下拉菜单",
        category: "navigation",
        version_tag: None,
        summary: "向下弹出的命令菜单列表，包含 DropdownButton 分体按钮。",
        when_to_use: &[
            "当页面上的操作命令过多时，用此组件可以收纳操作元素。点击触发点弹出下拉菜单。",
            "主操作明确、次操作收纳时可使用 DropdownButton。",
        ],
        keywords: "dropdown menu button popup actions",
    },
    ComponentMeta {
        slug: "menu",
        en: "Menu",
        zh: "导航菜单",
        category: "navigation",
        version_tag: None,
        summary: "为页面和功能提供导航的菜单列表。",
        when_to_use: &[
            "导航菜单是一个网站的灵魂，用户依赖导航在各个页面中进行跳转。",
            "支持顶部水平导航（Horizontal）、内嵌侧边菜单（Inline）、分组标题、子菜单与深浅色主题。",
        ],
        keywords: "menu sidebar inline horizontal dark submenu group",
    },
    ComponentMeta {
        slug: "pagination",
        en: "Pagination",
        zh: "分页",
        category: "navigation",
        version_tag: None,
        summary: "采用分页的形式分隔长列表，每次只加载一个页面。",
        when_to_use: &[
            "当加载/渲染所有数据将花费很多时间或者压迫版面时。",
            "支持页码省略跳转（±5 页）、总数文案与简洁模式（Simple）。",
        ],
        keywords: "pagination pager page total simple",
    },
    ComponentMeta {
        slug: "steps",
        en: "Steps",
        zh: "步骤条",
        category: "navigation",
        version_tag: None,
        summary: "引导用户按照流程完成任务的导航条。",
        when_to_use: &[
            "当任务复杂或者存在先后关系时，将其分解成一系列步骤，从而简化任务。",
            "支持水平/垂直方向、点状步骤条（Dot）、导航型（Navigation）与错误状态。",
        ],
        keywords: "steps wizard workflow dot navigation process",
    },
    ComponentMeta {
        slug: "tabs",
        en: "Tabs",
        zh: "标签页",
        category: "navigation",
        version_tag: None,
        summary: "选项卡切换组件。",
        when_to_use: &[
            "提供平级的区域将大块内容进行收纳和展现，保持界面整洁。",
            "Ant Design 依次提供了三级选项卡：卡片式页签（Card / EditableCard）与线条式页签（Line）。",
        ],
        keywords: "tabs tabpane line card editablecard",
    },

    // ── 数据录入 Data Entry (18) ───────────────────────────────────────────────
    ComponentMeta {
        slug: "auto-complete",
        en: "AutoComplete",
        zh: "自动完成",
        category: "data-entry",
        version_tag: None,
        summary: "输入框自动完成功能。",
        when_to_use: &[
            "需要一个输入框而不是选择器，同时需要输入建议或辅助提示时。",
            "和 Select 的区别是 AutoComplete 是一个带提示的自由文本输入框。",
        ],
        keywords: "autocomplete suggest typeahead input",
    },
    ComponentMeta {
        slug: "cascader",
        en: "Cascader",
        zh: "级联选择",
        category: "data-entry",
        version_tag: None,
        summary: "级联选择框，逐级钻取树形分类集合。",
        when_to_use: &[
            "需要从一组相关联的数据集合进行选择，例如省市区、公司层级、集群分区。",
            "从一个较大的数据集合中进行多列分步选择时，体验优于冗长的单列下拉框。",
        ],
        keywords: "cascader hierarchy drilldown region",
    },
    ComponentMeta {
        slug: "checkbox",
        en: "Checkbox",
        zh: "多选框",
        category: "data-entry",
        version_tag: None,
        summary: "收集用户的多项选择，支持半选（indeterminate）与 CheckboxGroup。",
        when_to_use: &[
            "在一组可选项中进行多项选择时。",
            "单独使用可以表示两种状态之间的切换，或作为全选/半选控制开关。",
        ],
        keywords: "checkbox check group indeterminate",
    },
    ComponentMeta {
        slug: "color-picker",
        en: "ColorPicker",
        zh: "颜色选择器",
        category: "data-entry",
        version_tag: None,
        summary: "用于选择和预览品牌与主题颜色的控件。",
        when_to_use: &[
            "当用户需要自定义主题色、标签色或图形配色方案时使用。",
            "内置 Ant Design 13 种官方预设色板与十六进制色值实时展示。",
        ],
        keywords: "colorpicker palette hex swatch",
    },
    ComponentMeta {
        slug: "date-picker",
        en: "DatePicker",
        zh: "日期选择框",
        category: "data-entry",
        version_tag: None,
        summary: "输入或选择日期/日期范围（DatePicker & RangePicker）的控件。",
        when_to_use: &[
            "当用户需要输入一个标准日期，可以点击标准输入框弹出日历面板进行选择。",
            "支持年份/月份翻页、Today 快捷选今日，以及 RangePicker 起止区间高亮选择。",
        ],
        keywords: "datepicker rangepicker calendar date range",
    },
    ComponentMeta {
        slug: "form",
        en: "Form",
        zh: "表单",
        category: "data-entry",
        version_tag: None,
        summary: "高性能表单控件，自带布局切换、必填星号与无障碍实时校验提示。",
        when_to_use: &[
            "用于创建一个实体或收集信息。",
            "需要对输入的数据类型进行校验并即时向屏幕阅读器播报错误（role=\"alert\"）时。",
        ],
        keywords: "form formitem validation horizontal vertical inline",
    },
    ComponentMeta {
        slug: "input",
        en: "Input",
        zh: "输入框",
        category: "data-entry",
        version_tag: None,
        summary: "通过鼠标或键盘输入内容，是最基础的表单域包装（含 Search / Password / TextArea / OTP）。",
        when_to_use: &[
            "需要用户输入表单域内容时。",
            "提供组合型输入框、带搜索按钮的输入框（SearchInput）、密码显隐框（PasswordInput）、自适应多行文本框（TextArea）及验证码框（OtpInput）。",
        ],
        keywords: "input textarea searchinput passwordinput otpinput variant underlined filled",
    },
    ComponentMeta {
        slug: "input-number",
        en: "InputNumber",
        zh: "数字输入框",
        category: "data-entry",
        version_tag: None,
        summary: "通过鼠标步进按钮或键盘直接输入标准数值。",
        when_to_use: &[
            "当需要获取标准数值、金额、配额或步进参数时。",
            "支持数字键直接键入、Backspace 编辑、上下方向键步进与区间自动钳制。",
        ],
        keywords: "inputnumber numeric step min max prefix",
    },
    ComponentMeta {
        slug: "mentions",
        en: "Mentions",
        zh: "提及",
        category: "data-entry",
        version_tag: None,
        summary: "用于在输入中提及某人或某事（@ 触发候选浮层）。",
        when_to_use: &[
            "需要在评论、工单或协作描述中通过 @ 关联团队成员或标签时使用。",
        ],
        keywords: "mentions at user tag suggest",
    },
    ComponentMeta {
        slug: "radio",
        en: "Radio",
        zh: "单选框",
        category: "data-entry",
        version_tag: None,
        summary: "用于在多个备选项中选中单个状态（含 Radio.Button 按钮式单选组合）。",
        when_to_use: &[
            "和 Select 的区别是，Radio 所有选项默认可见，方便用户在比较中选择，因此选项不宜过多。",
            "按钮样式（Outline / Solid）常用于紧凑的工具栏模式切换。",
        ],
        keywords: "radio radiogroup button solid outline",
    },
    ComponentMeta {
        slug: "rate",
        en: "Rate",
        zh: "评分",
        category: "data-entry",
        version_tag: None,
        summary: "评分组件，支持整星与半星（allow_half）精确点击评分。",
        when_to_use: &[
            "对评价进行展示。",
            "对事物进行快速的星级评级操作。",
        ],
        keywords: "rate star half rating",
    },
    ComponentMeta {
        slug: "select",
        en: "Select",
        zh: "选择器",
        category: "data-entry",
        version_tag: None,
        summary: "下拉选择器，支持单选、多选标签（Multiple）、搜索过滤与一键清除。",
        when_to_use: &[
            "弹出一个下拉菜单给用户选择操作，用于代替原生的选择器。",
            "当选项少时（少于 5 项），建议直接将选项平铺，使用 Radio 是更好的选择。",
        ],
        keywords: "select multiple dropdown search option clear",
    },
    ComponentMeta {
        slug: "slider",
        en: "Slider",
        zh: "滑动输入条",
        category: "data-entry",
        version_tag: None,
        summary: "滑动型输入器，展示当前值和可选范围。",
        when_to_use: &[
            "当用户需要在数值区间/自定义刻度（marks）内进行点击或连续拖拽选择时。",
            "适合音量、流量灰度比例、圆角尺寸等连续物理量调节。",
        ],
        keywords: "slider range track marks drag",
    },
    ComponentMeta {
        slug: "switch",
        en: "Switch",
        zh: "开关",
        category: "data-entry",
        version_tag: None,
        summary: "使用开关切换两种状态。",
        when_to_use: &[
            "需要表示开关状态/两种状态之间的切换时。",
            "和 Checkbox 的区别是，切换 Switch 会直接触发状态改变，而 Checkbox 一般用于状态标记配合表单提交。",
        ],
        keywords: "switch toggle boolean on off",
    },
    ComponentMeta {
        slug: "time-picker",
        en: "TimePicker",
        zh: "时间选择框",
        category: "data-entry",
        version_tag: None,
        summary: "当用户需要输入一个时间（时 / 分 / 秒）时点击弹出三列选择面板。",
        when_to_use: &[
            "用于精确选择一天内的时刻（HH:mm:ss），支持 Now 当前时刻与 OK 确认按钮。",
        ],
        keywords: "timepicker clock hour minute second",
    },
    ComponentMeta {
        slug: "transfer",
        en: "Transfer",
        zh: "穿梭框",
        category: "data-entry",
        version_tag: None,
        summary: "双栏穿梭选择框。",
        when_to_use: &[
            "需要在多个可选项中进行双向移动归类，直观对比『源列表』与『目标列表』时。",
            "支持左右列表头部全选/半选复选框与批量移动按钮。",
        ],
        keywords: "transfer shuttle dual list move",
    },
    ComponentMeta {
        slug: "tree-select",
        en: "TreeSelect",
        zh: "树选择",
        category: "data-entry",
        version_tag: None,
        summary: "树型下拉选择控件。",
        when_to_use: &[
            "类似 Select 的选择控件，可选择的数据结构是一个树形结构时，可以使用 TreeSelect。",
            "例如公司组织架构、学科体系、服务拓扑分类等。",
        ],
        keywords: "treeselect tree hierarchy dropdown",
    },
    ComponentMeta {
        slug: "upload",
        en: "Upload",
        zh: "上传",
        category: "data-entry",
        version_tag: None,
        summary: "文件选择上传和拖拽上传（Dragger）控件。",
        when_to_use: &[
            "当需要上传一个或多个文件、展示上传进度与支持移除已上传条目时。",
            "需要大面积拖拽投放区域时开启 dragger 模式。",
        ],
        keywords: "upload dragger file attachment",
    },
];

const fn concat_catalog() -> [ComponentMeta; 71] {
    let mut out = [PART_A[0]; 71];
    let mut i = 0;
    while i < 36 {
        out[i] = PART_A[i];
        i += 1;
    }
    let mut j = 0;
    while j < 35 {
        out[36 + j] = crate::catalog_more::PART_B[j];
        j += 1;
    }
    out
}

/// Compile-time verified 71 Ant Design v6.7.0 components (`4 + 7 + 7 + 18 + 21 + 11 + 3 = 71`).
pub const ALL_COMPONENTS: [ComponentMeta; 71] = concat_catalog();
