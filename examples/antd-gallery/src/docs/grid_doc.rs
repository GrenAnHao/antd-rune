//! Dedicated 1:1 Official Ant Design v6.7.3 `Grid 栅格` documentation page.

use antd_rune::layout::{Breakpoint, Col, ColFlex, Row, active_breakpoints};
use antd_rune::prelude::*;
use rune::{Color, El, col, el, row, text};

use crate::catalog::ComponentMeta;
use crate::code_box::{ApiRow, CodeBoxSpec, TokenRow, render_doc_page};
use crate::docs::{mutate_doc, read_doc};
use crate::state::GalleryState;

#[derive(Clone)]
struct GridDocState {
    gutter_idx: usize,
    v_gutter: f32,
    reversed_order: bool,
}

impl Default for GridDocState {
    fn default() -> Self {
        Self {
            gutter_idx: 2,
            v_gutter: 16.0,
            reversed_order: false,
        }
    }
}

fn grid_box(label: impl Into<String>, bg: Color, h: f32) -> El {
    el().w_full()
        .h(h)
        .center()
        .radius(2.0)
        .fill(bg)
        .child(text(label.into()).font(rune::TextStyle::new(13.0, 500.0)).color(hex(0xFFFFFF)))
}

pub fn render(meta: &ComponentMeta, s: &GalleryState, cx: &UiCtx) -> El {
    doc_grid(meta, s, cx)
}

pub fn doc_grid(meta: &ComponentMeta, s: &GalleryState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let st: GridDocState = read_doc(cx, "state");
    let c_a = theme.primary.base.alpha(0.75);
    let c_b = theme.primary.base;

    // 1. Basic (`demo/basic.tsx`)
    let d_basic = col()
        .gap(8.0)
        .child(Row::new().col(Col::new(24, grid_box("col-24", c_b, 38.0))).build(cx))
        .child(
            Row::new()
                .cols(vec![
                    Col::new(12, grid_box("col-12", c_a, 38.0)),
                    Col::new(12, grid_box("col-12", c_b, 38.0)),
                ])
                .build(cx),
        )
        .child(
            Row::new()
                .cols(vec![
                    Col::new(8, grid_box("col-8", c_a, 38.0)),
                    Col::new(8, grid_box("col-8", c_b, 38.0)),
                    Col::new(8, grid_box("col-8", c_a, 38.0)),
                ])
                .build(cx),
        )
        .child(
            Row::new()
                .cols(vec![
                    Col::new(6, grid_box("col-6", c_a, 38.0)),
                    Col::new(6, grid_box("col-6", c_b, 38.0)),
                    Col::new(6, grid_box("col-6", c_a, 38.0)),
                    Col::new(6, grid_box("col-6", c_b, 38.0)),
                ])
                .build(cx),
        );

    // 2. Gutter (`demo/gutter.tsx`)
    let gutters = [8.0, 16.0, 24.0, 32.0, 48.0];
    let cur_gx = gutters[st.gutter_idx.min(gutters.len() - 1)];
    let d_gutter = col()
        .gap(12.0)
        .child(
            row()
                .flex_wrap()
                .gap(12.0)
                .center_y()
                .child(Text::new(format!("Horizontal Gutter: {cur_gx:.0}px")).strong(true).build(cx))
                .child(
                    Segmented::new(
                        "grid-gx-seg",
                        vec![
                            SegmentedOption::new("0", "8"),
                            SegmentedOption::new("1", "16"),
                            SegmentedOption::new("2", "24"),
                            SegmentedOption::new("3", "32"),
                            SegmentedOption::new("4", "48"),
                        ],
                        st.gutter_idx.to_string(),
                    )
                    .on_change(|gs: &mut GalleryState, val, _| {
                        mutate_doc::<GridDocState>(gs, "grid", "state", |g| {
                            g.gutter_idx = val.parse().unwrap_or(2);
                        });
                    })
                    .build(cx),
                )
                .child(
                    Slider::new("grid-gy-sld", st.v_gutter)
                        .min(0.0)
                        .max(32.0)
                        .width(120.0)
                        .on_change(|gs: &mut GalleryState, v, _| {
                            mutate_doc::<GridDocState>(gs, "grid", "state", |g| g.v_gutter = v);
                        })
                        .build(cx),
                ),
        )
        .child(
            Row::new()
                .gutter(cur_gx, st.v_gutter)
                .cols((0..8).map(|i| Col::new(6, grid_box(format!("col-6 #{i}"), if i % 2 == 0 { c_a } else { c_b }, 36.0))))
                .build(cx),
        )
        .child(
            Row::new()
                .gutter_responsive([8.0, 12.0, 16.0, 24.0, 32.0, 40.0], 8.0)
                .cols((0..4).map(|i| Col::new(6, grid_box(format!("Span #{i}"), c_b, 32.0))))
                .build(cx),
        );

    // 3. Offset & Sort (`demo/offset.tsx`, `demo/sort.tsx`)
    let d_offset = col()
        .gap(8.0)
        .child(
            Row::new()
                .cols(vec![
                    Col::new(8, grid_box("col-8", c_a, 36.0)),
                    Col::new(8, grid_box("col-8 offset-8", c_b, 36.0)).offset(8),
                ])
                .build(cx),
        )
        .child(
            Row::new()
                .cols(vec![
                    Col::new(6, grid_box("col-6 offset-6", c_a, 36.0)).offset(6),
                    Col::new(6, grid_box("col-6 offset-6", c_b, 36.0)).offset(6),
                ])
                .build(cx),
        );

    let d_sort = col()
        .gap(10.0)
        .child(
            row()
                .gap(8.0)
                .center_y()
                .child(
                    Button::new(if st.reversed_order { "Reset order" } else { "Invert order" })
                        .key("grid-order-btn")
                        .size(ComponentSize::Small)
                        .on_press(|gs: &mut GalleryState| {
                            mutate_doc::<GridDocState>(gs, "grid", "state", |g| g.reversed_order = !g.reversed_order);
                        })
                        .build(cx),
                )
                .child(Text::new("Uses Col::push/pull and Col::order").secondary().build(cx)),
        )
        .child(
            Row::new()
                .cols(vec![
                    Col::new(18, grid_box("col-18 push-6", c_a, 36.0)).push(6),
                    Col::new(6, grid_box("col-6 pull-18", c_b, 36.0)).pull(18),
                ])
                .build(cx),
        )
        .child(
            Row::new()
                .cols(vec![
                    Col::new(6, grid_box("1st (order 4)", c_a, 36.0)).order(if st.reversed_order { 4 } else { 1 }),
                    Col::new(6, grid_box("2nd (order 3)", c_b, 36.0)).order(if st.reversed_order { 3 } else { 2 }),
                    Col::new(6, grid_box("3rd (order 2)", c_a, 36.0)).order(if st.reversed_order { 2 } else { 3 }),
                    Col::new(6, grid_box("4th (order 1)", c_b, 36.0)).order(if st.reversed_order { 1 } else { 4 }),
                ])
                .build(cx),
        );

    // 4. Flex Stretch (`demo/flex-stretch.tsx`)
    let d_flex_stretch = col()
        .gap(10.0)
        .child(
            Row::new()
                .gutter(8.0, 0.0)
                .cols(vec![
                    Col::new(0, grid_box("flex 2", c_a, 36.0)).flex(ColFlex::Grow(2.0)),
                    Col::new(0, grid_box("flex 3", c_b, 36.0)).flex(ColFlex::Grow(3.0)),
                ])
                .build(cx),
        )
        .child(
            Row::new()
                .gutter(8.0, 0.0)
                .cols(vec![
                    Col::new(0, grid_box("100px fixed", c_a, 36.0)).flex(ColFlex::Px(100.0)),
                    Col::new(0, grid_box("Fill rest (Auto)", c_b, 36.0)).flex(ColFlex::Auto),
                ])
                .build(cx),
        )
        .child(
            Row::new()
                .gutter(8.0, 0.0)
                .wrap(false)
                .cols(vec![
                    Col::new(0, grid_box("none", c_a, 36.0)).flex(ColFlex::None),
                    Col::new(0, grid_box("Auto wrap(false)", c_b, 36.0)).flex(ColFlex::Auto),
                ])
                .build(cx),
        );

    // 5. Responsive (`demo/responsive.tsx`, `demo/responsive-more.tsx`, `demo/responsive-flex.tsx`)
    let d_responsive = Row::new()
        .gutter(12.0, 12.0)
        .cols(vec![
            Col::new(24, grid_box("xs=24 sm=12 lg=8", c_a, 36.0)).xs(24).sm(12).lg(8),
            Col::new(24, grid_box("xs=24 sm=12 lg=8", c_b, 36.0)).xs(24).sm(12).lg(8),
            Col::new(24, grid_box("xs=24 sm=12 lg=8", c_a, 36.0)).xs(24).sm(12).lg(8),
        ])
        .build(cx);

    // 6. UseBreakpoint (`demo/useBreakpoint.tsx`)
    let bp_list = active_breakpoints(theme);
    let active_bp = theme.breakpoint();
    let d_use_breakpoint = col()
        .gap(10.0)
        .child(
            Text::new(format!(
                "Current Breakpoint: {:?} ({:.0}px)",
                active_bp,
                theme.viewport_width
            ))
            .strong(true)
            .build(cx),
        )
        .child(
            row()
                .flex_wrap()
                .gap(8.0)
                .children(bp_list.into_iter().map(|(tag, on)| {
                    Tag::new(format!("{tag}: {}", if on { "true" } else { "false" }))
                        .preset(if on { PresetColor::Blue } else { PresetColor::Cyan })
                        .build(cx)
                })),
        );
    let _ = Breakpoint::Md;

    let demos = vec![
        CodeBoxSpec::new("grid-basic", "基础栅格 (basic)", "使用单一的一组 Row 和 Col 栅格组件建立 24 栅格基础布局。", "Row::new().cols(vec![Col::new(12, a), Col::new(12, b)]).build(cx)", d_basic),
        CodeBoxSpec::new("grid-gutter", "区块间隔 (gutter)", "通过 gutter(x, y) 与 gutter_responsive 调整栅格行列间隙。", "Row::new().gutter(16.0, 16.0).cols(cols).build(cx)", d_gutter),
        CodeBoxSpec::new("grid-offset-sort", "左右偏移 (offset)", "使用 offset(u8) 将列向右侧偏。", "Col::new(8, box).offset(8)", d_offset),
        CodeBoxSpec::new("grid-sort", "栅格排序与重排 (sort)", "使用 push / pull 以及 flex order 改变列展示顺序。", "Col::new(18, box).push(6)", d_sort),
        CodeBoxSpec::new("grid-flex-stretch", "Flex 填充与固定列 (flex-stretch)", "支持 ColFlex::Px / Auto / Grow 与 Row::wrap(false)。", "Col::new(0, box).flex(ColFlex::Px(100.0))", d_flex_stretch),
        CodeBoxSpec::new("grid-responsive", "响应式布局 (responsive)", "预设 xs / sm / md / lg / xl / xxl 六个断点响应列宽。", "Col::new(24, box).xs(24).sm(12).lg(8)", d_responsive),
        CodeBoxSpec::new("grid-use-breakpoint", "useBreakpoint Hook (useBreakpoint)", "调用 active_breakpoints(theme) 与 theme.screens() 响应视口尺寸。", "active_breakpoints(theme)", d_use_breakpoint),
    ];

    let apis = vec![
        ApiRow::new("Row::gutter / gutter_responsive", "栅格横向及纵向间距", "(f32, f32) / [f32; 6]", "(0, 0)"),
        ApiRow::new("Row::wrap / align", "Flex 行是否换行与垂直对齐", "bool / FlexAlign", "true / Stretch"),
        ApiRow::new("Col::span / offset / push / pull / order", "栅格占位、偏移与顺序控制", "u8 / i32", "0"),
        ApiRow::new("Col::flex", "弹性像素、占比或 Auto 拉伸模式", "Option<ColFlex>", "None"),
        ApiRow::new("Col::xs..xxl", "响应式断点占位", "Option<u8>", "None"),
    ];

    let tokens = vec![
        TokenRow::new("viewport_width", "当前窗口逻辑宽度（用于断点判定）", "f32", "1280.0"),
    ];

    render_doc_page(meta, s, cx, true, demos, apis, tokens)
}
