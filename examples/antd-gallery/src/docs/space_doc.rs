//! Dedicated 1:1 Official Ant Design v6.7.3 `Space 间距` documentation page.

use antd_rune::icons;
use antd_rune::layout::{Divider, FlexGap, Space, SpaceAddon, SpaceCompact, SpacePart};
use antd_rune::prelude::*;
use rune::{El, TextEdit, col, row, text};

use crate::catalog::ComponentMeta;
use crate::code_box::{ApiRow, CodeBoxSpec, TokenRow, render_doc_page};
use crate::docs::{mutate_doc, read_doc};
use crate::state::GalleryState;

#[derive(Clone)]
struct SpaceDocState {
    size_mode: String,
    custom_gap: f32,
    cmp_inp: TextEdit,
}

impl Default for SpaceDocState {
    fn default() -> Self {
        Self {
            size_mode: "small".into(),
            custom_gap: 24.0,
            cmp_inp: TextEdit::new("ant.design"),
        }
    }
}

pub fn render(meta: &ComponentMeta, s: &GalleryState, cx: &UiCtx) -> El {
    doc_space(meta, s, cx)
}

pub fn doc_space(meta: &ComponentMeta, s: &GalleryState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let st: SpaceDocState = read_doc(cx, "state");

    // 1. Basic (`demo/base.tsx`)
    let d_basic = Space::new()
        .key("space-doc-basic")
        .child(Text::new("Space").build(cx))
        .child(Button::new("Button").key("sp-b1").primary().build(cx))
        .child(Button::new("Click to Upload").key("sp-b-up").icon(&icons::UPLOAD).build(cx))
        .child(
            Popconfirm::uncontrolled(
                "sp-b2-pop",
                "Are you sure delete this task?",
                Button::new("Confirm").key("sp-b2").build(cx),
            )
            .build(cx),
        )
        .build(cx);

    // 2. Vertical (`demo/vertical.tsx`)
    let d_vertical = Space::new()
        .key("space-doc-vert")
        .vertical()
        .size(FlexGap::Middle)
        .child(Card::new().key("sp-vc1").size(ComponentSize::Small).title("Card 1").child(text("Card content").font(theme.font_base()).color(theme.color_text)).build(cx))
        .child(Card::new().key("sp-vc2").size(ComponentSize::Small).title("Card 2").child(text("Card content").font(theme.font_base()).color(theme.color_text)).build(cx))
        .build(cx);

    // 3. Size (`demo/size.tsx`)
    let gap_choice = match st.size_mode.as_str() {
        "middle" => FlexGap::Middle,
        "large" => FlexGap::Large,
        "custom" => FlexGap::Px(st.custom_gap),
        _ => FlexGap::Small,
    };
    let d_size = col()
        .gap(12.0)
        .child(
            row()
                .flex_wrap()
                .gap(12.0)
                .center_y()
                .child(
                    Segmented::new(
                        "sp-sz-seg",
                        vec![
                            SegmentedOption::new("small", "Small (8)"),
                            SegmentedOption::new("middle", "Middle (16)"),
                            SegmentedOption::new("large", "Large (24)"),
                            SegmentedOption::new("custom", "Custom"),
                        ],
                        st.size_mode.clone(),
                    )
                    .on_change(|gs: &mut GalleryState, v, _| {
                        mutate_doc::<SpaceDocState>(gs, "space", "state", |sp| sp.size_mode = v.to_owned());
                    })
                    .build(cx),
                )
                .children((st.size_mode == "custom").then(|| {
                    Slider::new("sp-sz-slider", st.custom_gap)
                        .min(0.0)
                        .max(48.0)
                        .width(140.0)
                        .on_change(|gs: &mut GalleryState, v, _| {
                            mutate_doc::<SpaceDocState>(gs, "space", "state", |sp| sp.custom_gap = v);
                        })
                        .build(cx)
                })),
        )
        .child(
            Space::new()
                .key("space-doc-size")
                .size(gap_choice)
                .child(Button::new("Primary").key("sp-s1").primary().build(cx))
                .child(Button::new("Default").key("sp-s2").build(cx))
                .child(Button::new("Dashed").key("sp-s3").dashed().build(cx))
                .child(Button::new("Link").key("sp-s4").link_btn().build(cx))
                .build(cx),
        );

    // 4. Wrap (`demo/wrap.tsx`)
    let d_wrap = Space::new()
        .key("space-doc-wrap")
        .wrap(true)
        .size_xy(FlexGap::Small, FlexGap::Small)
        .children((1..=10).map(|i| Button::new(format!("Button {i}")).key(format!("sp-w-{i}")).build(cx)))
        .build(cx);

    // 5. Separator (`demo/separator.tsx`)
    let d_separator = col()
        .gap(12.0)
        .child(
            Space::new()
                .key("space-doc-sep-div")
                .separator(Divider::vertical().build(cx))
                .child(Button::new("Link 1").key("sp-sep1").link_btn().build(cx))
                .child(Button::new("Link 2").key("sp-sep2").link_btn().build(cx))
                .child(Button::new("Link 3").key("sp-sep3").link_btn().build(cx))
                .build(cx),
        )
        .child(
            Space::new()
                .key("space-doc-sep-txt")
                .separator_text("/")
                .child(Text::new("Home").build(cx))
                .child(Text::new("Components").build(cx))
                .child(Text::new("Space").build(cx))
                .build(cx),
        );

    // 6. Compact & Compact Vertical (`demo/compact.tsx`, `demo/compact-buttons.tsx`, `demo/compact-button-vertical.tsx`)
    let mut sp_parts = PartModifiers::default();
    sp_parts.push_part(SpacePart::Separator, |el, _| el.px(4.0));
    let _ = sp_parts;
    let r = theme.border_radius;
    let d_compact = Space::new()
        .key("space-doc-compact")
        .vertical()
        .size(FlexGap::Middle)
        .child(
            SpaceCompact::new()
                .key("sp-cmp-input")
                .child(
                    SpaceAddon::new("https://")
                        .corners(SpaceCompact::horizontal_corners(0, 3, r))
                        .border_sides(SpaceCompact::horizontal_border_sides(0, 3))
                        .build(cx),
                )
                .child(
                    Input::new("sp-cmp-in", &st.cmp_inp)
                        .width(180.0)
                        .corners(SpaceCompact::horizontal_corners(1, 3, r))
                        .border_sides(SpaceCompact::horizontal_border_sides(1, 3))
                        .build(cx),
                )
                .child(
                    Button::new("Submit")
                        .key("sp-cmp-sub")
                        .primary()
                        .corners(SpaceCompact::horizontal_corners(2, 3, r))
                        .border_sides(SpaceCompact::horizontal_border_sides(2, 3))
                        .build(cx),
                )
                .build(cx),
        )
        .child(
            SpaceCompact::new()
                .key("sp-cmp-btns")
                .child(
                    Button::icon_only(&icons::LIKE)
                        .key("sp-cb1")
                        .corners(SpaceCompact::horizontal_corners(0, 3, r))
                        .border_sides(SpaceCompact::horizontal_border_sides(0, 3))
                        .build(cx),
                )
                .child(
                    Button::icon_only(&icons::COMMENT)
                        .key("sp-cb2")
                        .corners(SpaceCompact::horizontal_corners(1, 3, r))
                        .border_sides(SpaceCompact::horizontal_border_sides(1, 3))
                        .build(cx),
                )
                .child(
                    Button::icon_only(&icons::STAR)
                        .key("sp-cb3")
                        .corners(SpaceCompact::horizontal_corners(2, 3, r))
                        .border_sides(SpaceCompact::horizontal_border_sides(2, 3))
                        .build(cx),
                )
                .build(cx),
        )
        .build(cx);

    let v_btn = |key: &str, idx: usize, total: usize, b: Button| {
        b.key(key)
            .corners(SpaceCompact::vertical_corners(idx, total, r))
            .border_sides(SpaceCompact::vertical_border_sides(idx, total))
            .build(cx)
    };
    let d_compact_vert = row()
        .gap(8.0)
        .flex_wrap()
        .child(
            SpaceCompact::new()
                .key("sp-cv-1")
                .vertical(true)
                .child(v_btn("sp-cv1-b1", 0, 3, Button::new("Button 1")))
                .child(v_btn("sp-cv1-b2", 1, 3, Button::new("Button 2")))
                .child(v_btn("sp-cv1-b3", 2, 3, Button::new("Button 3")))
                .build(cx),
        )
        .child(
            SpaceCompact::new()
                .key("sp-cv-dash")
                .vertical(true)
                .child(v_btn("sp-cvd-b1", 0, 3, Button::new("Button 1").dashed()))
                .child(v_btn("sp-cvd-b2", 1, 3, Button::new("Button 2").dashed()))
                .child(v_btn("sp-cvd-b3", 2, 3, Button::new("Button 3").dashed()))
                .build(cx),
        )
        .child(
            SpaceCompact::new()
                .key("sp-cv-2")
                .vertical(true)
                .child(v_btn("sp-cv2-b1", 0, 3, Button::new("Button 1").primary()))
                .child(v_btn("sp-cv2-b2", 1, 3, Button::new("Button 2").primary()))
                .child(v_btn("sp-cv2-b3", 2, 3, Button::new("Button 3").primary()))
                .build(cx),
        )
        .child(
            SpaceCompact::new()
                .key("sp-cv-out")
                .vertical(true)
                .child(v_btn("sp-cvo-b1", 0, 3, Button::new("Button 1").variant(ButtonVariant::Outlined)))
                .child(v_btn("sp-cvo-b2", 1, 3, Button::new("Button 2").variant(ButtonVariant::Outlined)))
                .child(v_btn("sp-cvo-b3", 2, 3, Button::new("Button 3").variant(ButtonVariant::Outlined)))
                .build(cx),
        );

    let demos = vec![
        CodeBoxSpec::new("space-basic", "基本用法 (base)", "相邻组件水平间距。", "Space::new().child(a).child(b).build(cx)", d_basic),
        CodeBoxSpec::new("space-vertical", "垂直间距 (vertical)", "通过 vertical() 使子元素纵向等距排布。", "Space::new().vertical().size(FlexGap::Middle).build(cx)", d_vertical),
        CodeBoxSpec::new("space-size", "间距大小 (size)", "内置 Small(8) / Middle(16) / Large(24) 及自定义像素间距滑块。", "Space::new().size(FlexGap::Custom(24.0)).build(cx)", d_size),
        CodeBoxSpec::new("space-wrap-sep", "自动换行 (wrap)", "超出父容器宽度时自动折行，支持横纵双轴间距 size_xy。", "Space::new().wrap(true).size_xy(FlexGap::Small, FlexGap::Small).build(cx)", d_wrap),
        CodeBoxSpec::new("space-separator", "分隔符 (separator)", "在相邻组件之间插入 Divider 垂直分隔线或自定义分隔节点。", "Space::new().separator(Divider::vertical().build(cx)).build(cx)", d_separator),
        CodeBoxSpec::new("space-compact", "紧凑组合 (compact)", "SpaceCompact + SpaceAddon 将输入框与按钮紧贴组合。", "SpaceCompact::new().child(SpaceAddon::new(\"https://\").build(cx)).build(cx)", d_compact),
        CodeBoxSpec::new("space-compact-vertical", "垂直紧凑按钮组 (compact-button-vertical)", "设置 vertical(true) 让按钮在垂直方向无间隙紧凑拼接。", "SpaceCompact::new().vertical(true).children(...).build(cx)", d_compact_vert),
    ];

    let apis = vec![
        ApiRow::new("direction / vertical", "间距排列方向（Horizontal / Vertical）", "SpaceDirection", "Horizontal"),
        ApiRow::new("size / size_xy", "间距大小（Small/Middle/Large/Custom 或双轴）", "FlexGap", "Small"),
        ApiRow::new("align / wrap", "交叉轴对齐与自动换行控制", "FlexAlign / bool", "Center / false"),
        ApiRow::new("separator / separator_text / split", "子项间插入分隔元素或细线", "Option<El> / Option<String> / bool", "None / false"),
        ApiRow::new("SpaceCompact / SpaceAddon", "紧凑表单与垂直/水平紧凑按钮组", "SpaceCompact", "-"),
        ApiRow::new("parts", "语义子部件样式注入", "PartModifiers<SpacePart>", "Default"),
    ];

    let tokens = vec![
        TokenRow::new("padding_xs / padding / padding_lg", "Small(8) / Middle(16) / Large(24) 预设间距", "f32", "8 / 16 / 24"),
    ];

    render_doc_page(meta, s, cx, true, demos, apis, tokens)
}
