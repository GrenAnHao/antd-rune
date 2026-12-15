//! Dedicated 1:1 Official Ant Design v6 docs for General (`float-button`, `icon`, `typography`).

use antd_rune::icons;
use antd_rune::prelude::*;
use rune::{Cursor, El, col, el, row, text};

use crate::catalog::ComponentMeta;
use crate::code_box::{ApiRow, CodeBoxSpec, TokenRow, render_doc_page};
use crate::docs::{mutate_doc, read_doc};
use crate::state::GalleryState;

#[derive(Clone)]
struct FloatBtnLocal {
    progress: f32,
}

impl Default for FloatBtnLocal {
    fn default() -> Self {
        Self { progress: 0.68 }
    }
}

#[derive(Clone)]
struct IconLocal {
    style_filter: String,
    keyword: String,
    show_all: bool,
}

impl Default for IconLocal {
    fn default() -> Self {
        Self {
            style_filter: "All".into(),
            keyword: String::new(),
            show_all: false,
        }
    }
}

#[derive(Clone)]
struct TypoLocal {
    ellipsis_rows: f32,
    expanded: bool,
    editing: bool,
    edit_text: String,
}

impl Default for TypoLocal {
    fn default() -> Self {
        Self {
            ellipsis_rows: 2.0,
            expanded: false,
            editing: false,
            edit_text: "这是一段可编辑的 Ant Design 排版文本，点击编辑图标即可原地修改。".into(),
        }
    }
}

pub fn doc_float_button(meta: &ComponentMeta, s: &GalleryState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let shape = if s.float_shape_square { FloatButtonShape::Square } else { FloatButtonShape::Circle };
    let progress = read_doc::<FloatBtnLocal>(cx, "fb").progress;

    // 1. Basic & Type & Shape & Disabled
    let d_basic = col()
        .gap(14.0)
        .child(
            Switch::new("fb-shape-sw", s.float_shape_square)
                .checked_children("Square")
                .unchecked_children("Circle")
                .label("切换悬浮按钮形状")
                .on_change(|st: &mut GalleryState| st.float_shape_square = !st.float_shape_square)
                .build(cx),
        )
        .child(
            row()
                .flex_wrap()
                .gap(18.0)
                .center_y()
                .child(FloatButton::new().key("fb-d1").shape(shape).icon(&icons::QUESTION_CIRCLE).tooltip("帮助中心").on_press(|st: &mut GalleryState| st.feedback.message.info("打开帮助中心")).build(cx))
                .child(FloatButton::new().key("fb-d2").primary().shape(shape).icon(&icons::QUESTION_CIRCLE).tooltip("主色悬浮按钮").on_press(|st: &mut GalleryState| st.feedback.message.info("点击主色 FloatButton")).build(cx))
                .child(FloatButton::new().key("fb-d3").shape(FloatButtonShape::Square).icon(&icons::FILE_TEXT).content("HELP").tooltip("带描述文字").on_press(|st: &mut GalleryState| st.feedback.message.info("查看文档")).build(cx))
                .child(FloatButton::new().key("fb-d3b").shape(FloatButtonShape::Square).content("DOC").tooltip("纯文案按钮").on_press(|st: &mut GalleryState| st.feedback.message.info("纯文案 FloatButton")).build(cx))
                .child(FloatButton::new().key("fb-dis").shape(shape).icon(&icons::CUSTOMER_SERVICE).disabled(true).tooltip("禁用状态").build(cx)),
        );

    // 2. Badge (dot, count, blue color, overflowCount 99+)
    let d_badge = row()
        .flex_wrap()
        .gap(22.0)
        .center_y()
        .child(FloatButton::new().key("fb-bd-dot").icon(&icons::BELL).badge_dot(true).tooltip("小红点提醒").on_press(|st: &mut GalleryState| st.feedback.message.info("未读小红点通知")).build(cx))
        .child(FloatButton::new().key("fb-bd-blue").icon(&icons::MESSAGE).badge(5).badge_color(theme.primary.base).tooltip("自定义蓝色徽标").on_press(|st: &mut GalleryState| st.feedback.message.info("5 条蓝色消息")).build(cx))
        .child(FloatButton::new().key("fb-bd-cnt").icon(&icons::QUESTION_CIRCLE).badge(12).tooltip("数字徽标").on_press(|st: &mut GalleryState| st.feedback.message.info("12 条待办")).build(cx))
        .child(FloatButton::new().key("fb-bd-over").primary().icon(&icons::NOTIFICATION).badge(123).badge_overflow(99).tooltip("封顶 99+").on_press(|st: &mut GalleryState| st.feedback.message.info("123 条消息 (封顶 99+)")).build(cx));

    // 3. Static Group + Controlled Menu Group
    let d_group = row()
        .w_full()
        .min_h(148.0)
        .gap(24.0)
        .justify_between()
        .items_end()
        .child(
            col()
                .gap(8.0)
                .child(Text::new("静态按钮组 (Square 拼接)").secondary().build(cx))
                .child(
                    FloatButtonGroup::new("fb-static-grp")
                        .static_group(true)
                        .shape(FloatButtonShape::Square)
                        .item(FloatButton::new().key("fb-sg-1").shape(FloatButtonShape::Square).flat(true).icon(&icons::FILE_TEXT).tooltip("文档").on_press(|st: &mut GalleryState| st.feedback.message.info("打开文档")).build(cx))
                        .item(FloatButton::new().key("fb-sg-2").shape(FloatButtonShape::Square).flat(true).icon(&icons::SYNC).tooltip("刷新").on_press(|st: &mut GalleryState| st.feedback.message.info("已刷新")).build(cx))
                        .build(cx),
                ),
        )
        .child(
            col()
                .gap(8.0)
                .items_end()
                .child(
                    Switch::new("fb-ctrl-sw", s.float_group_open)
                        .small(true)
                        .checked_children("展开")
                        .unchecked_children("收起")
                        .label("受控展开悬浮菜单组")
                        .on_change(|st: &mut GalleryState| st.float_group_open = !st.float_group_open)
                        .build(cx),
                )
                .child(
                    FloatButtonGroup::new("fb-doc-grp")
                        .open(s.float_group_open)
                        .shape(shape)
                        .trigger_icon(&icons::CUSTOMER_SERVICE)
                        .item(FloatButton::new().key("fb-gi-1").icon(&icons::COMMENT).tooltip("在线客服").on_press(|st: &mut GalleryState| st.feedback.message.info("联系客服")).build(cx))
                        .item(FloatButton::new().key("fb-gi-2").icon(&icons::SETTING).tooltip("偏好设置").on_press(|st: &mut GalleryState| st.feedback.message.info("打开设置")).build(cx))
                        .on_toggle(|st: &mut GalleryState| st.float_group_open = !st.float_group_open)
                        .build(cx),
                ),
        );

    // 4. 4-Direction Placement (v5.21.0, uncontrolled!)
    let d_placement = row()
        .w_full()
        .flex_wrap()
        .gap(20.0)
        .center_y()
        .child(
            FloatButtonGroup::new("fb-place-top")
                .placement(FloatButtonPlacement::Top)
                .trigger_icon(&icons::UP)
                .item(FloatButton::new().key("fb-pt-1").icon(&icons::COMMENT).tooltip("Top 1").build(cx))
                .item(FloatButton::new().key("fb-pt-2").icon(&icons::STAR).tooltip("Top 2").build(cx))
                .build(cx),
        )
        .child(
            FloatButtonGroup::new("fb-place-right")
                .placement(FloatButtonPlacement::Right)
                .trigger_icon(&icons::RIGHT)
                .item(FloatButton::new().key("fb-pr-1").icon(&icons::COMMENT).tooltip("Right 1").build(cx))
                .item(FloatButton::new().key("fb-pr-2").icon(&icons::STAR).tooltip("Right 2").build(cx))
                .build(cx),
        )
        .child(
            FloatButtonGroup::new("fb-place-bottom")
                .placement(FloatButtonPlacement::Bottom)
                .trigger_icon(&icons::DOWN)
                .item(FloatButton::new().key("fb-pb-1").icon(&icons::COMMENT).tooltip("Bottom 1").build(cx))
                .item(FloatButton::new().key("fb-pb-2").icon(&icons::STAR).tooltip("Bottom 2").build(cx))
                .build(cx),
        )
        .child(
            FloatButtonGroup::new("fb-place-left")
                .placement(FloatButtonPlacement::Left)
                .trigger_icon(&icons::LEFT)
                .item(FloatButton::new().key("fb-pl-1").icon(&icons::COMMENT).tooltip("Left 1").build(cx))
                .item(FloatButton::new().key("fb-pl-2").icon(&icons::STAR).tooltip("Left 2").build(cx))
                .build(cx),
        );

    // 5. BackTop & Scroll Progress Ring (v6.6.0)
    let d_backtop = col()
        .gap(12.0)
        .child(
            row()
                .gap(16.0)
                .center_y()
                .child(FloatButton::back_top().key("fb-d4").on_press(|st: &mut GalleryState| st.feedback.message.success("已回到顶部")).build(cx))
                .child(FloatButton::back_top().key("fb-bt-prog").progress(progress).tooltip(format!("滚动进度 {:.0}%", progress * 100.0)).on_press(|st: &mut GalleryState| { mutate_doc::<FloatBtnLocal>(st, "float-button", "fb", |f| f.progress = 0.0); st.feedback.message.success("已回到顶部 (0%)"); }).build(cx))
                .child(Text::new(format!("当前模拟滚动进度：{:.0}%", progress * 100.0)).secondary().build(cx)),
        )
        .child(
            Slider::new("fb-prog-slider", progress * 100.0)
                .range(0.0, 100.0)
                .step(5.0)
                .on_change(|st: &mut GalleryState, v, _| {
                    mutate_doc::<FloatBtnLocal>(st, "float-button", "fb", |f| f.progress = (v / 100.0).clamp(0.0, 1.0));
                })
                .build(cx),
        );

    render_doc_page(
        meta,
        s,
        cx,
        true,
        vec![
            CodeBoxSpec::new("fb-basic", "基本、类型、形状与禁用", "支持 Default / Primary 类型、Circle / Square 形状、方形文字描述 content 及 v6.4 disabled 禁用态。", "FloatButton::new().primary().shape(FloatButtonShape::Square).content(\"HELP\").build(&theme)", d_basic),
            CodeBoxSpec::new("fb-badge", "徽标数 (Badge)", "支持小红点 badge_dot(true)、自定义颜色 badge_color 及数字封顶 badge_overflow(99)。", "FloatButton::new().badge(123).badge_overflow(99).build(&theme)", d_badge),
            CodeBoxSpec::new("fb-group", "悬浮按钮组与受控菜单模式", "支持静态拼接按钮组 static_group(true) 与受控/非受控展开的菜单触发器模式。", "FloatButtonGroup::new(\"fb-grp\").open(s.float_group_open).on_toggle(...).build(&theme)", d_group),
            CodeBoxSpec::new("fb-placement", "四向弹出菜单 (Placement)", "通过 placement 指定 Top / Right / Bottom / Left 四个弹出方向，内置非受控展开状态。", "FloatButtonGroup::new(\"fb-right\").placement(FloatButtonPlacement::Right).build(&theme)", d_placement).ribbon("5.21.0"),
            CodeBoxSpec::new("fb-backtop", "回到顶部与滚动进度环", "内置 FloatButton::back_top() 快捷构造与 v6.6 进度环边框 .progress(0.0..=1.0)。", "FloatButton::back_top().progress(0.68).on_press(...).build(&theme)", d_backtop).ribbon("6.6.0"),
        ],
        vec![
            ApiRow::new("button_type", "按钮视觉类型", "FloatButtonType (Default | Primary)", "Default"),
            ApiRow::new("shape", "按钮圆角形状", "FloatButtonShape (Circle | Square)", "Circle"),
            ApiRow::new("content / description", "方形按钮底部简短文字", "Option<String>", "None"),
            ApiRow::new("tooltip", "气泡卡片提示文案", "Option<String>", "None"),
            ApiRow::new("badge / badge_dot / badge_overflow", "数字徽标、小红点与封顶阈值", "Option<u32> / bool / u32", "None / false / 99"),
            ApiRow::new("disabled", "按钮是否禁用 (6.4.0)", "bool", "false"),
            ApiRow::new("progress", "BackTop 滚动进度环比例 (6.6.0)", "Option<f32>", "None"),
            ApiRow::new("FloatButtonGroup::placement", "菜单弹出方向 (5.21.0)", "FloatButtonPlacement (Top | Right | Bottom | Left)", "Top"),
            ApiRow::new("FloatButtonGroup::open / static_group", "受控展开或静态按钮组模式", "Option<bool> / bool", "None / false"),
        ],
        vec![
            TokenRow::new("box_shadow_secondary", "悬浮抬升多层阴影", "[Shadow; 3]", "0 6px 16px rgba(0,0,0,0.08)"),
            TokenRow::new("color_bg_elevated", "默认悬浮按钮浮层背景色", "Color", "#FFFFFF / #1F1F1F"),
            TokenRow::new("border_radius_lg", "方形悬浮按钮圆角半径", "f32", "8.0"),
        ],
    )
}

pub fn doc_icon(meta: &ComponentMeta, s: &GalleryState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let local: IconLocal = read_doc(cx, "icon");
    let style_filter = local.style_filter;
    let kw = local.keyword;
    let show_all = local.show_all;

    let source_list: Vec<(&'static str, &'static rune::Icon)> = match style_filter.as_str() {
        "Outlined" => icons::outlined_icons().to_vec(),
        "Filled" => icons::filled_icons().to_vec(),
        _ => icons::all_icons(),
    };
    let filtered: Vec<(&'static str, &'static rune::Icon)> = source_list
        .into_iter()
        .filter(|(name, _)| kw.is_empty() || name.to_ascii_lowercase().contains(&kw.to_ascii_lowercase()))
        .collect();
    let matched_count = filtered.len();
    let display_limit = if show_all { matched_count } else { 36.min(matched_count) };

    let kw_tags = ["", "Arrow", "Check", "Close", "Edit", "File", "Search", "Setting", "Star", "User", "Cloud"];
    let filter_bar = col()
        .w_full()
        .gap(10.0)
        .child(
            row()
                .w_full()
                .flex_wrap()
                .justify_between()
                .center_y()
                .gap(10.0)
                .child(
                    Segmented::new(
                        "icon-style-seg",
                        vec![
                            SegmentedOption::new("All", format!("全部 ({})", icons::all_icons().len())),
                            SegmentedOption::new("Outlined", format!("线框 ({})", icons::outlined_icons().len())),
                            SegmentedOption::new("Filled", format!("实底 ({})", icons::filled_icons().len())),
                        ],
                        style_filter,
                    )
                    .on_change(|st: &mut GalleryState, v, _| {
                        mutate_doc::<IconLocal>(st, "icon", "icon", |i| i.style_filter = v.to_owned());
                    })
                    .build(cx),
                )
                .child(
                    row()
                        .gap(8.0)
                        .center_y()
                        .child(Text::new(format!("匹配 {matched_count} 个图标")).secondary().build(cx))
                        .child(
                            Button::new(if show_all { "收起列表" } else { "展开全部" })
                                .key("icon-toggle-all")
                                .size(ComponentSize::Small)
                                .on_press(|st: &mut GalleryState| {
                                    mutate_doc::<IconLocal>(st, "icon", "icon", |i| i.show_all = !i.show_all);
                                })
                                .build(cx),
                        ),
                ),
        )
        .child(
            row()
                .w_full()
                .flex_wrap()
                .gap(6.0)
                .center_y()
                .children(kw_tags.into_iter().map(|tag| {
                    let active = kw == tag;
                    let label = if tag.is_empty() { "全部关键词" } else { tag };
                    Button::new(label)
                        .key(format!("icon-kw-{label}"))
                        .size(ComponentSize::Small)
                        .variant(if active { ButtonVariant::Filled } else { ButtonVariant::Outlined })
                        .color(if active { ButtonColor::Primary } else { ButtonColor::Default })
                        .on_press(move |st: &mut GalleryState| {
                            mutate_doc::<IconLocal>(st, "icon", "icon", |i| i.keyword = tag.to_owned());
                        })
                        .build(cx)
                })),
        );

    let grid = row().w_full().flex_wrap().gap(10.0).children(
        filtered.into_iter().take(display_limit).map(|(name, ic)| {
            let copy_name = name;
            col()
                .key(format!("ic-tile-{name}"))
                .role("button")
                .label(name)
                .w(134.0)
                .py(14.0)
                .px(8.0)
                .gap(8.0)
                .center()
                .radius(theme.border_radius)
                .fill(theme.color_fill_quaternary)
                .hover_group_pointer()
                .hover_fill(theme.primary.bg)
                .cursor(Cursor::Pointer)
                .focusable(true)
                .keyboard_focus_only()
                .on_press(move |st: &mut GalleryState, tx: &mut rune::Tx| {
                    tx.copy(format!("icons::{copy_name}"));
                    st.copied_count += 1;
                    st.feedback.message.success(format!("已复制: icons::{copy_name}"));
                })
                .child(
                    AntIcon::new(ic)
                        .size(22.0)
                        .color(theme.color_text)
                        .group_color(theme.primary.base)
                        .build(cx),
                )
                .child(
                    text(name)
                        .w_full()
                        .align(rune::Align::Center)
                        .font(theme.font_sm())
                        .color(theme.color_text_secondary)
                        .group_color(theme.primary.base)
                        .truncate(),
                )
        }),
    );

    let catalog_demo = col().w_full().gap(14.0).child(filter_bar).child(grid);

    // Basic official demo: Home, SettingFilled, Smile, Sync(spin), Smile(rotate=180), Loading
    let basic_demo = row()
        .flex_wrap()
        .gap(20.0)
        .center_y()
        .child(AntIcon::new(&icons::HOME).size(22.0).build(cx))
        .child(AntIcon::new(&icons::SETTING_FILLED).size(22.0).build(cx))
        .child(AntIcon::new(&icons::SMILE).size(22.0).build(cx))
        .child(AntIcon::new(&icons::SYNC).size(22.0).spin(true).build(cx))
        .child(AntIcon::new(&icons::SMILE).size(22.0).rotate(180.0).build(cx))
        .child(AntIcon::new(&icons::LOADING).size(22.0).spin(true).build(cx));

    // Semantic color, sizes, and rotation angles
    let tinted_demo = col()
        .gap(12.0)
        .child(
            row()
                .flex_wrap()
                .gap(20.0)
                .center_y()
                .child(AntIcon::new(&icons::SMILE_FILLED).size(24.0).color(theme.primary.base).build(cx))
                .child(AntIcon::new(&icons::HEART_FILLED).size(24.0).color(hex(0xEB2F96)).build(cx))
                .child(AntIcon::new(&icons::CHECK_CIRCLE_FILLED).size(24.0).color(hex(0x52C41A)).build(cx))
                .child(AntIcon::new(&icons::EXCLAMATION_CIRCLE_FILLED).size(24.0).color(theme.warning.base).build(cx))
                .child(AntIcon::new(&icons::STAR_FILLED).size(26.0).color(PresetColor::Gold.seed()).build(cx)),
        )
        .child(
            row()
                .flex_wrap()
                .gap(16.0)
                .center_y()
                .child(Text::new("旋转角度:").secondary().build(cx))
                .child(AntIcon::new(&icons::ROCKET).size(20.0).rotate(0.0).color(theme.primary.base).build(cx))
                .child(AntIcon::new(&icons::ROCKET).size(20.0).rotate(45.0).color(theme.primary.base).build(cx))
                .child(AntIcon::new(&icons::ROCKET).size(20.0).rotate(90.0).color(theme.primary.base).build(cx))
                .child(AntIcon::new(&icons::ROCKET).size(20.0).rotate(180.0).color(theme.primary.base).build(cx))
                .child(AntIcon::new(&icons::SETTING).size(20.0).color(theme.color_text_secondary).spin(true).build(cx)),
        );

    render_doc_page(
        meta,
        s,
        cx,
        false,
        vec![
            CodeBoxSpec::new("icon-catalog", "官方 @ant-design/icons-svg 矢量图标库 (筛选与一键复制)", "支持按线框 Outlined / 实底 Filled 与关键词实时筛选全部 188 个内置官方 1024×1024 SVG 图标，点击卡片复制到剪贴板。", "AntIcon::new(&icons::SEARCH).size(20.0).color(theme.primary.base).build(&theme)", catalog_demo),
            CodeBoxSpec::new("icon-basic", "基本用法 (Home / Filled / Spin / Rotate)", "对应官方 demo/basic.tsx，演示标准线框、实底、spin 持续旋转与 rotate 180° 倒置。", "AntIcon::new(&icons::SYNC).size(22.0).spin(true).build(&theme)\nAntIcon::new(&icons::SMILE).size(22.0).rotate(180.0).build(&theme)", basic_demo),
            CodeBoxSpec::new("icon-color", "语义多色着色与旋转角度", "通过 .size(px)、.color(Color)、.rotate(deg) 与 .spin(true) 绑定主题语义色与 60/120fps GPU 旋转动效。", "AntIcon::new(&icons::HEART_FILLED).size(24.0).color(hex(0xEB2F96)).build(&theme)", tinted_demo),
        ],
        vec![
            ApiRow::new("size", "图标渲染像素宽高", "f32", "16.0"),
            ApiRow::new("color", "图标着色（默认继承 colorText）", "Option<Color>", "theme.color_text"),
            ApiRow::new("group_color", "父级 hover_group 悬停时的图标着色", "Option<Color>", "None"),
            ApiRow::new("spin", "是否开启 1.0s 持续 GPU 旋转动画", "bool", "false"),
            ApiRow::new("rotate", "静态顺时针旋转角度（度）", "Option<f32>", "None"),
            ApiRow::new("label", "无障碍 img 角色可读名称", "Option<String>", "None"),
        ],
        vec![
            TokenRow::new("font_size_icon", "标准内联图标基准尺寸", "f32", "12.0 / 14.0"),
            TokenRow::new("color_text", "默认图标前景颜色", "Color", "rgba(0,0,0,0.88)"),
        ],
    )
}

pub fn doc_typography(meta: &ComponentMeta, s: &GalleryState, cx: &UiCtx) -> El {
    let local: TypoLocal = read_doc(cx, "typo");
    let rows_val = local.ellipsis_rows;
    let expanded = local.expanded;
    let editing = local.editing;
    let edit_text = local.edit_text;

    // 1. Basic article composition (demo/basic.tsx)
    let article = col()
        .w_full()
        .gap(8.0)
        .child(Title::new("Introduction", 2).build(cx))
        .child(Paragraph::new("In the process of internal desktop applications development, many different design specs and implementations would be involved, which might cause designers and developers difficulties and duplication.").build(cx))
        .child(
            row()
                .flex_wrap()
                .gap(6.0)
                .center_y()
                .child(Text::new("Ant Design,").strong(true).build(cx))
                .child(Text::new("a design language for background applications, is refined by").build(cx))
                .child(Text::new("Ant UED Team").code(true).build(cx))
                .child(Text::new("and rendered natively via").build(cx))
                .child(Text::new("antd-rune").mark(true).build(cx)),
        )
        .child(Divider::new().size(ComponentSize::Small).build(cx))
        .child(Title::new("Guidelines and Resources", 3).build(cx))
        .child(
            row()
                .flex_wrap()
                .gap(12.0)
                .center_y()
                .child(Link::new("Design Values").on_press(|st: &mut GalleryState| st.open_spec("values")).build(cx))
                .child(Link::new("Design Tokens").on_press(|st: &mut GalleryState| st.open_spec("colors")).build(cx))
                .child(Link::new("Components Overview").on_press(|st: &mut GalleryState| st.open_doc("overview")).build(cx)),
        );

    // 2. Title H1..H5
    let titles = col()
        .gap(6.0)
        .child(Title::new("h1. Ant Design", 1).build(cx))
        .child(Title::new("h2. Ant Design", 2).build(cx))
        .child(Title::new("h3. Ant Design", 3).build(cx))
        .child(Title::new("h4. Ant Design", 4).build(cx))
        .child(Title::new("h5. Ant Design", 5).build(cx));

    // 3. Text & Link modifiers
    let texts = col()
        .gap(8.0)
        .child(Text::new("Ant Design (default)").build(cx))
        .child(Text::new("Ant Design (secondary)").secondary().build(cx))
        .child(Text::new("Ant Design (success)").text_type(TextType::Success).build(cx))
        .child(Text::new("Ant Design (warning)").text_type(TextType::Warning).build(cx))
        .child(Text::new("Ant Design (danger)").text_type(TextType::Danger).build(cx))
        .child(Text::new("Ant Design (disabled)").disabled(true).build(cx))
        .child(
            row()
                .flex_wrap()
                .center_y()
                .gap(10.0)
                .child(Text::new("Ant Design (mark)").mark(true).build(cx))
                .child(Text::new("Ant Design (code)").code(true).build(cx))
                .child(Text::new("Ctrl + K").keyboard(true).build(cx))
                .child(Text::new("Underline").underline(true).build(cx))
                .child(Text::new("Deleted").delete(true).build(cx))
                .child(Text::new("Strong").strong(true).build(cx))
                .child(Text::new("Italic").italic(true).build(cx)),
        )
        .child(
            row()
                .flex_wrap()
                .gap(12.0)
                .center_y()
                .child(Link::new("Ant Design (Link)").underline(true).on_press(|st: &mut GalleryState| st.feedback.message.info("打开 Ant Design 官网")).build(cx))
                .child(Link::new("Danger Link").danger(true).on_press(|st: &mut GalleryState| st.feedback.message.warning("触发危险链接")).build(cx))
                .child(Link::new("Disabled Link").disabled(true).build(cx)),
        );

    // 4. Copyable & Editable & Shimmer (v6.7.0)
    let copy_edit = col()
        .w_full()
        .gap(12.0)
        .child(
            Text::new(format!("可复制文本 (已复制 {} 次)", s.copied_count))
                .key("typo-copy-1")
                .copyable(|st: &mut GalleryState, _| {
                    st.copied_count += 1;
                    st.feedback.message.success("文本已拷贝");
                })
                .build(cx),
        )
        .child(
            Text::new("自定义复制内容与图标 (点击复制 cargo check)")
                .key("typo-copy-2")
                .copy_text("cargo check --workspace --all-targets")
                .copy_icons(&icons::SMILE, &icons::SMILE_FILLED)
                .build(cx),
        )
        .child(if editing {
            row()
                .w_full()
                .gap(8.0)
                .center_y()
                .child(
                    el().grow(1.0).min_w(0.0).child(
                        Input::new("typo-edit-inp", &s.text_input)
                            .placeholder("输入新文本...")
                            .on_edit(|st: &mut GalleryState| &mut st.text_input)
                            .on_submit(|st: &mut GalleryState, _| {
                                let next = st.text_input.text.clone();
                                mutate_doc::<TypoLocal>(st, "typography", "typo", |t| {
                                    if !next.is_empty() {
                                        t.edit_text = next;
                                    }
                                    t.editing = false;
                                });
                                st.feedback.message.success("已保存编辑文本");
                            })
                            .build(cx),
                    ),
                )
                .child(
                    Button::new("保存")
                        .key("typo-edit-save")
                        .primary()
                        .size(ComponentSize::Small)
                        .on_press(|st: &mut GalleryState| {
                            let next = st.text_input.text.clone();
                            mutate_doc::<TypoLocal>(st, "typography", "typo", |t| {
                                if !next.is_empty() {
                                    t.edit_text = next;
                                }
                                t.editing = false;
                            });
                        })
                        .build(cx),
                )
                .child(
                    Button::new("取消")
                        .key("typo-edit-cancel")
                        .size(ComponentSize::Small)
                        .on_press(|st: &mut GalleryState| {
                            mutate_doc::<TypoLocal>(st, "typography", "typo", |t| t.editing = false);
                        })
                        .build(cx),
                )
        } else {
            row()
                .w_full()
                .gap(8.0)
                .center_y()
                .child(Text::new(edit_text.clone()).build(cx))
                .child(
                    Button::icon_only(&icons::EDIT)
                        .key("typo-edit-start")
                        .text_btn()
                        .size(ComponentSize::Small)
                        .tooltip("编辑文本")
                        .on_press(move |st: &mut GalleryState| {
                            st.text_input = rune::TextEdit::new(edit_text.clone());
                            mutate_doc::<TypoLocal>(st, "typography", "typo", |t| t.editing = true);
                        })
                        .build(cx),
                )
        })
        .child(
            Text::new("Ant Design v6.7 Shimmer 闪烁文字动效 · AI 生成中...")
                .key("typo-shimmer")
                .shimmer(true)
                .strong(true)
                .build(cx),
        );

    // 5. Ellipsis & Controlled Expand/Collapse + Suffix
    let long_para = "Ant Design, a design language for background applications, is refined by Ant UED Team. Ant Design provides enterprise-class design tokens, GPU-native typography hierarchy, crisp line clamping, and expandable/collapsible paragraph controls for dense operational consoles and long-form technical documentation.";
    let ellipsis_demo = col()
        .w_full()
        .gap(12.0)
        .child(
            row()
                .w_full()
                .gap(16.0)
                .center_y()
                .child(
                    Switch::new("typo-exp-sw", expanded)
                        .small(true)
                        .checked_children("展开")
                        .unchecked_children("省略")
                        .label("受控展开段落")
                        .on_change(|st: &mut GalleryState| {
                            mutate_doc::<TypoLocal>(st, "typography", "typo", |t| t.expanded = !t.expanded);
                        })
                        .build(cx),
                )
                .child(Text::new(format!("省略行数: {} 行", rows_val as usize)).secondary().build(cx)),
        )
        .child(
            Slider::new("typo-rows-sl", rows_val)
                .range(1.0, 4.0)
                .step(1.0)
                .marks(vec![(1.0, "1"), (2.0, "2"), (3.0, "3"), (4.0, "4")])
                .on_change(|st: &mut GalleryState, v, _| {
                    mutate_doc::<TypoLocal>(st, "typography", "typo", |t| t.ellipsis_rows = v);
                })
                .build(cx),
        )
        .child(
            Paragraph::new(long_para)
                .key("typo-ell-para")
                .ellipsis_lines(rows_val as usize)
                .expandable(true)
                .expanded(expanded)
                .suffix("— William Shakespeare")
                .on_expand(|st: &mut GalleryState| {
                    mutate_doc::<TypoLocal>(st, "typography", "typo", |t| t.expanded = !t.expanded);
                })
                .build(cx),
        )
        .child(
            Paragraph::new(long_para)
                .key("typo-ell-uncontrolled")
                .secondary()
                .ellipsis_lines(1)
                .expandable(true)
                .build(cx),
        );

    render_doc_page(
        meta,
        s,
        cx,
        true,
        vec![
            CodeBoxSpec::new("typo-basic", "基本排版文章示例", "组合使用 Title、Paragraph、Text（加粗/代码/高亮）与 Link 展示标准文档层级结构。", "Title::new(\"Introduction\", 2).build(&theme)\nParagraph::new(\"...\").build(&theme)", article),
            CodeBoxSpec::new("typo-title", "标题组件 (Title H1..H5)", "展示不同级别的标题，严格对应 38 / 30 / 24 / 20 / 16 字阶与 600 字重。", "Title::new(\"h1. Ant Design\", 1).build(&theme)", titles),
            CodeBoxSpec::new("typo-text", "文本与超链接组件", "内置语义色彩、code 代码块、keyboard 键帽、mark 荧光标记、删除线、下划线与危险/禁用链接。", "Text::new(\"cargo run\").code(true).build(&theme)\nLink::new(\"Danger Link\").danger(true).build(&theme)", texts),
            CodeBoxSpec::new("typo-copy-edit", "可复制、可编辑与闪烁文字", "支持一键拷贝（自定义拷贝文案与图标）、原地行内编辑（回车保存）及 v6.7 Shimmer 闪烁高亮。", "Text::new(\"Copy me\").copy_text(\"cargo check\").build(&theme)\nText::new(\"AI 生成中...\").shimmer(true).build(&theme)", copy_edit).ribbon("6.7.0"),
            CodeBoxSpec::new("typo-ellipsis", "多行省略、受控展开与后缀", "拖动滑块调节 ellipsis_lines，支持受控/非受控 展开/收起 切换以及 suffix 尾缀。", "Paragraph::new(text).ellipsis_lines(2).expandable(true).suffix(\"— Ant UED\").build(&theme)", ellipsis_demo).ribbon("5.16.0"),
        ],
        vec![
            ApiRow::new("Title::new(text, level)", "1..=5 级标题，支持 italic / underline / delete / mark / code / disabled", "(&str, u8)", "level = 1"),
            ApiRow::new("Text::text_type", "语义状态色彩", "TextType (Default | Secondary | Success | Warning | Danger)", "Default"),
            ApiRow::new("code / keyboard / mark / strong / italic", "代码胶囊、键帽、高亮标记、粗体、斜体", "bool", "false"),
            ApiRow::new("copyable / copy_text / copy_icons", "一键复制回调、自定义复制内容与图标", "Fn / String / (&Icon, &Icon)", "-"),
            ApiRow::new("shimmer", "闪烁文字脉冲动效 (6.7.0)", "bool", "false"),
            ApiRow::new("Paragraph::ellipsis_lines / expandable / suffix", "多行省略行数、展开/收起交互与自定义后缀", "Option<usize> / bool / Option<String>", "None / false"),
            ApiRow::new("Link::danger / underline / disabled", "超链接语义红、下划线与禁用态", "bool", "false"),
        ],
        vec![
            TokenRow::new("font_size_heading_1..5", "一级至五级标题字号", "f32", "38 / 30 / 24 / 20 / 16"),
            TokenRow::new("color_link / color_link_hover", "超链接常态与悬停色", "Color", "#1677FF / #69B1FF"),
            TokenRow::new("color_text_secondary", "次级说明文本颜色", "Color", "rgba(0,0,0,0.65)"),
        ],
    )
}
