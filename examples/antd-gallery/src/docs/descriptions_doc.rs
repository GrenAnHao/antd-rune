//! Dedicated 1:1 Official Ant Design v6.7.3 `Descriptions 描述列表` documentation page.

use antd_rune::data_display::collapse_desc::{
    DescriptionItem, DescriptionSpan, Descriptions, DescriptionsLayout,
};
use antd_rune::prelude::*;
use rune::{El, col, text};

use crate::catalog::ComponentMeta;
use crate::code_box::{ApiRow, CodeBoxSpec, TokenRow, render_doc_page};
use crate::docs::{mutate_doc, read_doc};
use crate::state::GalleryState;

#[derive(Clone)]
struct DescDocState {
    size: ComponentSize,
}

impl Default for DescDocState {
    fn default() -> Self {
        Self {
            size: ComponentSize::Large,
        }
    }
}

fn multiline_desc(lines: &[&str], theme: &AntTheme) -> El {
    let sel_tint = theme.primary.base.alpha(0.22);
    col().w_full().children(lines.iter().map(|line| {
        text(*line)
            .font(theme.font_base())
            .color(theme.color_text)
            .selectable(true)
            .selection_color(sel_tint)
            .wrap()
    }))
}

pub fn render(meta: &ComponentMeta, s: &GalleryState, cx: &UiCtx) -> El {
    doc_descriptions(meta, s, cx)
}

pub fn doc_descriptions(meta: &ComponentMeta, s: &GalleryState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let st: DescDocState = read_doc(cx, "state");

    let config_info = || {
        multiline_desc(
            &[
                "Data disk type: MongoDB",
                "Database version: 3.4",
                "Package: dds.mongo.mid",
                "Storage space: 10 GB",
                "Replication factor: 3",
                "Region: East China 1",
            ],
            theme,
        )
    };

    // 1. Basic (`demo/basic.tsx`)
    let d_basic = Descriptions::new(vec![
        DescriptionItem::text("UserName", "Zhou Maomao", theme),
        DescriptionItem::text("Telephone", "1810000000", theme),
        DescriptionItem::text("Live", "Hangzhou, Zhejiang", theme),
        DescriptionItem::text("Remark", "empty", theme),
        DescriptionItem::text(
            "Address",
            "No. 18, Wantang Road, Xihu District, Hangzhou, Zhejiang, China",
            theme,
        ),
    ])
    .key("desc-doc-basic")
    .title("User Info")
    .build(cx);

    // 2. Bordered (`demo/border.tsx`)
    let d_bordered = Descriptions::new(vec![
        DescriptionItem::text("Product", "Cloud Database", theme),
        DescriptionItem::text("Billing Mode", "Prepaid", theme),
        DescriptionItem::text("Automatic Renewal", "YES", theme),
        DescriptionItem::text("Order time", "2018-04-24 18:00:00", theme),
        DescriptionItem::text("Usage Time", "2019-04-24 18:00:00", theme).span(2),
        DescriptionItem::custom(
            "Status",
            Badge::status(BadgeStatus::Processing, "Running").build(cx),
        )
        .span(3),
        DescriptionItem::text("Negotiated Amount", "$80.00", theme),
        DescriptionItem::text("Discount", "$20.00", theme),
        DescriptionItem::text("Official Receipts", "$60.00", theme),
        DescriptionItem::custom("Config Info", config_info()),
    ])
    .key("desc-doc-bordered")
    .title("User Info")
    .bordered(true)
    .build(cx);

    // 3. Size (`demo/size.tsx`)
    let d_size = col()
        .gap(24.0)
        .child(
            RadioGroup::new(
                "desc-size-radio",
                vec![
                    ChoiceOption::new("large", "large"),
                    ChoiceOption::new("medium", "medium"),
                    ChoiceOption::new("small", "small"),
                ],
                match st.size {
                    ComponentSize::Large => "large",
                    ComponentSize::Middle => "medium",
                    ComponentSize::Small => "small",
                },
            )
            .on_change(|gs: &mut GalleryState, val, _| {
                mutate_doc::<DescDocState>(gs, "descriptions", "state", |d| {
                    d.size = match val {
                        "small" => ComponentSize::Small,
                        "medium" => ComponentSize::Middle,
                        _ => ComponentSize::Large,
                    };
                });
            })
            .build(cx),
        )
        .child(
            Descriptions::new(vec![
                DescriptionItem::text("Product", "Cloud Database", theme),
                DescriptionItem::text("Billing", "Prepaid", theme),
                DescriptionItem::text("Time", "18:00:00", theme),
                DescriptionItem::text("Amount", "$80.00", theme),
                DescriptionItem::text("Discount", "$20.00", theme),
                DescriptionItem::text("Official", "$60.00", theme),
                DescriptionItem::custom("Config Info", config_info()),
            ])
            .key("desc-doc-size")
            .title("Custom Size")
            .size(st.size)
            .bordered(true)
            .extra(Button::new("Edit").key("desc-size-edit").primary().build(cx))
            .build(cx),
        )
        .child(
            Descriptions::new(vec![
                DescriptionItem::text("Product", "Cloud Database", theme),
                DescriptionItem::text("Billing", "Prepaid", theme),
                DescriptionItem::text("Time", "18:00:00", theme),
                DescriptionItem::text("Amount", "$80.00", theme),
                DescriptionItem::text("Discount", "$20.00", theme),
                DescriptionItem::text("Official", "$60.00", theme),
            ])
            .key("desc-doc-size-plain")
            .title("Custom Size")
            .size(st.size)
            .extra(Button::new("Edit").key("desc-size-edit-2").primary().build(cx))
            .build(cx),
        );

    // 4. Responsive (`demo/responsive.tsx`)
    let resp_cols = DescriptionSpan::responsive(Some(1), Some(2), Some(3), Some(3), Some(4), Some(4));
    let xl_two = DescriptionSpan::responsive(None, None, None, None, Some(2), Some(2));
    let info_span = DescriptionSpan::responsive(Some(1), Some(2), Some(3), Some(3), Some(2), Some(2));
    let d_responsive = Descriptions::new(vec![
        DescriptionItem::text("Product", "Cloud Database", theme),
        DescriptionItem::text("Billing", "Prepaid", theme),
        DescriptionItem::text("Time", "18:00:00", theme),
        DescriptionItem::text("Amount", "$80.00", theme),
        DescriptionItem::text("Discount", "$20.00", theme).span_spec(xl_two),
        DescriptionItem::text("Official", "$60.00", theme).span_spec(xl_two),
        DescriptionItem::custom(
            "Config Info",
            multiline_desc(
                &[
                    "Data disk type: MongoDB",
                    "Database version: 3.4",
                    "Package: dds.mongo.mid",
                ],
                theme,
            ),
        )
        .span_spec(info_span),
        DescriptionItem::custom(
            "Hardware Info",
            multiline_desc(
                &[
                    "CPU: 6 Core 3.5 GHz",
                    "Storage space: 10 GB",
                    "Replication factor: 3",
                    "Region: East China 1",
                ],
                theme,
            ),
        )
        .span_spec(info_span),
    ])
    .key("desc-doc-resp")
    .title("Responsive Descriptions")
    .bordered(true)
    .column_responsive(resp_cols)
    .build(cx);

    // 5. Block / Filled Span (`demo/block.tsx`)
    let d_block = Descriptions::new(vec![
        DescriptionItem::text("UserName", "Zhou Maomao", theme),
        DescriptionItem::text("Live", "Hangzhou, Zhejiang", theme).span_filled(),
        DescriptionItem::text("Remark", "empty", theme).span_filled(),
        DescriptionItem::text(
            "Address",
            "No. 18, Wantang Road, Xihu District, Hangzhou, Zhejiang, China",
            theme,
        )
        .span(1),
    ])
    .key("desc-doc-block")
    .title("User Info")
    .bordered(true)
    .build(cx);

    // 6. Vertical & Vertical Border (`demo/vertical.tsx`, `demo/vertical-border.tsx`)
    let d_vertical = col()
        .gap(24.0)
        .child(
            Descriptions::new(vec![
                DescriptionItem::text("UserName", "Zhou Maomao", theme),
                DescriptionItem::text("Telephone", "1810000000", theme),
                DescriptionItem::text("Live", "Hangzhou, Zhejiang", theme),
                DescriptionItem::text(
                    "Address",
                    "No. 18, Wantang Road, Xihu District, Hangzhou, Zhejiang, China",
                    theme,
                )
                .span(2),
                DescriptionItem::text("Remark", "empty", theme),
            ])
            .key("desc-doc-vert")
            .title("User Info")
            .layout(DescriptionsLayout::Vertical)
            .build(cx),
        )
        .child(
            Descriptions::new(vec![
                DescriptionItem::text("Product", "Cloud Database", theme),
                DescriptionItem::text("Billing Mode", "Prepaid", theme),
                DescriptionItem::text("Automatic Renewal", "YES", theme),
                DescriptionItem::text("Order time", "2018-04-24 18:00:00", theme),
                DescriptionItem::text("Usage Time", "2019-04-24 18:00:00", theme).span(2),
                DescriptionItem::custom(
                    "Status",
                    Badge::status(BadgeStatus::Processing, "Running").build(cx),
                )
                .span(3),
                DescriptionItem::text("Negotiated Amount", "$80.00", theme),
                DescriptionItem::text("Discount", "$20.00", theme),
                DescriptionItem::text("Official Receipts", "$60.00", theme),
                DescriptionItem::custom("Config Info", config_info()),
            ])
            .key("desc-doc-vert-b")
            .title("User Info")
            .layout(DescriptionsLayout::Vertical)
            .bordered(true)
            .build(cx),
        );

    let demos = vec![
        CodeBoxSpec::new("desc-basic", "基本 (basic)", "简单的展示多列字段信息。", "Descriptions::new(items).title(\"User Info\").build(cx)", d_basic),
        CodeBoxSpec::new("desc-bordered", "带边框的 (border)", "带边框和背景颜色列表，支持自定义跨列与徽标元素。", "Descriptions::new(items).bordered(true).build(cx)", d_bordered),
        CodeBoxSpec::new("desc-size", "自定义尺寸 (size)", "通过 Large / Middle / Small 控制单元格内边距。", "Descriptions::new(items).size(size).bordered(true).build(cx)", d_size),
        CodeBoxSpec::new("desc-responsive", "响应式 (responsive)", "随 AntTheme 视口断点变化自动调整列数与跨列宽度。", "Descriptions::new(items).column_responsive(DescriptionSpan::responsive(...)).build(cx)", d_responsive),
        CodeBoxSpec::new("desc-block", "整行占满 (block / span_filled)", "设置 DescriptionItem::span_filled() 自动占满当前行剩余列。", "DescriptionItem::text(\"Live\", \"Hangzhou\", theme).span_filled()", d_block),
        CodeBoxSpec::new("desc-vertical", "垂直布局与垂直带边框 (vertical)", "字段名与值上下排列，支持边框和语义部件修饰。", "Descriptions::new(items).layout(DescriptionsLayout::Vertical).bordered(true).build(cx)", d_vertical),
    ];

    let apis = vec![
        ApiRow::new("column / column_responsive", "每行列数及断点响应式配置", "usize / DescriptionSpan", "3"),
        ApiRow::new("bordered", "是否展示边框与表头浅底背景", "bool", "false"),
        ApiRow::new("layout", "水平或垂直展示方向", "DescriptionsLayout (Horizontal | Vertical)", "Horizontal"),
        ApiRow::new("size", "表格行间距尺寸（Small / Middle / Large）", "ComponentSize", "Middle"),
        ApiRow::new("DescriptionItem::span_filled / span_spec", "单行占满剩余列或响应式跨列", "DescriptionSpan", "Fixed(1)"),
        ApiRow::new("parts", "语义子部件样式注入", "PartModifiers<DescriptionsPart>", "Default"),
    ];

    let tokens = vec![
        TokenRow::new("color_fill_alter", "带边框模式下的标签背景底色", "Color", "#FAFAFA"),
        TokenRow::new("color_border_secondary", "单元格分割线颜色", "Color", "#F0F0F0"),
    ];

    render_doc_page(meta, s, cx, false, demos, apis, tokens)
}
