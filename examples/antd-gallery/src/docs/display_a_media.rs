//! Data Display Part A docs submodule: `empty`, `image`, `list`, `listy`.

use antd_rune::icons;
use antd_rune::prelude::*;
use rune::{Color, El, col, el, row, text};

use crate::catalog::ComponentMeta;
use crate::code_box::{ApiRow, CodeBoxSpec, TokenRow, render_doc_page};
use crate::docs::{mutate_doc, read_doc};
use crate::state::GalleryState;

#[derive(Clone, Debug)]
struct MediaDemoState {
    img_rotation: f32,
    img_failed: bool,
    list_size: ComponentSize,
    list_bordered: bool,
    list_loading: bool,
    list_likes: [u32; 3],
    listy_hoverable: bool,
    listy_bordered: bool,
    listy_picked: Option<usize>,
}

impl Default for MediaDemoState {
    fn default() -> Self {
        Self {
            img_rotation: 0.0,
            img_failed: true,
            list_size: ComponentSize::Middle,
            list_bordered: true,
            list_loading: false,
            list_likes: [156, 89, 214],
            listy_hoverable: true,
            listy_bordered: true,
            listy_picked: None,
        }
    }
}

fn read_m(cx: &UiCtx) -> MediaDemoState {
    read_doc(cx, "state")
}

fn mutate_m(g: &mut GalleryState, slug: &str, f: impl FnOnce(&mut MediaDemoState)) {
    mutate_doc::<MediaDemoState>(g, slug, "state", f);
}

fn labeled_switch(sw: El, label: &str, theme: &AntTheme) -> El {
    row()
        .gap(6.0)
        .center_y()
        .child(sw)
        .child(text(label).font(theme.font_sm()).color(theme.color_text_secondary))
}

pub fn doc_empty(meta: &ComponentMeta, s: &GalleryState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let d_basic = Empty::new().build(cx);
    let d_simple = Empty::new().simple(true).build(cx);

    let custom_art = el()
        .w(68.0)
        .h(68.0)
        .radius(34.0)
        .fill(theme.primary.bg)
        .border(1.0, theme.primary.border)
        .center()
        .child(AntIcon::new(&icons::INBOX).size(32.0).color(theme.primary.base).build(cx));
    let d_custom = Empty::new()
        .image(custom_art)
        .description("Customize Description · 暂无已部署应用")
        .footer(
            Button::new("Create Now")
                .key("emp-create-btn")
                .primary()
                .on_press(|g: &mut GalleryState| g.feedback.message.success("已发起创建应用引导"))
                .build(cx),
        )
        .build(cx);

    let d_no_desc = Empty::new().no_description().build(cx);

    render_doc_page(
        meta,
        s,
        cx,
        true,
        vec![
            CodeBoxSpec::new("emp-basic", "基本空状态矢量插画", "内置官方 Ant Design Light/Dark 自适应 EMPTY_DEFAULT 矢量插画（120×100）。", "Empty::new().build(&theme)", d_basic),
            CodeBoxSpec::new("emp-simple", "选择图片 (Empty::simple)", "切换官方简约插画 EMPTY_SIMPLE（64×41）与紧凑垂直留白。", "Empty::new().simple(true).build(&theme)", d_simple),
            CodeBoxSpec::new("emp-custom", "自定义插画、描述与操作按钮", "通过 .image(...) 替换插画，并附加 .footer(...) 主操作按钮。", "Empty::new().image(custom_el).description(\"暂无应用\").footer(btn).build(&theme)", d_custom),
            CodeBoxSpec::new("emp-no-desc", "无描述 (no_description)", "对应官方 description={false}，仅保留居中空状态插画。", "Empty::new().no_description().build(&theme)", d_no_desc),
        ],
        vec![
            ApiRow::new("description / no_description", "自定义空状态描述文案或隐藏描述", "impl Into<String>", "\"No Data\""),
            ApiRow::new("simple", "切换官方简约插画与紧凑间距", "bool", "false"),
            ApiRow::new("image", "自定义插画/图标节点覆盖默认 SVG", "Option<El>", "None"),
            ApiRow::new("footer", "底部附加引导操作节点（16px 间距）", "Option<El>", "None"),
        ],
        vec![
            TokenRow::new("emptyImgHeight / MD", "默认 / 简约空状态插画高度", "f32", "100.0 / 41.0"),
            TokenRow::new("colorTextDescription", "空状态说明文本颜色", "Color", "rgba(0,0,0,0.45)"),
        ],
    )
}

pub fn doc_image(meta: &ComponentMeta, s: &GalleryState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let st = read_m(cx);

    let d_preview = row()
        .flex_wrap()
        .gap(18.0)
        .center_y()
        .child(
            AntImage::new("img-doc-main", "Ant Design Preview")
                .size(200.0, 132.0)
                .preview_open(s.image_preview, s.image_zoom)
                .rotation(st.img_rotation)
                .on_open(|g: &mut GalleryState| {
                    g.image_preview = true;
                    g.image_zoom = 1.0;
                    mutate_m(g, "image", |d| d.img_rotation = 0.0);
                })
                .on_close(|g: &mut GalleryState, _| g.image_preview = false)
                .on_zoom(|g: &mut GalleryState, z, _| g.image_zoom = z)
                .on_rotate(|g: &mut GalleryState, deg, _| mutate_m(g, "image", |d| d.img_rotation = deg))
                .build(cx),
        )
        .child(
            col()
                .grow(1.0)
                .min_w(0.0)
                .gap(8.0)
                .child(
                    text("悬停显示深色预览遮罩，点击打开全屏灯箱，支持缩放 (50%-300%)、左右 90° 旋转、Escape 关闭与焦点自动归还。")
                        .font(theme.font_base())
                        .color(theme.color_text_secondary)
                        .wrap(),
                )
                .child(
                    Button::new("打开受控预览灯箱")
                        .key("img-open-ctrl")
                        .size(ComponentSize::Small)
                        .on_press(|g: &mut GalleryState| {
                            g.image_preview = true;
                            g.image_zoom = 1.0;
                        })
                        .build(cx),
                ),
        );

    let d_fallback = col()
        .gap(12.0)
        .child(labeled_switch(
            Switch::new("img-fb-sw", st.img_failed)
                .checked_children("Failed")
                .unchecked_children("OK")
                .label("模拟图片加载失败 (fallback)")
                .on_change(|g: &mut GalleryState| mutate_m(g, "image", |d| d.img_failed = !d.img_failed))
                .build(cx),
            "模拟加载失败 (fallback)",
            theme,
        ))
        .child(
            row()
                .flex_wrap()
                .gap(16.0)
                .center_y()
                .child(
                    AntImage::new("img-doc-fb", "Fallback Demo")
                        .size(164.0, 112.0)
                        .fallback(st.img_failed)
                        .fallback_label("Image Load Failed")
                        .build(cx),
                )
                .child(
                    AntImage::new("img-doc-noprev", "Preview Disabled")
                        .size(164.0, 112.0)
                        .preview(false)
                        .gradient(PresetColor::Cyan.seed(), PresetColor::Blue.seed())
                        .build(cx),
                ),
        );

    let d_group = row()
        .flex_wrap()
        .gap(14.0)
        .center_y()
        .child(
            AntImage::new("img-grp-1", "Sunset Shader")
                .size(150.0, 102.0)
                .gradient(PresetColor::Volcano.seed(), PresetColor::Gold.seed())
                .build(cx),
        )
        .child(
            AntImage::new("img-grp-2", "Emerald Mesh")
                .size(150.0, 102.0)
                .gradient(PresetColor::Green.seed(), PresetColor::Cyan.seed())
                .build(cx),
        )
        .child(
            AntImage::new("img-grp-3", "Violet Nebula")
                .size(150.0, 102.0)
                .gradient(PresetColor::Purple.seed(), PresetColor::Magenta.seed())
                .build(cx),
        );

    render_doc_page(
        meta,
        s,
        cx,
        true,
        vec![
            CodeBoxSpec::new("img-preview", "基本用法与受控灯箱预览", "点击缩略图或按钮在 OverlayLayer::modals 中打开全屏灯箱，支持缩放、左右旋转与 Escape 关闭。", "AntImage::new(\"img\", \"Preview\").size(200.0, 132.0).preview_open(s.open, s.zoom).on_zoom(...).on_rotate(...).build(&theme, &mut layer)", d_preview),
            CodeBoxSpec::new("img-fallback", "容错处理 (fallback) 与禁用预览", "图片加载失败时呈现标准占位表面，支持 preview(false) 禁止点击放大。", "AntImage::new(\"fb\", \"Fallback\").fallback(true).build(&theme, &mut layer)", d_fallback),
            CodeBoxSpec::new("img-group", "多图独立预览（非受控回退）", "每张图片省略回调时自带非受控灯箱状态，点击任意缩略图即可独立缩放旋转。", "AntImage::new(\"img-1\", \"Sunset\").gradient(c1, c2).build(&theme, &mut layer)", d_group),
        ],
        vec![
            ApiRow::new("size(w, h)", "缩略图显示宽高", "(f32, f32)", "(180.0, 120.0)"),
            ApiRow::new("preview", "是否开启悬停遮罩与灯箱预览", "bool", "true"),
            ApiRow::new("fallback / fallback_label", "加载失败容错占位与提示文本", "bool / String", "false / \"Image Load Failed\""),
            ApiRow::new("preview_open / rotation", "受控灯箱状态、缩放 (0.5..=3.0) 与旋转角度", "(bool, f32) / f32", "(false, 1.0) / 0.0"),
            ApiRow::new("on_open / on_close / on_zoom / on_rotate", "灯箱交互回调（省略时自动启用非受控回退）", "Fn(&mut S, ...)", "-"),
        ],
        vec![
            TokenRow::new("colorBgMask", "全屏预览遮罩底色", "Color", "rgba(0,0,0,0.45)"),
            TokenRow::new("previewOperationColor", "工具栏操作图标颜色", "Color", "rgba(255,255,255,0.65)"),
            TokenRow::new("previewOperationHoverColor", "工具栏图标悬停高亮色", "Color", "rgba(255,255,255,0.85)"),
        ],
    )
}

pub fn doc_list(meta: &ComponentMeta, s: &GalleryState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let st = read_m(cx);
    let sz_key = match st.list_size {
        ComponentSize::Small => "small",
        ComponentSize::Middle => "middle",
        ComponentSize::Large => "large",
    };

    let d_simple = col()
        .gap(12.0)
        .child(
            row()
                .flex_wrap()
                .gap(12.0)
                .center_y()
                .child(
                    Segmented::new(
                        "list-sz-seg",
                        vec![
                            SegmentedOption::new("small", "Small"),
                            SegmentedOption::new("middle", "Default"),
                            SegmentedOption::new("large", "Large"),
                        ],
                        sz_key,
                    )
                    .on_change(|g: &mut GalleryState, v, _| {
                        mutate_m(g, "list", |d| {
                            d.list_size = match v {
                                "small" => ComponentSize::Small,
                                "large" => ComponentSize::Large,
                                _ => ComponentSize::Middle,
                            };
                        });
                    })
                    .build(cx),
                )
                .child(labeled_switch(Switch::new("list-bdr-sw", st.list_bordered).label("Bordered").on_change(|g: &mut GalleryState| mutate_m(g, "list", |d| d.list_bordered = !d.list_bordered)).build(cx), "Bordered", theme))
                .child(labeled_switch(Switch::new("list-ld-sw", st.list_loading).label("Loading").on_change(|g: &mut GalleryState| mutate_m(g, "list", |d| d.list_loading = !d.list_loading)).build(cx), "Loading", theme)),
        )
        .child(
            List::new(vec![
                ListItem::new("Racing car sprays burning fuel into crowd."),
                ListItem::new("Japanese princess to wed commoner."),
                ListItem::new("Australian walks 100km after outback crash."),
            ])
            .key("list-doc-simple")
            .header(text("Header · 简单列表").font(theme.font_strong()).color(theme.color_text))
            .footer(text("Footer · 共 3 条").font(theme.font_sm()).color(theme.color_text_tertiary))
            .bordered(st.list_bordered)
            .loading(st.list_loading)
            .size(st.list_size)
            .build(cx),
        );

    let d_meta = List::new(vec![
        ListItem::new("Ant Design Title 1")
            .avatar(Avatar::text("A").bg(theme.primary.base).build(cx))
            .description("Ant Design, a design language for background applications, is refined by Ant UED Team.")
            .action(Button::new("edit").key("list-m-e1").link_btn().size(ComponentSize::Small).on_press(|g: &mut GalleryState| g.feedback.message.info("编辑 Title 1")).build(cx))
            .action(Button::new("more").key("list-m-m1").link_btn().size(ComponentSize::Small).on_press(|g: &mut GalleryState| g.feedback.message.info("查看更多 Title 1")).build(cx)),
        ListItem::new("Ant Design Title 2")
            .avatar(Avatar::text("R").bg(theme.success.base).build(cx))
            .description("Native GPU rendering on anomalyco/rune with zero CSS-in-JS runtime overhead.")
            .action(Button::new("edit").key("list-m-e2").link_btn().size(ComponentSize::Small).on_press(|g: &mut GalleryState| g.feedback.message.info("编辑 Title 2")).build(cx))
            .action(Button::new("more").key("list-m-m2").link_btn().size(ComponentSize::Small).on_press(|g: &mut GalleryState| g.feedback.message.info("查看更多 Title 2")).build(cx)),
    ])
    .key("list-doc-meta")
    .header(text("Header · List.Item.Meta 列表").font(theme.font_strong()).color(theme.color_text))
    .bordered(true)
    .build(cx);

    let v_items: Vec<ListItem> = [
        ("Ant Design Part 1", "A design system for enterprise-level GPU applications.", 0usize),
        ("Ant Design Part 2", "Deterministic SeedToken -> MapToken -> AliasToken derivation.", 1usize),
        ("Ant Design Part 3", "Full AccessKit ARIA semantics and zero sticky focus invariants.", 2usize),
    ]
    .into_iter()
    .map(|(title, desc, idx)| {
        let likes = st.list_likes[idx];
        ListItem::new(title)
            .avatar(Avatar::text(format!("P{}", idx + 1)).bg(PresetColor::Geekblue.seed()).build(cx))
            .description(desc)
            .action(
                Button::new(format!("{likes}"))
                    .key(format!("list-v-like-{idx}"))
                    .icon(&icons::LIKE)
                    .text_btn()
                    .size(ComponentSize::Small)
                    .on_press(move |g: &mut GalleryState| mutate_m(g, "list", |d| d.list_likes[idx] += 1))
                    .build(cx),
            )
            .action(
                row()
                    .gap(4.0)
                    .center_y()
                    .child(AntIcon::new(&icons::STAR).size(13.0).color(theme.color_text_tertiary).build(cx))
                    .child(text("42").font(theme.font_sm()).color(theme.color_text_tertiary)),
            )
            .extra(
                el().w(116.0)
                    .h(68.0)
                    .radius(theme.border_radius)
                    .linear_gradient(0.6, &[(0.0, theme.primary.base), (1.0, PresetColor::Cyan.seed())])
                    .center()
                    .child(AntIcon::new(&icons::PICTURE).size(20.0).color(Color::WHITE).build(cx)),
            )
    })
    .collect();

    let d_vertical = List::new(v_items)
        .key("list-doc-vert")
        .item_layout(ListLayout::Vertical)
        .bordered(true)
        .pagination(1, 2, 3)
        .build(cx);

    render_doc_page(
        meta,
        s,
        cx,
        false,
        vec![
            CodeBoxSpec::new("list-simple", "简单列表、尺寸与加载态", "切换 Small / Default / Large 三档密度、外边框以及 Spin 加载遮罩。", "List::new(items).bordered(true).size(ComponentSize::Small).loading(loading).build(&theme)", d_simple),
            CodeBoxSpec::new("list-meta", "基础列表 (Meta + 头像 + 可交互操作)", "展示头像、标题、描述及带分隔竖线的可点击操作链接。", "List::new(items).header(hdr).bordered(true).build(&theme)", d_meta),
            CodeBoxSpec::new("list-vertical", "竖排列表样式与分页 (ListLayout::Vertical)", "支持点赞计数交互、右侧缩略图 extra 以及底部非受控分页切片。", "List::new(items).item_layout(ListLayout::Vertical).pagination(1, 2, 3).build(&theme)", d_vertical),
        ],
        vec![
            ApiRow::new("bordered / split", "是否绘制外边框 / 是否绘制行间分割线", "bool", "false / true"),
            ApiRow::new("item_layout", "列表项排布方向（Horizontal | Vertical）", "ListLayout", "Horizontal"),
            ApiRow::new("size / loading", "列表密度尺寸与加载中遮罩状态", "ComponentSize / bool", "Middle / false"),
            ApiRow::new("pagination", "底部分页配置 (current, page_size, total)", "Option<(usize, usize, usize)>", "None"),
        ],
        vec![
            TokenRow::new("itemPadding / SM / LG", "Middle / Small / Large 列表行内边距", "(f32, f32)", "(24, 12) / (16, 8) / (24, 16)"),
            TokenRow::new("avatarMarginRight", "头像与文本区水平间距", "f32", "16.0"),
        ],
    )
}

pub fn doc_listy(meta: &ComponentMeta, s: &GalleryState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let st = read_m(cx);
    let listy_picked = st.listy_picked;
    let picked_lbl = match st.listy_picked {
        Some(idx) => format!("最近点击虚拟行: #{idx:05}"),
        None => "点击任意虚拟行测试实时交互".into(),
    };

    let d_virtual = col()
        .gap(12.0)
        .child(
            row()
                .flex_wrap()
                .gap(12.0)
                .center_y()
                .child(labeled_switch(Switch::new("listy-hov-sw", st.listy_hoverable).label("rowHoverable").on_change(|g: &mut GalleryState| mutate_m(g, "listy", |d| d.listy_hoverable = !d.listy_hoverable)).build(cx), "rowHoverable", theme))
                .child(labeled_switch(Switch::new("listy-bdr-sw", st.listy_bordered).label("Bordered").on_change(|g: &mut GalleryState| mutate_m(g, "listy", |d| d.listy_bordered = !d.listy_bordered)).build(cx), "Bordered", theme))
                .child(text(picked_lbl).font(theme.font_sm()).color(theme.color_text_secondary)),
        )
        .child(
            Listy::<GalleryState>::new(
                "listy-doc-10k",
                10_000,
                36.0,
                216.0,
                |_, idx| format!("vrow-{idx}").into(),
                move |g, idx| {
                    let th = g.theme();
                    let row_cx = UiCtx::standalone(&th);
                    let is_picked = listy_picked == Some(idx);
                    row()
                        .w_full()
                        .h(36.0)
                        .px(16.0)
                        .center_y()
                        .justify_between()
                        .fill(if is_picked { th.primary.bg } else { Color::TRANSPARENT })
                        .border_sides([0.0, 0.0, 1.0, 0.0], th.color_border_secondary)
                        .cursor(rune::Cursor::Pointer)
                        .on_press(move |g: &mut GalleryState| mutate_m(g, "listy", |d| d.listy_picked = Some(idx)))
                        .child(text(format!("Virtualized GPU Row #{idx:05}")).font(th.font_base()).color(if is_picked { th.primary.base } else { th.color_text }))
                        .child(Tag::new(if idx % 2 == 0 { "60 FPS" } else { "120 FPS" }).color(TagColor::Success).bordered(false).build(&row_cx))
                },
            )
            .row_hoverable(st.listy_hoverable)
            .bordered(st.listy_bordered)
            .header(text("10,000 Rows · 仅挂载可视视口节点").font(theme.font_strong()).color(theme.color_text))
            .build(cx),
        );

    const CONTACTS: [(&str, bool); 9] = [
        ("A", true),
        ("Aaron Baker · Platform", false),
        ("Alice Adams · Design", false),
        ("B", true),
        ("Bella Carter · Core GPU", false),
        ("Brian Diaz · Runtime", false),
        ("C", true),
        ("Chloe Evans · Accessibility", false),
        ("Colin Foster · QA", false),
    ];
    let d_group = Listy::<GalleryState>::new(
        "listy-doc-grp",
        CONTACTS.len(),
        38.0,
        228.0,
        |_, i| format!("grp-r-{i}").into(),
        |g, i| {
            let th = g.theme();
            let (label, is_hdr) = CONTACTS[i];
            if is_hdr {
                row()
                    .w_full()
                    .h(38.0)
                    .px(16.0)
                    .center_y()
                    .fill(th.color_fill_alter)
                    .border_sides([0.0, 0.0, 1.0, 0.0], th.color_border_secondary)
                    .child(text(format!("Group {label}")).font(th.font_strong()).color(th.color_text_secondary))
            } else {
                let row_cx = UiCtx::standalone(&th);
                let initial = &label[..1];
                row()
                    .w_full()
                    .h(38.0)
                    .px(16.0)
                    .gap(10.0)
                    .center_y()
                    .border_sides([0.0, 0.0, 1.0, 0.0], th.color_border_secondary)
                    .child(Avatar::text(initial).size(AvatarSize::Small).bg(th.primary.base).build(&row_cx))
                    .child(text(label).font(th.font_base()).color(th.color_text))
            }
        },
    )
    .row_hoverable(true)
    .bordered(true)
    .build(cx);

    render_doc_page(
        meta,
        s,
        cx,
        false,
        vec![
            CodeBoxSpec::new("listy-10k", "10,000 行 GPU 虚拟滚动与行悬浮开关", "仅实例化可视视口高度内的少量节点，支持 v6.7.0 rowHoverable 行悬浮态切换与行点击反馈。", "Listy::<State>::new(\"listy\", 10_000, 36.0, 216.0, row_key, render_row).row_hoverable(true).build(&theme)", d_virtual).ribbon("6.7.0"),
            CodeBoxSpec::new("listy-group", "分组列表与富内容行", "演示带分组标题行与头像的虚拟化联系人列表。", "Listy::<State>::new(\"listy-grp\", len, 38.0, 228.0, rk, render_row).build(&theme)", d_group),
        ],
        vec![
            ApiRow::new("count", "虚拟总行数", "usize", "-"),
            ApiRow::new("row_height / viewport_height", "固定行高与滚动视口高度", "f32", "-"),
            ApiRow::new("row_hoverable", "列表行是否开启 hover 悬浮高亮 (v6.7.0)", "bool", "true"),
            ApiRow::new("bordered / header / footer", "边框容器与固定首尾栏", "bool / Option<El>", "true / None"),
        ],
        vec![
            TokenRow::new("itemPaddingBlock / Inline", "列表行垂直 / 水平内边距", "f32", "12.0 / 16.0"),
            TokenRow::new("border_radius_lg", "虚拟视口容器圆角", "f32", "8.0"),
        ],
    )
}
