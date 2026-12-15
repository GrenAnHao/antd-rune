//! Dedicated 1:1 Official Ant Design v6.7.3 `Masonry 瀑布流` documentation page.

use antd_rune::data_display::image::AntImage;
use antd_rune::layout::{Masonry, MasonryPart};
use antd_rune::prelude::*;
use rune::{El, col, el, row, text};

use crate::catalog::ComponentMeta;
use crate::code_box::{ApiRow, CodeBoxSpec, TokenRow, render_doc_page};
use crate::docs::{mutate_doc, read_doc};
use crate::state::GalleryState;

#[derive(Clone)]
struct MasonryDocState {
    extra_cards: usize,
    cols: usize,
}

impl Default for MasonryDocState {
    fn default() -> Self {
        Self {
            extra_cards: 6,
            cols: 4,
        }
    }
}

pub fn render(meta: &ComponentMeta, s: &GalleryState, cx: &UiCtx) -> El {
    doc_masonry(meta, s, cx)
}

pub fn doc_masonry(meta: &ComponentMeta, s: &GalleryState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let st: MasonryDocState = read_doc(cx, "state");

    let heights = [96.0f32, 136.0, 84.0, 152.0, 112.0, 128.0, 92.0, 144.0];
    let make_card = |idx: usize, h: f32| {
        el().w_full()
            .h(h)
            .padding(14.0)
            .radius(theme.border_radius_lg)
            .fill(theme.color_bg_container)
            .border(1.0, theme.color_border_secondary)
            .child(
                col()
                    .gap(4.0)
                    .child(text(format!("Card #{idx}")).font(theme.font_strong()).color(theme.color_text))
                    .child(text(format!("Height {h:.0}px")).font(theme.font_sm()).color(theme.color_text_tertiary)),
            )
    };

    // 1. Basic (`demo/basic.tsx`)
    let mut m_basic = Masonry::new(4).key("ms-doc-basic").gutter_xy(14.0, 14.0);
    for (i, &h) in heights.iter().enumerate() {
        m_basic = m_basic.item_with_height(make_card(i + 1, h), h);
    }
    let d_basic = m_basic.build(cx);

    // 2. Responsive (`demo/responsive.tsx`)
    let mut m_resp = Masonry::new(4)
        .key("ms-doc-resp")
        .responsive_columns(1, 2, 2, 3, 4)
        .gutter_xy(14.0, 14.0);
    for i in 0..8 {
        let h = heights[i % heights.len()];
        m_resp = m_resp.item_with_height(make_card(i + 1, h), h);
    }
    let d_responsive = m_resp.build(cx);

    // 3. Dynamic (`demo/dynamic.tsx`)
    let mut m_dyn = Masonry::new(st.cols).key("ms-doc-dyn").gutter_xy(14.0, 14.0);
    for i in 0..st.extra_cards {
        let h = heights[i % heights.len()];
        m_dyn = m_dyn.item_with_height(make_card(i + 1, h), h);
    }
    let d_dynamic = col()
        .gap(12.0)
        .child(
            row()
                .flex_wrap()
                .gap(8.0)
                .center_y()
                .child(
                    Button::new("Add Item")
                        .key("ms-dyn-add")
                        .primary()
                        .size(ComponentSize::Small)
                        .on_press(|gs: &mut GalleryState| {
                            mutate_doc::<MasonryDocState>(gs, "masonry", "state", |m| m.extra_cards = (m.extra_cards + 1).min(16));
                        })
                        .build(cx),
                )
                .child(
                    Button::new("Remove Item")
                        .key("ms-dyn-rm")
                        .size(ComponentSize::Small)
                        .on_press(|gs: &mut GalleryState| {
                            mutate_doc::<MasonryDocState>(gs, "masonry", "state", |m| m.extra_cards = m.extra_cards.saturating_sub(1).max(2));
                        })
                        .build(cx),
                )
                .child(
                    Segmented::new(
                        "ms-cols-seg",
                        vec![
                            SegmentedOption::new("2", "2 cols"),
                            SegmentedOption::new("3", "3 cols"),
                            SegmentedOption::new("4", "4 cols"),
                        ],
                        st.cols.to_string(),
                    )
                    .on_change(|gs: &mut GalleryState, val, _| {
                        mutate_doc::<MasonryDocState>(gs, "masonry", "state", |m| m.cols = val.parse().unwrap_or(4));
                    })
                    .build(cx),
                ),
        )
        .child(m_dyn.build(cx));

    // 4. Image Gallery (`demo/image.tsx`)
    let photo_heights = [130.0f32, 180.0, 110.0, 160.0, 140.0, 190.0];
    let photo_colors = [
        (0x1677FF, 0x69B1FF),
        (0x52C41A, 0x95DE64),
        (0x722ED1, 0xB37FEB),
        (0xFA8C16, 0xFFD591),
        (0x13C2C2, 0x5CDBD3),
        (0xEB2F96, 0xFF85C0),
    ];
    let mut parts = PartModifiers::default();
    parts.push_part(MasonryPart::Item, |el, t| el.radius(t.border_radius_lg));
    let mut m_img = Masonry::new(3).key("ms-doc-img").gutter_xy(14.0, 14.0).parts(parts);
    for (i, (&h, &(c0, c1))) in photo_heights.iter().zip(photo_colors.iter()).enumerate() {
        let tile = col()
            .w_full()
            .h(h)
            .radius(theme.border_radius_lg)
            .clip_rounded(theme.border_radius_lg)
            .fill(theme.color_bg_container)
            .border(1.0, theme.color_border_secondary)
            .child(
                AntImage::new(format!("ms-img-{i}"), format!("Gallery #{}", i + 1))
                    .size(260.0, h)
                    .gradient(hex(c0), hex(c1))
                    .build(cx)
                    .w_full(),
            );
        m_img = m_img.item_with_height(tile, h);
    }
    let d_image = m_img.build(cx);

    let demos = vec![
        CodeBoxSpec::new("masonry-basic", "基本瀑布流 (basic)", "将不等高内容块自动按最短列平衡分布到多列中。", "Masonry::new(4).item_with_height(card, h).build(cx)", d_basic),
        CodeBoxSpec::new("masonry-responsive", "响应式列数 (responsive)", "随 AntTheme 视口宽度动态切换 xs/sm/md/lg/xl 列数。", "Masonry::new(4).responsive_columns(1, 2, 2, 3, 4).build(cx)", d_responsive),
        CodeBoxSpec::new("masonry-dynamic", "动态增删与列数切换 (dynamic)", "支持运行期增删子项并实时重算列高度均衡。", "Masonry::new(cols).item_with_height(el, h).build(cx)", d_dynamic),
        CodeBoxSpec::new("masonry-image", "图片瀑布流画廊 (image)", "在多列瀑布流中组合可预览点击缩放的 AntImage 卡片。", "Masonry::new(3).item_with_height(img_tile, h).build(cx)", d_image),
    ];

    let apis = vec![
        ApiRow::new("Masonry::new(columns)", "初始列数", "usize", "1"),
        ApiRow::new("responsive_columns", "xs/sm/md/lg/xl 五断点响应式列数", "(usize, usize, usize, usize, usize)", "None"),
        ApiRow::new("gutter", "列间水平与块间垂直间隙", "(f32, f32)", "(16.0, 16.0)"),
        ApiRow::new("item_with_height / item_in_column", "按预估高度最短列放置或固定列钉住", "El / f32 / usize", "-"),
        ApiRow::new("parts", "语义子部件样式注入", "PartModifiers<MasonryPart>", "Default"),
    ];

    let tokens = vec![
        TokenRow::new("border_radius_lg", "图片瀑布流卡片默认圆角", "f32", "8.0"),
    ];

    render_doc_page(meta, s, cx, true, demos, apis, tokens)
}
