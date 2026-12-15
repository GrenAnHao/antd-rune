//! Dedicated 1:1 Official Ant Design v6.7.3 Documentation for `Pagination`.

use std::cell::RefCell;

use antd_rune::prelude::*;
use rune::{El, col, el};

use crate::catalog::ComponentMeta;
use crate::code_box::{ApiRow, CodeBoxSpec, TokenRow, render_doc_page};
use crate::state::GalleryState;

thread_local! {
    static PG_CTRL_PAGE: RefCell<usize> = const { RefCell::new(3) };
    static PG_COMP_PAGE: RefCell<usize> = const { RefCell::new(3) };
    static PG_COMP_SIZE: RefCell<usize> = const { RefCell::new(10) };
}

pub fn doc_pagination(
    meta: &ComponentMeta,
    s: &GalleryState,
    theme: &AntTheme,
    layer: &mut OverlayLayer,
) -> El {
    let ctrl_page = PG_CTRL_PAGE.with(|c| *c.borrow());
    let comp_page = PG_COMP_PAGE.with(|c| *c.borrow());
    let comp_size = PG_COMP_SIZE.with(|c| *c.borrow());

    // 1. Basic (basic.tsx)
    let d_basic = Pagination::new("pg-basic", 1, 50).build_with_layer(theme, layer);

    // 2. Align (align.tsx, v5.19.0)
    let d_align = col()
        .w_full()
        .gap(21.0)
        .child(Pagination::new("pg-al-start", 1, 50).align(PaginationAlign::Start).build_with_layer(theme, layer))
        .child(Pagination::new("pg-al-center", 1, 50).align(PaginationAlign::Center).build_with_layer(theme, layer))
        .child(Pagination::new("pg-al-end", 1, 50).align(PaginationAlign::End).build_with_layer(theme, layer));

    // 3. More (more.tsx — defaultCurrent=6, total=500, auto sizeChanger when total > 50)
    let d_more = Pagination::new("pg-more", 6, 500).build_with_layer(theme, layer);

    // 4. Changer (changer.tsx — showSizeChanger normal + disabled)
    let d_changer = col()
        .w_full()
        .gap(21.0)
        .child(
            Pagination::new("pg-changer-1", 3, 500)
                .show_size_changer(true)
                .build_with_layer(theme, layer),
        )
        .child(
            Pagination::new("pg-changer-2", 3, 500)
                .show_size_changer(true)
                .disabled(true)
                .build_with_layer(theme, layer),
        );

    // 5. Jump (jump.tsx — showQuickJumper normal + disabled)
    let d_jump = col()
        .w_full()
        .gap(21.0)
        .child(
            Pagination::new("pg-jump-1", 2, 500)
                .show_quick_jumper(true)
                .build_with_layer(theme, layer),
        )
        .child(
            Pagination::new("pg-jump-2", 2, 500)
                .show_quick_jumper(true)
                .disabled(true)
                .build_with_layer(theme, layer),
        );

    // 6. Mini / Size (mini.tsx — Small + Large groups matching official 8 rows)
    let d_mini = col()
        .w_full()
        .gap(12.0)
        .child(Divider::new().text("Small").orientation(DividerOrientation::Left).build(theme))
        .child(Pagination::new("pg-sm-1", 1, 50).size(ComponentSize::Small).build_with_layer(theme, layer))
        .child(
            Pagination::new("pg-sm-2", 1, 50)
                .size(ComponentSize::Small)
                .show_size_changer(true)
                .show_quick_jumper(true)
                .build_with_layer(theme, layer),
        )
        .child(
            Pagination::new("pg-sm-3", 1, 50)
                .size(ComponentSize::Small)
                .show_total_fn(|t, _| format!("Total {t} items"))
                .build_with_layer(theme, layer),
        )
        .child(
            Pagination::new("pg-sm-4", 1, 50)
                .size(ComponentSize::Small)
                .disabled(true)
                .show_total_fn(|t, _| format!("Total {t} items"))
                .show_size_changer(true)
                .show_quick_jumper(true)
                .build_with_layer(theme, layer),
        )
        .child(Divider::new().text("Large").orientation(DividerOrientation::Left).build(theme))
        .child(Pagination::new("pg-lg-1", 1, 50).size(ComponentSize::Large).build_with_layer(theme, layer))
        .child(
            Pagination::new("pg-lg-2", 1, 50)
                .size(ComponentSize::Large)
                .show_size_changer(true)
                .show_quick_jumper(true)
                .build_with_layer(theme, layer),
        )
        .child(
            Pagination::new("pg-lg-3", 1, 50)
                .size(ComponentSize::Large)
                .show_total_fn(|t, _| format!("Total {t} items"))
                .build_with_layer(theme, layer),
        )
        .child(
            Pagination::new("pg-lg-4", 1, 50)
                .size(ComponentSize::Large)
                .disabled(true)
                .show_total_fn(|t, _| format!("Total {t} items"))
                .show_size_changer(true)
                .show_quick_jumper(true)
                .build_with_layer(theme, layer),
        );

    // 7. Simple (simple.tsx — editable, readOnly, disabled)
    let d_simple = col()
        .w_full()
        .gap(21.0)
        .child(Pagination::new("pg-simple-edit", 2, 50).simple(true).build_with_layer(theme, layer))
        .child(Pagination::new("pg-simple-ro", 2, 50).simple_read_only(true).build_with_layer(theme, layer))
        .child(
            Pagination::new("pg-simple-dis", 2, 50)
                .simple(true)
                .disabled(true)
                .build_with_layer(theme, layer),
        );

    // 8. Controlled (controlled.tsx — controlled current initialized to 3)
    let d_controlled = Pagination::new("pg-ctrl", ctrl_page, 50)
        .on_change(|_st: &mut GalleryState, p, _| PG_CTRL_PAGE.with(|c| *c.borrow_mut() = p))
        .build_with_layer(theme, layer);

    // 9. Total (total.tsx — dynamic range formatting)
    let d_total = col()
        .w_full()
        .gap(21.0)
        .child(
            Pagination::new("pg-tot-1", 1, 85)
                .page_size(20)
                .show_total_fn(|t, _| format!("Total {t} items"))
                .build_with_layer(theme, layer),
        )
        .child(
            Pagination::new("pg-tot-2", 1, 85)
                .page_size(20)
                .show_total_fn(|t, (a, b)| format!("{a}-{b} of {t} items"))
                .build_with_layer(theme, layer),
        );

    // 10. All (all.tsx — total + sizeChanger + quickJumper)
    let d_all = Pagination::new("pg-all-demo", 1, 85)
        .show_size_changer(true)
        .show_quick_jumper(true)
        .show_total_fn(|t, _| format!("Total {t} items"))
        .build_with_layer(theme, layer);

    // 11. itemRender (itemRender.tsx — custom Previous / Next labels)
    let d_item_render = Pagination::new("pg-ir", 1, 500)
        .prev_next_text("Previous", "Next")
        .build_with_layer(theme, layer);

    // 12. Components (components.tsx, v6.6.0 — custom sizeChanger using InputNumber)
    let custom_sc = el().w(100.0).child(
        InputNumber::new("pg-comp-sz", comp_size as f64)
            .min(1.0)
            .precision(0)
            .label("Page Size")
            .on_change(|_st: &mut GalleryState, val, _| {
                let next_sz = (val.round() as usize).max(1);
                PG_COMP_SIZE.with(|c| *c.borrow_mut() = next_sz);
                PG_COMP_PAGE.with(|p| {
                    let cur = *p.borrow();
                    let max_p = 500_usize.div_ceil(next_sz).max(1);
                    if cur > max_p {
                        *p.borrow_mut() = max_p;
                    }
                });
            })
            .build(theme),
    );
    let d_components = Pagination::new("pg-comp", comp_page, 500)
        .page_size(comp_size)
        .show_size_changer(true)
        .custom_size_changer(custom_sc)
        .on_change(|_st: &mut GalleryState, p, _| PG_COMP_PAGE.with(|c| *c.borrow_mut() = p))
        .build_with_layer(theme, layer);

    render_doc_page(
        meta,
        s,
        theme,
        false,
        vec![
            CodeBoxSpec::new("pg-basic", "基本", "基础分页（共 50 条，每页 10 条）。", "Pagination::new(\"pg\", 1, 50).build_with_layer(theme, layer)", d_basic),
            CodeBoxSpec::new("pg-align", "方向", "通过 align 控制分页水平对齐方式（Start / Center / End）。", "Pagination::new(\"pg\", 1, 50).align(PaginationAlign::Center).build_with_layer(theme, layer)", d_align).ribbon("5.19.0"),
            CodeBoxSpec::new("pg-more", "更多", "更多分页，超过 7 页自动折叠为恒定 7 槽位窗口；total 大于 50 时自动展示页数切换器。", "Pagination::new(\"pg\", 6, 500).build_with_layer(theme, layer)", d_more),
            CodeBoxSpec::new("pg-changer", "改变", "点击改变每页显示条目数（下拉选择器）；下方为禁用状态。", "Pagination::new(\"pg\", 3, 500).show_size_changer(true).build_with_layer(theme, layer)", d_changer),
            CodeBoxSpec::new("pg-jump", "跳转", "快速跳转到某一页（支持输入数字后回车或失焦提交，并自动清空输入框）。", "Pagination::new(\"pg\", 2, 500).show_quick_jumper(true).build_with_layer(theme, layer)", d_jump),
            CodeBoxSpec::new("pg-mini", "尺寸", "小号（24px）与大号（40px）尺寸，含组合切换器、总量与禁用态。", "Pagination::new(\"pg\", 1, 50).size(ComponentSize::Small).build_with_layer(theme, layer)", d_mini),
            CodeBoxSpec::new("pg-simple", "简洁", "简单的翻页：支持直接编辑输入页码（↑/↓/回车/失焦）、simple_read_only 只读态及 disabled 禁用态。", "Pagination::new(\"pg\", 2, 50).simple(true).build_with_layer(theme, layer)", d_simple),
            CodeBoxSpec::new("pg-controlled", "受控", "受控的页码，通过 on_change 回调外部驱动 current。", "Pagination::new(\"pg\", current, 50).on_change(...).build_with_layer(theme, layer)", d_controlled),
            CodeBoxSpec::new("pg-total", "总数", "通过传入 show_total_fn 函数显示总共有多少数据以及当前区间 range。", "Pagination::new(\"pg\", 1, 85).page_size(20).show_total_fn(|t, (a, b)| format!(\"{a}-{b} of {t} items\")).build_with_layer(theme, layer)", d_total),
            CodeBoxSpec::new("pg-all", "全部展示", "展示所有配置选项（总条数、每页条数切换器与快速跳转）。", "Pagination::new(\"pg\", 1, 85).show_size_changer(true).show_quick_jumper(true).build_with_layer(theme, layer)", d_all),
            CodeBoxSpec::new("pg-item-render", "上一步和下一步", "修改上一步和下一步为文字链接（对应 Ant Design itemRender）。", "Pagination::new(\"pg\", 1, 500).prev_next_text(\"Previous\", \"Next\").build_with_layer(theme, layer)", d_item_render),
            CodeBoxSpec::new("pg-components", "定制组件", "自定义内部 pageSize 切换器组件（使用 InputNumber 替代默认下拉框）。", "Pagination::new(\"pg\", current, 500).custom_size_changer(custom_el).build_with_layer(theme, layer)", d_components).ribbon("6.6.0"),
        ],
        vec![
            ApiRow::new("align", "对齐方式 (5.19.0)", "PaginationAlign (Start | Center | End)", "Start"),
            ApiRow::new("current / total / page_size", "当前页数 / 数据总数 / 每页条数", "usize", "1 / 0 / 10"),
            ApiRow::new("page_size_options", "指定每页可以显示多少条", "Vec<usize>", "[10, 20, 50, 100]"),
            ApiRow::new("show_size_changer / total_boundary_show_size_changer", "是否展示 pageSize 切换器（默认 total > 50 时自动展示）", "bool / usize", "auto / 50"),
            ApiRow::new("show_quick_jumper / quick_jumper_go_button", "快速跳转至某页 / 显式跳转按钮", "bool / Option<String>", "false / None"),
            ApiRow::new("simple / simple_read_only", "简洁分页模式 / 只读简洁模式", "bool", "false"),
            ApiRow::new("size / responsive", "组件尺寸 (32px / 24px / 40px) / 窄屏自动切换 Small", "ComponentSize / bool", "Middle / false"),
            ApiRow::new("disabled / hide_on_single_page", "禁用分页 / 只有一页时隐藏分页器", "bool", "false"),
            ApiRow::new("show_less_items / show_title", "精简页码窗口 (±3) / 原生悬停提示", "bool", "false / true"),
            ApiRow::new("show_total / show_total_fn", "总量文案或区间回调 (total, (start, end))", "String / Fn", "None"),
            ApiRow::new("prev_next_text / custom_size_changer", "自定义上一页/下一页文案 / 自定义页数切换器组件 (6.6.0)", "(&str, &str) / El", "None"),
            ApiRow::new("on_change / on_page_size_change", "页码或每页条数变化回调", "Fn", "None"),
        ],
        vec![
            TokenRow::new("control_height", "标准页码按钮尺寸 (itemSize)", "f32", "32.0"),
            TokenRow::new("control_height_sm", "小号页码按钮尺寸 (itemSizeSM)", "f32", "24.0"),
            TokenRow::new("control_height_lg", "大号页码按钮尺寸 (itemSizeLG)", "f32", "40.0"),
            TokenRow::new("color_primary", "激活页码描边与文字颜色", "Color", "#1677FF"),
            TokenRow::new("color_bg_container", "激活页码按钮背景色 (itemActiveBg)", "Color", "#FFFFFF / #141414"),
            TokenRow::new("color_fill", "禁用态激活页码背景色 (itemActiveBgDisabled)", "Color", "rgba(..., 0.15/0.18)"),
        ],
    )
}
