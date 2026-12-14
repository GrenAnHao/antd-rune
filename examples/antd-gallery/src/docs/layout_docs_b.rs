//! Dedicated 1:1 Official Ant Design v6 docs for Layout Part B (`masonry`, `space`, `splitter`).

use std::cell::RefCell;

use antd_rune::icons;
use antd_rune::prelude::*;
use rune::{El, col, el, row, text};

use crate::catalog::ComponentMeta;
use crate::code_box::{ApiRow, CodeBoxSpec, TokenRow, render_doc_page};
use crate::state::GalleryState;

thread_local! {
    static MASONRY_DYNAMIC_ITEMS: RefCell<Vec<(usize, f32)>> = RefCell::new(vec![
        (1, 72.0), (2, 110.0), (3, 60.0), (4, 96.0), (5, 80.0), (6, 120.0),
    ]);
    static MASONRY_NEXT_ID: RefCell<usize> = const { RefCell::new(7) };
    static MASONRY_COLS: RefCell<usize> = const { RefCell::new(3) };
    static SPACE_CUSTOM_GAP: RefCell<f32> = const { RefCell::new(16.0) };
}

pub fn doc_masonry(meta: &ComponentMeta, s: &GalleryState, theme: &AntTheme) -> El {
    let dyn_items = MASONRY_DYNAMIC_ITEMS.with(|c| c.borrow().clone());
    let dyn_cols = MASONRY_COLS.with(|c| *c.borrow());

    // 1. Official balanced shortest-column demo (demo/basic.tsx)
    let official_heights: [(f32, &str); 12] = [
        (110.0, "Card 1 · 110px"),
        (54.0, "Card 2 · 54px"),
        (86.0, "Card 3 · 86px"),
        (68.0, "Card 4 · 68px"),
        (98.0, "Card 5 · 98px"),
        (118.0, "Card 6 · 118px"),
        (76.0, "Card 7 · 76px"),
        (58.0, "Card 8 · 58px"),
        (92.0, "Card 9 · 92px"),
        (64.0, "Card 10 · 64px"),
        (104.0, "Card 11 · 104px"),
        (72.0, "Card 12 · 72px"),
    ];
    let palette = [theme.primary.bg, theme.success.bg, theme.warning.bg, theme.info.bg];
    let mut m_basic = Masonry::new(4).key("mas-basic-4").gutter(12.0);
    for (i, (h, lbl)) in official_heights.into_iter().enumerate() {
        m_basic = m_basic.item_with_height(
            el().key(format!("mas-tile-{i}"))
                .w_full()
                .h(h)
                .radius(theme.border_radius_lg)
                .fill(palette[i % palette.len()])
                .border(1.0, theme.color_border_secondary)
                .center()
                .child(text(lbl).font(theme.font_strong()).color(theme.color_text)),
            h,
        );
    }

    // 2. Responsive columns (demo/responsive.tsx)
    let mut m_resp = Masonry::new(3)
        .key("mas-resp")
        .responsive_columns(1, 2, 3, 4, 4)
        .gutter_xy(12.0, 12.0);
    let active_cols = m_resp.resolve_columns(theme);
    for i in 0..8usize {
        let h = [62.0, 96.0, 74.0, 108.0][i % 4];
        m_resp = m_resp.item_with_height(
            el().key(format!("mas-rtile-{i}"))
                .w_full()
                .h(h)
                .radius(theme.border_radius)
                .fill(theme.color_fill_quaternary)
                .border(1.0, theme.color_border_secondary)
                .center()
                .child(text(format!("#{} ({:.0}px)", i + 1, h)).font(theme.font_base()).color(theme.color_text)),
            h,
        );
    }
    let d_resp = col()
        .w_full()
        .gap(10.0)
        .child(Text::new(format!("当前视口 {:.0}px → 自动匹配 {} 列瀑布流 (xs:1 sm:2 md:3 lg:4)", theme.screens().width, active_cols)).secondary().build(theme))
        .child(m_resp.build(theme));

    // 3. Dynamic Add / Remove / Column Switch (demo/dynamic.tsx)
    let mut m_dyn = Masonry::new(dyn_cols).key("mas-dyn").gutter(10.0);
    for (id, h) in &dyn_items {
        let rm_id = *id;
        m_dyn = m_dyn.item_with_height(
            col()
                .key(format!("mas-dyn-{id}"))
                .w_full()
                .h(*h)
                .padding(10.0)
                .radius(theme.border_radius)
                .fill(theme.color_bg_container)
                .border(1.0, theme.color_border_secondary)
                .justify_between()
                .child(
                    row()
                        .w_full()
                        .justify_between()
                        .center_y()
                        .child(text(format!("Item #{id}")).font(theme.font_strong()).color(theme.color_text))
                        .child(
                            Button::icon_only(&icons::CLOSE)
                                .key(format!("mas-rm-{id}"))
                                .text_btn()
                                .size(ComponentSize::Small)
                                .tooltip("移除卡片")
                                .on_press(move |_st: &mut GalleryState| {
                                    MASONRY_DYNAMIC_ITEMS.with(|c| {
                                        let mut v = c.borrow_mut();
                                        if v.len() > 1 {
                                            v.retain(|(x, _)| *x != rm_id);
                                        }
                                    });
                                })
                                .build(theme),
                        ),
                )
                .child(Text::new(format!("{:.0}px", h)).secondary().build(theme)),
            *h,
        );
    }
    let d_dyn = col()
        .w_full()
        .gap(12.0)
        .child(
            row()
                .flex_wrap()
                .gap(8.0)
                .center_y()
                .child(
                    Button::new("新增随机高度卡片")
                        .key("mas-add-btn")
                        .primary()
                        .size(ComponentSize::Small)
                        .icon(&icons::PLUS)
                        .on_press(|_st: &mut GalleryState| {
                            let next_id = MASONRY_NEXT_ID.with(|c| {
                                let mut n = c.borrow_mut();
                                let cur = *n;
                                *n += 1;
                                cur
                            });
                            let h = [68.0, 96.0, 124.0, 82.0, 108.0][next_id % 5];
                            MASONRY_DYNAMIC_ITEMS.with(|c| c.borrow_mut().push((next_id, h)));
                        })
                        .build(theme),
                )
                .child(
                    Segmented::new(
                        "mas-col-seg",
                        vec![
                            SegmentedOption::new("2", "2 列"),
                            SegmentedOption::new("3", "3 列"),
                            SegmentedOption::new("4", "4 列"),
                        ],
                        dyn_cols.to_string(),
                    )
                    .size(ComponentSize::Small)
                    .on_change(|_st: &mut GalleryState, v, _| {
                        if let Ok(n) = v.parse::<usize>() {
                            MASONRY_COLS.with(|c| *c.borrow_mut() = n);
                        }
                    })
                    .build(theme),
                ),
        )
        .child(m_dyn.build(theme));

    render_doc_page(
        meta,
        s,
        theme,
        false,
        vec![
            CodeBoxSpec::new("masonry-basic", "不等高最短列平衡瀑布流", "通过 item_with_height(el, h) 自动将卡片分配至当前累计高度最短的列，彻底消除传统网格行高留白。", "Masonry::new(4).gutter(12.0).item_with_height(card, 110.0).build(&theme)", m_basic.build(theme)).ribbon("6.0.0"),
            CodeBoxSpec::new("masonry-responsive", "响应式列数 (responsive_columns)", "根据当前窗口断点自动调整列数 (xs=1 / sm=2 / md=3 / lg=4)。", "Masonry::new(3).responsive_columns(1, 2, 3, 4, 4).gutter_xy(12.0, 12.0).build(&theme)", d_resp),
            CodeBoxSpec::new("masonry-dynamic", "动态增删与列数切换", "点击新增、删除或切换列数，瀑布流即时重新平衡每列累计高度。", "Masonry::new(cols).gutter(10.0).item_with_height(card, h).build(&theme)", d_dyn),
        ],
        vec![
            ApiRow::new("Masonry::new(columns)", "默认瀑布流列数", "usize", "3"),
            ApiRow::new("responsive_columns", "xs / sm / md / lg / xl 响应式列数配置", "(usize, usize, usize, usize, usize)", "None"),
            ApiRow::new("gutter / gutter_xy", "统一或独立水平/垂直像素间距", "f32 / (f32, f32)", "16.0"),
            ApiRow::new("item_with_height / item_in_column", "按高度最短列平衡分配或指定固定列", "(El, f32) / (El, usize, f32)", "-"),
        ],
        vec![TokenRow::new("padding", "默认卡片间距", "f32", "16.0")],
    )
}

pub fn doc_space(meta: &ComponentMeta, s: &GalleryState, theme: &AntTheme) -> El {
    let custom_gap = SPACE_CUSTOM_GAP.with(|c| *c.borrow());
    let gap = match s.space_size.as_str() {
        "Small" => FlexGap::Small,
        "Large" => FlexGap::Large,
        "Custom" => FlexGap::Px(custom_gap),
        _ => FlexGap::Middle,
    };

    // 1. Basic & Size + Custom Slider
    let d_size = col()
        .w_full()
        .gap(12.0)
        .child(
            RadioGroup::new(
                "space-sz-rg",
                vec![
                    ChoiceOption::new("Small", "Small"),
                    ChoiceOption::new("Middle", "Middle"),
                    ChoiceOption::new("Large", "Large"),
                    ChoiceOption::new("Custom", "Custom"),
                ],
                s.space_size.clone(),
            )
            .option_type(RadioOptionType::Button)
            .on_change(|st: &mut GalleryState, v, _| st.space_size = v.to_owned())
            .build(theme),
        )
        .children((s.space_size == "Custom").then(|| {
            Slider::new("space-gap-sl", custom_gap)
                .range(0.0, 48.0)
                .step(2.0)
                .on_change(|_st: &mut GalleryState, v, _| SPACE_CUSTOM_GAP.with(|c| *c.borrow_mut() = v))
                .build(theme)
        }))
        .child(
            Space::new()
                .size(gap)
                .child(Button::new("Primary").primary().build(theme))
                .child(Button::new("Default").build(theme))
                .child(Button::new("Dashed").dashed().build(theme))
                .child(Button::new("Link").link_btn().build(theme))
                .build(theme),
        );

    // 2. Vertical Space + Align boxes (demo/vertical.tsx + align.tsx)
    let make_align_box = |lbl: &str, al: FlexAlign| {
        el().padding(8.0)
            .radius(theme.border_radius)
            .border(1.0, theme.primary.base)
            .child(
                Space::new()
                    .align(al)
                    .child(Text::new(lbl).build(theme))
                    .child(Button::new("Primary").primary().size(ComponentSize::Small).build(theme))
                    .child(el().px(10.0).py(16.0).radius(4.0).fill(theme.color_fill_tertiary).child(Text::new("Block").secondary().build(theme)))
                    .build(theme),
            )
    };
    let d_align = col()
        .w_full()
        .gap(10.0)
        .child(
            row()
                .flex_wrap()
                .gap(10.0)
                .child(make_align_box("center", FlexAlign::Center))
                .child(make_align_box("start", FlexAlign::Start))
                .child(make_align_box("end", FlexAlign::End)),
        )
        .child(
            Space::new()
                .vertical()
                .size(FlexGap::Small)
                .child(Alert::new("垂直间距子项 1").alert_type(AlertType::Info).build(theme))
                .child(Alert::new("垂直间距子项 2").success().build(theme))
                .build(theme),
        );

    // 3. Wrap + Separator (demo/wrap.tsx + separator.tsx)
    let d_wrap_sep = col()
        .w_full()
        .gap(14.0)
        .child(
            Space::new()
                .size_xy(FlexGap::Small, FlexGap::Px(12.0))
                .wrap(true)
                .children((1..=12).map(|i| Button::new(format!("Btn {i}")).size(ComponentSize::Small).build(theme)))
                .build(theme),
        )
        .child(
            Space::new()
                .split(true)
                .child(Link::new("Link A").on_press(|st: &mut GalleryState| st.messages.info("点击 Link A")).build(theme))
                .child(Link::new("Link B").on_press(|st: &mut GalleryState| st.messages.info("点击 Link B")).build(theme))
                .child(Link::new("Link C").on_press(|st: &mut GalleryState| st.messages.info("点击 Link C")).build(theme))
                .build(theme),
        );

    // 4. SpaceCompact horizontal + vertical + SpaceAddon (5.29.0)
    let r = theme.border_radius;
    let d_compact = col()
        .w_full()
        .gap(14.0)
        .child(
            SpaceCompact::new()
                .child(Button::new("拷贝").icon(&icons::COPY).corners([r, 0.0, 0.0, r]).border_sides([1.0, 0.0, 1.0, 1.0]).on_press(|st: &mut GalleryState| st.messages.info("拷贝")).build(theme))
                .child(Button::new("编辑").icon(&icons::EDIT).corners([0.0; 4]).border_sides([1.0, 0.0, 1.0, 1.0]).on_press(|st: &mut GalleryState| st.messages.info("编辑")).build(theme))
                .child(Button::new("导出").primary().icon(&icons::DOWNLOAD).corners([0.0, r, r, 0.0]).on_press(|st: &mut GalleryState| st.messages.success("导出完成")).build(theme))
                .build(theme),
        )
        .child(
            SpaceCompact::new()
                .child(SpaceAddon::new("https://").corners([r, 0.0, 0.0, r]).border_sides([1.0, 0.0, 1.0, 1.0]).build(theme))
                .child(SpaceAddon::new("ant.design").corners([0.0; 4]).border_sides([1.0, 0.0, 1.0, 1.0]).build(theme))
                .child(Button::new("访问").primary().corners([0.0, r, r, 0.0]).on_press(|st: &mut GalleryState| st.messages.info("访问 https://ant.design")).build(theme))
                .build(theme),
        )
        .child(
            SpaceCompact::new()
                .vertical(true)
                .child(Button::new("Button 1").corners([r, r, 0.0, 0.0]).border_sides([1.0, 1.0, 0.0, 1.0]).build(theme))
                .child(Button::new("Button 2").corners([0.0; 4]).border_sides([1.0, 1.0, 0.0, 1.0]).build(theme))
                .child(Button::new("Button 3").corners([0.0, 0.0, r, r]).build(theme))
                .build(theme),
        );

    render_doc_page(
        meta,
        s,
        theme,
        true,
        vec![
            CodeBoxSpec::new("space-basic", "间距尺寸 (Small / Middle / Large / Custom)", "实时切换三档标准间距或使用滑块自由调节像素间距。", "Space::new().size(FlexGap::Middle).child(a).child(b).build(&theme)", d_size),
            CodeBoxSpec::new("space-align", "对齐方式与垂直间距", "支持 start / center / end / baseline 对齐以及 .vertical() 纵向堆叠间距。", "Space::new().align(FlexAlign::Center).child(a).child(b).build(&theme)", d_align),
            CodeBoxSpec::new("space-wrap-sep", "自动换行、双轴间距与分隔符", "开启 wrap(true) 配合 size_xy(h, v) 自动换行，开启 split(true) 自动插入分隔线。", "Space::new().wrap(true).size_xy(FlexGap::Small, FlexGap::Px(12.0)).build(&theme)", d_wrap_sep),
            CodeBoxSpec::new("space-compact", "紧凑组合与 SpaceAddon (水平/垂直)", "零间隙无缝拼接按钮组与 v5.29 SpaceAddon 前置单元格，支持水平与垂直紧凑堆叠。", "SpaceCompact::new().child(SpaceAddon::new(\"https://\").build(&theme)).child(btn).build(&theme)", d_compact).ribbon("5.29.0"),
        ],
        vec![
            ApiRow::new("size / size_xy", "统一间距或 [水平, 垂直] 双轴间距", "FlexGap / (FlexGap, FlexGap)", "Small"),
            ApiRow::new("direction / vertical", "水平或垂直排列方向", "SpaceDirection", "Horizontal"),
            ApiRow::new("align / wrap", "交叉轴对齐 / 水平自动换行", "FlexAlign / bool", "Center / false"),
            ApiRow::new("split / separator_text", "自动插入分割竖线或自定义文本分隔符", "bool / Option<String>", "false / None"),
            ApiRow::new("SpaceCompact / SpaceAddon", "零间隙紧凑容器与前置/后置单元格 (5.29.0)", "Builder", "-"),
        ],
        vec![TokenRow::new("padding_xs / padding / padding_lg", "三档标准间距像素值", "f32", "8 / 16 / 24")],
    )
}
