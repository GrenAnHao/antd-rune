//! Dedicated doc pages for Data Display Part A (`avatar`, `badge`, `calendar`, `card`, `carousel`, `collapse`, `descriptions`, `empty`, `image`, `list`, `listy`).

use antd_rune::icons;
use antd_rune::prelude::*;
use rune::{Color, El, TextStyle, col, el, row, text};

use crate::catalog::ComponentMeta;
use crate::code_box::{ApiRow, CodeBoxSpec, TokenRow, render_doc_page};
use crate::state::GalleryState;

pub fn render(
    meta: &ComponentMeta,
    s: &GalleryState,
    theme: &AntTheme,
    layer: &mut OverlayLayer,
) -> El {
    match meta.slug {
        "avatar" => doc_avatar(meta, s, theme),
        "badge" => doc_badge(meta, s, theme),
        "calendar" => doc_calendar(meta, s, theme),
        "card" => doc_card(meta, s, theme),
        "carousel" => doc_carousel(meta, s, theme),
        "collapse" => doc_collapse(meta, s, theme),
        "descriptions" => doc_descriptions(meta, s, theme),
        "empty" => doc_empty(meta, s, theme),
        "image" => doc_image(meta, s, theme, layer),
        "list" => doc_list(meta, s, theme),
        _ => doc_listy(meta, s, theme),
    }
}

fn doc_avatar(meta: &ComponentMeta, s: &GalleryState, theme: &AntTheme) -> El {
    let d1 = col()
        .gap(14.0)
        .child(
            row()
                .flex_wrap()
                .gap(14.0)
                .center_y()
                .child(Avatar::icon(&icons::USER).size(AvatarSize::Custom(48.0)).bg(theme.primary.base).build(theme))
                .child(Avatar::icon(&icons::USER).size(AvatarSize::Large).build(theme))
                .child(Avatar::icon(&icons::USER).size(AvatarSize::Default).build(theme))
                .child(Avatar::icon(&icons::USER).size(AvatarSize::Small).build(theme)),
        )
        .child(
            row()
                .flex_wrap()
                .gap(14.0)
                .center_y()
                .child(Avatar::text("U").shape(AvatarShape::Square).size(AvatarSize::Large).bg(PresetColor::Orange.seed()).build(theme))
                .child(Avatar::text("USER").shape(AvatarShape::Square).bg(PresetColor::Cyan.seed()).build(theme))
                .child(Avatar::icon(&icons::TEAM).shape(AvatarShape::Square).size(AvatarSize::Small).bg(theme.success.base).build(theme)),
        );

    let d2 = col()
        .gap(12.0)
        .child(
            AvatarGroup::new(vec![
                Avatar::text("A").bg(PresetColor::Blue.seed()),
                Avatar::text("K").bg(PresetColor::Purple.seed()),
                Avatar::text("C").bg(PresetColor::Green.seed()),
                Avatar::text("Z").bg(PresetColor::Orange.seed()),
                Avatar::text("R").bg(PresetColor::Pink.seed()),
            ])
            .max_count(3)
            .build(theme),
        )
        .child(
            AvatarGroup::new(vec![
                Avatar::icon(&icons::USER).bg(theme.primary.base),
                Avatar::text("U").bg(PresetColor::Volcano.seed()),
                Avatar::icon(&icons::TEAM).bg(theme.success.base),
                Avatar::text("D").bg(PresetColor::Geekblue.seed()),
            ])
            .size(AvatarSize::Large)
            .max_count(3)
            .build(theme),
        );

    render_doc_page(
        meta,
        s,
        theme,
        true,
        vec![
            CodeBoxSpec::new("av-basic", "尺寸与形状 (Circle / Square)", "头像提供 24 / 32 / 40px 三种标准尺寸与任意自定义像素，方形圆角随尺寸自动匹配 borderRadiusSM / Base / LG。", "Avatar::icon(&icons::USER).size(AvatarSize::Large).bg(theme.primary.base).build(&theme)", d1),
            CodeBoxSpec::new("av-group", "Avatar.Group 叠放头像组", "头像间采用 -8px 负边距叠放与 1.5px 容器背景描边环，设置 max_count 自动收敛为 `+N` 徽标。", "AvatarGroup::new(avatars).max_count(3).build(&theme)", d2),
        ],
        vec![
            ApiRow::new("shape", "指定头像形状", "AvatarShape (Circle | Square)", "Circle"),
            ApiRow::new("size", "设置头像大小（24 / 32 / 40 / Custom）", "AvatarSize", "Default (32px)"),
            ApiRow::new("bg / fg", "自定义头像背景色与前景文字/图标色", "Color", "colorTextQuaternary / #FFF"),
            ApiRow::new("AvatarGroup::max_count", "头像组最多显示个数，超出折叠为 +N", "Option<usize>", "None"),
        ],
        vec![
            TokenRow::new("containerSize / LG / SM", "标准 / 大号 / 小号头像尺寸", "f32", "32.0 / 40.0 / 24.0"),
            TokenRow::new("groupOverlapping", "AvatarGroup 负边距重叠像素", "f32", "-8.0"),
            TokenRow::new("groupBorderColor", "头像组描边环颜色", "Color", "colorBgContainer"),
        ],
    )
}

fn doc_badge(meta: &ComponentMeta, s: &GalleryState, theme: &AntTheme) -> El {
    let d1 = col()
        .gap(16.0)
        .child(
            row()
                .gap(24.0)
                .center_y()
                .child(Badge::count(s.badge_count, Avatar::icon(&icons::BELL).shape(AvatarShape::Square).build(theme)).show_zero(true).build(theme))
                .child(Badge::count(128, Avatar::text("99+").shape(AvatarShape::Square).bg(theme.primary.base).build(theme)).overflow_count(99).build(theme))
                .child(if s.badge_dot_on {
                    Badge::dot(Avatar::icon(&icons::MAIL).shape(AvatarShape::Square).build(theme)).build(theme)
                } else {
                    Avatar::icon(&icons::MAIL).shape(AvatarShape::Square).build(theme)
                }),
        )
        .child(
            row()
                .gap(8.0)
                .center_y()
                .child(ButtonGroup::new().child(Button::icon_only(&icons::MINUS).key("bdg-dec").on_press(|st: &mut GalleryState| st.badge_count = st.badge_count.saturating_sub(1)).build(theme)).child(Button::icon_only(&icons::PLUS).key("bdg-inc").on_press(|st: &mut GalleryState| st.badge_count += 1).build(theme)).build(theme))
                .child(Switch::new("bdg-dot-sw", s.badge_dot_on).label("切换红点").on_change(|st: &mut GalleryState| st.badge_dot_on = !st.badge_dot_on).build(theme)),
        );

    let d2 = col()
        .gap(12.0)
        .child(
            row()
                .flex_wrap()
                .gap(14.0)
                .child(Badge::status(BadgeStatus::Success, "Success").build(theme))
                .child(Badge::status(BadgeStatus::Processing, "Processing").build(theme))
                .child(Badge::status(BadgeStatus::Default, "Default").build(theme))
                .child(Badge::status(BadgeStatus::Warning, "Warning").build(theme))
                .child(Badge::status(BadgeStatus::Error, "Error").build(theme)),
        )
        .child(
            BadgeRibbon::new(
                "Hippies",
                Card::new()
                    .key("bdg-rib-card")
                    .size(ComponentSize::Small)
                    .child(text("Pushes open the window and raises the spyglass.").font(theme.font_base()).color(theme.color_text_secondary))
                    .build(theme),
            )
            .build(theme),
        );

    render_doc_page(
        meta,
        s,
        theme,
        true,
        vec![
            CodeBoxSpec::new("bdg-dynamic", "动态数字徽标与封顶红点", "点击 +/- 实时增减消息计数；目标容器紧贴尺寸（w_fit/h_fit），右上角 20px 胶囊徽标带 1px 容器背景描边环。", "Badge::count(s.badge_count, avatar).overflow_count(99).build(&theme)", d1),
            CodeBoxSpec::new("bdg-status-ribbon", "状态点与卡片缎带 (Badge.Ribbon)", "6px 状态圆点支持 Processing GPU 脉动光环，Badge.Ribbon 贴合卡片右上边缘并带折叠暗角。", "Badge::status(BadgeStatus::Processing, \"Processing\").build(&theme)\nBadgeRibbon::new(\"Hippies\", card).build(&theme)", d2),
        ],
        vec![
            ApiRow::new("overflow_count", "展示封顶的数字值（超出显示 N+）", "u32", "99"),
            ApiRow::new("show_zero", "当数值为 0 时是否仍然显示徽标", "bool", "false"),
            ApiRow::new("status", "设置独立状态点语义类型（Processing 带脉动）", "BadgeStatus", "-"),
            ApiRow::new("color", "自定义圆点、徽标或缎带颜色", "Color", "colorError / colorPrimary"),
        ],
        vec![
            TokenRow::new("indicatorHeight", "圆形数字徽标高度", "f32", "20.0"),
            TokenRow::new("dotSize / statusSize", "红点与状态点核心直径", "f32", "6.0"),
        ],
    )
}

fn doc_calendar(meta: &ComponentMeta, s: &GalleryState, theme: &AntTheme) -> El {
    let demo = col()
        .gap(12.0)
        .child(
            Alert::new(format!(
                "当前选中日期: {:04}-{:02}-{:02}",
                s.calendar_date.year, s.calendar_date.month, s.calendar_date.day
            ))
            .alert_type(AlertType::Info)
            .show_icon(true)
            .build(theme),
        )
        .child(
            Calendar::new("cal-doc-main", s.calendar_date)
                .fullscreen(false)
                .on_select(|st: &mut GalleryState, d, _| st.calendar_date = d)
                .on_month_step(|st: &mut GalleryState, d, _| st.calendar_date = d)
                .build(theme),
        );

    render_doc_page(
        meta,
        s,
        theme,
        false,
        vec![CodeBoxSpec::new("cal-card", "卡片模式交互日历", "严格等宽 7 列（Su..Sa），今日带 1px 主色描边，选中日主色实心填充，相邻月份日期自动置灰并支持点击切换。", "Calendar::new(\"cal\", s.date).fullscreen(false).on_select(|st, d, _| st.date = d).build(&theme)", demo)],
        vec![
            ApiRow::new("fullscreen", "是否全屏大格子模式", "bool", "true"),
            ApiRow::new("today", "自定义今日标记日期", "CalendarDate", "2026-12-12"),
            ApiRow::new("on_select / on_month_step", "点选日期与上/下月翻页回调", "Fn(&mut S, CalendarDate, &mut Tx)", "-"),
        ],
        vec![
            TokenRow::new("itemActiveBg", "选中日期高亮背景色", "Color", "#E6F4FF / #1677FF"),
            TokenRow::new("fullBg", "日历面板背景色", "Color", "colorBgContainer"),
        ],
    )
}

fn doc_card(meta: &ComponentMeta, s: &GalleryState, theme: &AntTheme) -> El {
    let d1 = col()
        .gap(12.0)
        .child(
            Card::new()
                .key("card-doc-std")
                .title("Default size card")
                .extra(Link::new("More").build(theme))
                .hoverable(true)
                .child(text("Card content · 56px 头部高度与 24px 标准内边距").font(theme.font_base()).color(theme.color_text))
                .child(text("Card content · 支持标题文字选中与 hoverable 阴影抬升").font(theme.font_base()).color(theme.color_text_secondary))
                .build(theme),
        )
        .child(
            Card::new()
                .key("card-doc-sm")
                .size(ComponentSize::Small)
                .title("Small size card")
                .extra(Link::new("More").build(theme))
                .child(text("Small card · 38px 头部高度与 12px 紧凑内边距").font(theme.font_base()).color(theme.color_text_secondary))
                .build(theme),
        );

    let d2 = col()
        .gap(10.0)
        .child(
            Switch::new("card-load-sw", s.card_loading)
                .checked_children("Loading")
                .unchecked_children("Loaded")
                .label("切换卡片骨架态")
                .on_change(|st: &mut GalleryState| st.card_loading = !st.card_loading)
                .build(theme),
        )
        .child(
            Card::new()
                .key("card-doc-meta")
                .loading(s.card_loading)
                .action(AntIcon::new(&icons::SETTING).size(15.0).color(theme.color_text_tertiary).build(theme))
                .action(AntIcon::new(&icons::EDIT).size(15.0).color(theme.color_text_tertiary).build(theme))
                .action(AntIcon::new(&icons::ELLIPSIS).size(15.0).color(theme.color_text_tertiary).build(theme))
                .child(
                    CardMeta::new("Ant Design Rune Card")
                        .avatar(Avatar::text("AD").bg(theme.primary.base).build(theme))
                        .description("This is the description with equal-width divided action bar.")
                        .build(theme),
                )
                .build(theme),
        );

    render_doc_page(
        meta,
        s,
        theme,
        true,
        vec![
            CodeBoxSpec::new("card-basic", "典型尺寸卡片与悬停抬升", "展示标准卡片（56px 头部 / 24px 内边距）与小尺寸卡片（38px / 12px），标题支持选中复制。", "Card::new().title(\"Default size card\").hoverable(true).child(body).build(&theme)", d1),
            CodeBoxSpec::new("card-meta", "预加载骨架与 CardMeta 操作栏", "切换开关预览 loading 骨架态，底部 .action(...) 严格等宽均分并带 12px 留白分割线。", "Card::new().loading(s.loading).action(icon).child(CardMeta::new(\"Title\").build(&theme)).build(&theme)", d2),
        ],
        vec![
            ApiRow::new("size", "卡片尺寸（Middle: 56px/24px | Small: 38px/12px）", "ComponentSize", "Middle"),
            ApiRow::new("variant", "卡片边框形态", "Variant (Outlined | Borderless)", "Outlined"),
            ApiRow::new("hoverable / loading", "悬停阴影 / 内容骨架加载态", "bool", "false"),
            ApiRow::new("action", "向底部等宽操作栏追加操作节点", "El", "-"),
        ],
        vec![
            TokenRow::new("headerHeight / SM", "标准 / 小号卡片头部最小高度", "f32", "56.0 / 38.0"),
            TokenRow::new("bodyPadding / SM", "标准 / 小号卡片内容内边距", "f32", "24.0 / 12.0"),
        ],
    )
}

fn doc_carousel(meta: &ComponentMeta, s: &GalleryState, theme: &AntTheme) -> El {
    let slide = |txt: &'static str, bg: Color| {
        el().fill(bg)
            .center()
            .child(text(txt).font(TextStyle::new(22.0, 600.0)).color(Color::WHITE))
    };
    let demo = Carousel::new(
        "car-doc-main",
        s.carousel_idx,
        vec![
            slide("1 · Ant Design v6 Token Engine", theme.primary.base),
            slide("2 · Native WGPU DX12 / Metal / Vulkan", hex(0x364D79)),
            slide("3 · Zero Virtual-DOM Reconciliation", theme.success.base),
            slide("4 · Full AccessKit ARIA Tree", PresetColor::Purple.seed()),
        ],
    )
    .height(160.0)
    .on_change(|st: &mut GalleryState, idx, _| st.carousel_idx = idx)
    .build(theme);

    render_doc_page(
        meta,
        s,
        theme,
        false,
        vec![CodeBoxSpec::new("car-basic", "基本轮播与指示点切换", "圆角裁剪视口内点击左右边缘箭头或底部 16px → 24px 白色胶囊指示条平滑切换幻灯片。", "Carousel::new(\"car\", s.idx, slides).height(160.0).on_change(|st, i, _| st.idx = i).build(&theme)", demo)],
        vec![
            ApiRow::new("height", "走马灯视口像素高度", "f32", "160.0"),
            ApiRow::new("on_change", "切换面板索引回调", "Fn(&mut S, usize, &mut Tx)", "-"),
        ],
        vec![
            TokenRow::new("dotWidth / dotActiveWidth", "未激活 / 激活指示条宽度", "f32", "16.0 / 24.0"),
            TokenRow::new("dotHeight / dotOffset", "指示条高度与底部偏移", "f32", "3.0 / 12.0"),
        ],
    )
}

fn doc_collapse(meta: &ComponentMeta, s: &GalleryState, theme: &AntTheme) -> El {
    let panels = || {
        vec![
            CollapsePanel::new("1", "This is panel header 1", text("A dog is a type of domesticated animal. Known for its loyalty and faithfulness.").font(theme.font_base()).color(theme.color_text_secondary).wrap())
                .extra(AntIcon::new(&icons::SETTING).size(14.0).color(theme.color_text_tertiary).build(theme)),
            CollapsePanel::new("2", "This is panel header 2", text("SeedToken -> MapToken -> AliasToken -> ComponentTokens deterministic derivation.").font(theme.font_base()).color(theme.color_text_secondary).wrap()),
        ]
    };

    let d1 = Collapse::new("col-doc-bdr", s.collapse_keys.clone(), panels())
        .on_toggle(|st: &mut GalleryState, k, _| {
            if let Some(p) = st.collapse_keys.iter().position(|x| x == k) {
                st.collapse_keys.remove(p);
            } else {
                st.collapse_keys.push(k.to_owned());
            }
        })
        .build(theme);

    let d2 = Collapse::new("col-doc-gh", s.collapse_keys.clone(), panels())
        .ghost(true)
        .on_toggle(|st: &mut GalleryState, k, _| {
            if let Some(p) = st.collapse_keys.iter().position(|x| x == k) {
                st.collapse_keys.remove(p);
            } else {
                st.collapse_keys.push(k.to_owned());
            }
        })
        .build(theme);

    render_doc_page(
        meta,
        s,
        theme,
        true,
        vec![
            CodeBoxSpec::new("col-basic", "折叠面板 (支持多面板同时展开)", "12px 16px 头部与 colorFillAlter 底色，展开时 RIGHT 箭头顺时针旋转 90°，并自动同步 aria-expanded。", "Collapse::new(\"col\", s.keys.clone(), panels).on_toggle(...).build(&theme)", d1),
            CodeBoxSpec::new("col-ghost", "幽灵折叠面板 (ghost)", "透明背景且无外边框与分隔线，适合嵌入卡片或侧栏内部。", "Collapse::new(\"col-gh\", s.keys.clone(), panels).ghost(true).build(&theme)", d2),
        ],
        vec![
            ApiRow::new("bordered / ghost", "是否带边框 / 是否透明无边框幽灵态", "bool", "true / false"),
            ApiRow::new("CollapsePanel::extra", "面板头部右侧附加操作节点", "Option<El>", "None"),
            ApiRow::new("on_toggle", "点击面板头部的展开/收起回调", "Fn(&mut S, &str, &mut Tx)", "-"),
        ],
        vec![
            TokenRow::new("headerBg", "折叠头部填充色", "Color", "colorFillAlter (#FAFAFA)"),
            TokenRow::new("headerPadding / contentPadding", "头部与内容区域内边距", "String", "12px 16px / 16px"),
        ],
    )
}

fn doc_descriptions(meta: &ComponentMeta, s: &GalleryState, theme: &AntTheme) -> El {
    let d1 = Descriptions::new(vec![
        DescriptionItem::text("Product", "Cloud Database", theme),
        DescriptionItem::text("Billing Mode", "Prepaid", theme),
        DescriptionItem::text("Automatic Renewal", "YES", theme),
        DescriptionItem::custom("Status", Badge::status(BadgeStatus::Processing, "Running").build(theme)),
        DescriptionItem::text("Negotiated Amount", "$80.00", theme),
        DescriptionItem::text("Official Receipts", "$60.00", theme),
    ])
    .title("User Info · 带边框描述列表")
    .column(2)
    .bordered(true)
    .build(theme);

    let d2 = Descriptions::new(vec![
        DescriptionItem::text("UserName", "Zhou Maomao", theme),
        DescriptionItem::text("Telephone", "1810000000", theme),
        DescriptionItem::text("Live", "Hangzhou, Zhejiang", theme),
        DescriptionItem::text("Remark", "empty", theme),
        DescriptionItem::text("Address", "No. 18, Wantang Road, Xihu District", theme),
    ])
    .title("Basic · 无边框等宽描述列表")
    .column(3)
    .build(theme);

    render_doc_page(
        meta,
        s,
        theme,
        false,
        vec![
            CodeBoxSpec::new("desc-bordered", "带边框的多列详情描述表", "colorFillAlter 标签列与 1px 内网格线，所有列严格等宽（零 flex-basis），全表支持鼠标拖拽划选复制。", "Descriptions::new(items).title(\"User Info\").column(2).bordered(true).build(&theme)", d1),
            CodeBoxSpec::new("desc-basic", "基本无边框描述列表", "自动附加标签冒号并保持三列均分对齐，适合轻量信息摘要展示。", "Descriptions::new(items).title(\"Basic\").column(3).build(&theme)", d2),
        ],
        vec![
            ApiRow::new("title / extra", "描述列表标题与右上角附加操作", "Option<String> / Option<El>", "None"),
            ApiRow::new("column", "一行的 DescriptionItems 数量 (1..=6)", "usize", "3"),
            ApiRow::new("bordered", "是否展示灰底标签列与网格边框", "bool", "false"),
        ],
        vec![
            TokenRow::new("labelBg", "带边框模式下左侧标签背景色", "Color", "colorFillAlter (#FAFAFA)"),
            TokenRow::new("labelColor", "无边框模式下标签文字颜色", "Color", "colorTextTertiary"),
        ],
    )
}

fn doc_empty(meta: &ComponentMeta, s: &GalleryState, theme: &AntTheme) -> El {
    let d1 = Empty::new().build(theme);
    let d2 = Empty::new()
        .simple(true)
        .description("暂无已部署应用")
        .footer(
            Button::new("Create Now")
                .key("emp-create-btn")
                .primary()
                .on_press(|st: &mut GalleryState| st.messages.success("已发起创建引导"))
                .build(theme),
        )
        .build(theme);

    render_doc_page(
        meta,
        s,
        theme,
        true,
        vec![
            CodeBoxSpec::new("emp-basic", "基本空状态矢量插画", "内置官方 Ant Design Light/Dark 自适应 EMPTY_DEFAULT 矢量插画（120×100）。", "Empty::new().build(&theme)", d1),
            CodeBoxSpec::new("emp-footer", "简约插画与引导创建行动点", "启用 simple(true) 切换官方 EMPTY_SIMPLE 插画，并通过 .footer(...) 附加主按钮。", "Empty::new().simple(true).description(\"暂无应用\").footer(btn).build(&theme)", d2),
        ],
        vec![
            ApiRow::new("description", "自定义空状态描述文案（支持划选）", "impl Into<String>", "\"No Data\""),
            ApiRow::new("simple", "切换官方简约插画与紧凑间距", "bool", "false"),
            ApiRow::new("footer", "底部附加引导操作节点（16px 间距）", "Option<El>", "None"),
        ],
        vec![
            TokenRow::new("emptyImgHeight / MD", "默认 / 简约空状态插画高度", "f32", "100.0 / 41.0"),
            TokenRow::new("colorTextDescription", "空状态说明文本颜色", "Color", "rgba(0,0,0,0.45)"),
        ],
    )
}

fn doc_image(meta: &ComponentMeta, s: &GalleryState, theme: &AntTheme, layer: &mut OverlayLayer) -> El {
    let demo = row()
        .gap(18.0)
        .center_y()
        .child(
            AntImage::new("img-doc-main", "Ant Design Preview")
                .size(200.0, 132.0)
                .preview_open(s.image_preview, s.image_zoom)
                .on_open(|st: &mut GalleryState| {
                    st.image_preview = true;
                    st.image_zoom = 1.0;
                })
                .on_close(|st: &mut GalleryState, _| st.image_preview = false)
                .on_zoom(|st: &mut GalleryState, z, _| st.image_zoom = z)
                .build(theme, layer),
        )
        .child(Text::new("悬停显示深色预览遮罩，点击打开全屏灯箱并支持缩放、旋转与 Escape 快捷关闭").secondary().build(theme));

    render_doc_page(
        meta,
        s,
        theme,
        false,
        vec![CodeBoxSpec::new("img-preview", "图片灯箱预览与缩放控制", "点击缩略图在 OverlayLayer::modals 中打开全屏深色灯箱，提供缩放、旋转与关闭工具栏。", "AntImage::new(\"img\", \"Preview\").size(200.0, 132.0).preview_open(s.open, s.zoom).build(&theme, &mut layer)", demo)],
        vec![
            ApiRow::new("size(w, h)", "缩略图显示宽高", "(f32, f32)", "(180.0, 120.0)"),
            ApiRow::new("preview_open(open, zoom)", "控制灯箱打开状态与缩放倍率 (0.5..=3.0)", "(bool, f32)", "(false, 1.0)"),
            ApiRow::new("on_open / on_close / on_zoom", "打开、关闭与缩放倍率变更回调", "Fn(&mut S, ...)", "-"),
        ],
        vec![
            TokenRow::new("colorBgMask", "全屏预览遮罩底色", "Color", "rgba(0,0,0,0.45)"),
            TokenRow::new("previewOperationColor", "工具栏操作图标颜色", "Color", "rgba(255,255,255,0.65)"),
        ],
    )
}

fn doc_list(meta: &ComponentMeta, s: &GalleryState, theme: &AntTheme) -> El {
    let demo = List::new(vec![
        ListItem::new("Ant Design Title 1")
            .avatar(Avatar::text("A").bg(theme.primary.base).build(theme))
            .description("Ant Design, a design language for background applications, is refined by Ant UED Team.")
            .action(Link::new("edit").build(theme))
            .action(Link::new("more").build(theme)),
        ListItem::new("Ant Design Title 2")
            .avatar(Avatar::text("R").bg(theme.success.base).build(theme))
            .description("Native GPU rendering on anomalyco/rune with zero CSS-in-JS runtime overhead.")
            .action(Link::new("edit").build(theme))
            .action(Link::new("more").build(theme)),
    ])
    .header(text("Header · 标准信息列表").font(theme.font_strong()).color(theme.color_text))
    .footer(text("Footer · 共 2 条记录").font(theme.font_sm()).color(theme.color_text_tertiary))
    .bordered(true)
    .build(theme);

    render_doc_page(
        meta,
        s,
        theme,
        false,
        vec![CodeBoxSpec::new("list-meta", "带头像、描述与操作列的列表", "内置 List.Item.Meta 布局结构及首尾区块。", "List::new(items).header(hdr).footer(ftr).bordered(true).build(&theme)", demo)],
        vec![
            ApiRow::new("bordered / split", "是否绘制外边框 / 是否绘制行间分割线", "bool", "false / true"),
            ApiRow::new("size", "列表内边距尺寸", "ComponentSize", "Middle"),
        ],
        vec![TokenRow::new("item_padding", "Middle 标准行内边距", "(f32, f32)", "(24.0, 12.0)")],
    )
}

fn doc_listy(meta: &ComponentMeta, s: &GalleryState, theme: &AntTheme) -> El {
    let demo = Listy::<GalleryState>::new(
        "listy-doc-10k",
        10_000,
        34.0,
        204.0,
        |_, idx| format!("vrow-{idx}").into(),
        |st, idx| {
            let th = st.theme();
            row()
                .w_full()
                .h(34.0)
                .px(16.0)
                .center_y()
                .justify_between()
                .border_sides([0.0, 0.0, 1.0, 0.0], th.color_border_secondary)
                .child(text(format!("Virtualized GPU Row #{idx:05}")).font(th.font_base()).color(th.color_text))
                .child(Tag::new(if idx % 2 == 0 { "60 FPS" } else { "120 FPS" }).color(TagColor::Success).bordered(false).build(&th))
        },
    )
    .build(theme);

    render_doc_page(
        meta,
        s,
        theme,
        false,
        vec![CodeBoxSpec::new("listy-10k", "10,000 行 GPU 虚拟滚动长列表", "仅实例化可视视口高度（204px）内的约 7 行节点，支持滚轮顺滑浏览万级数据集。", "Listy::<State>::new(\"listy\", 10_000, 34.0, 204.0, row_key, render_row).build(&theme)", demo).ribbon("6.0.0")],
        vec![
            ApiRow::new("count", "虚拟总行数", "usize", "-"),
            ApiRow::new("row_height / viewport_height", "固定行高与滚动视口高度", "f32", "-"),
        ],
        vec![TokenRow::new("border_radius_lg", "虚拟视口容器圆角", "f32", "8.0")],
    )
}
