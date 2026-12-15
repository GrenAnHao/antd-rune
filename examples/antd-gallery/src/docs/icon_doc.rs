//! Dedicated 1:1 Official Ant Design v6.7.3 `Icon 图标` documentation page.

use antd_rune::icons::{self, recolor_two_tone};
use antd_rune::prelude::*;
use rune::{Cursor, El, col, el, row, text};

use crate::catalog::ComponentMeta;
use crate::code_box::{ApiRow, CodeBoxSpec, TokenRow, render_doc_page};
use crate::docs::{mutate_doc, read_doc};
use crate::state::GalleryState;

#[derive(Clone)]
struct IconDocState {
    style_filter: String,
    keyword: String,
    show_all: bool,
    two_tone_hex: String,
}

impl Default for IconDocState {
    fn default() -> Self {
        Self {
            style_filter: "All".into(),
            keyword: String::new(),
            show_all: false,
            two_tone_hex: "#EB2F96".into(),
        }
    }
}

pub fn render(meta: &ComponentMeta, s: &GalleryState, cx: &UiCtx) -> El {
    doc_icon(meta, s, cx)
}

pub fn doc_icon(meta: &ComponentMeta, s: &GalleryState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let local: IconDocState = read_doc(cx, "state");

    // 1. Basic (`demo/basic.tsx`)
    let d_basic = row()
        .flex_wrap()
        .gap(20.0)
        .center_y()
        .child(AntIcon::new(&icons::HOME).size(22.0).build(cx))
        .child(AntIcon::new(&icons::SETTING_FILLED).size(22.0).build(cx))
        .child(AntIcon::new(&icons::SMILE).size(22.0).build(cx))
        .child(AntIcon::new(&icons::SYNC).size(22.0).spin(true).build(cx))
        .child(AntIcon::new(&icons::SMILE).size(22.0).rotate(180.0).build(cx))
        .child(AntIcon::new(&icons::LOADING).size(22.0).spin(true).build(cx));

    // 2. Two-Tone (`demo/two-tone.tsx`)
    let dynamic_smile = recolor_two_tone(
        "dynamic-smile-twotone",
        &icons::SMILE_TWO_TONE,
        &local.two_tone_hex,
        "#FFF0F6",
    );
    let d_two_tone = col()
        .gap(12.0)
        .child(
            row()
                .flex_wrap()
                .gap(20.0)
                .center_y()
                .child(AntIcon::two_tone(&icons::SMILE_TWO_TONE).size(26.0).build(cx))
                .child(AntIcon::two_tone(&icons::HEART_TWO_TONE).size(26.0).build(cx))
                .child(AntIcon::two_tone(&icons::CHECK_CIRCLE_TWO_TONE).size(26.0).build(cx))
                .child(AntIcon::two_tone(&icons::EYE_TWO_TONE).size(26.0).build(cx))
                .child(AntIcon::two_tone(dynamic_smile).size(26.0).build(cx)),
        )
        .child(
            row()
                .flex_wrap()
                .gap(8.0)
                .center_y()
                .child(Text::new("动态双色主色:").secondary().build(cx))
                .children(["#EB2F96", "#1677FF", "#52C41A", "#722ED1"].into_iter().map(|hx| {
                    let active = local.two_tone_hex == hx;
                    Button::new(hx)
                        .key(format!("ic-tt-{hx}"))
                        .size(ComponentSize::Small)
                        .variant(if active { ButtonVariant::Filled } else { ButtonVariant::Outlined })
                        .color(if active { ButtonColor::Primary } else { ButtonColor::Default })
                        .on_press(move |gs: &mut GalleryState| {
                            mutate_doc::<IconDocState>(gs, "icon", "state", |i| i.two_tone_hex = hx.to_owned());
                        })
                        .build(cx)
                })),
        );

    // 3. Custom SVG (`demo/custom.tsx`)
    let panda_svg = IconSource::svg(
        "custom-panda-badge",
        r##"<svg viewBox="0 0 1024 1024"><circle cx="260" cy="240" r="110" fill="currentColor"/><circle cx="764" cy="240" r="110" fill="currentColor"/><circle cx="512" cy="540" r="320" fill="#FFFFFF" stroke="currentColor" stroke-width="56"/><circle cx="380" cy="490" r="56" fill="currentColor"/><circle cx="644" cy="490" r="56" fill="currentColor"/><ellipse cx="512" cy="610" rx="58" ry="38" fill="currentColor"/></svg>"##,
    );
    let badge_dot_src = IconSource::custom(|ctx, sz, c| {
        el().size(sz, sz)
            .radius(sz * 0.5)
            .fill(ctx.theme().primary.bg)
            .border(1.5, c)
            .center()
            .child(el().size(sz * 0.42, sz * 0.42).radius(sz * 0.21).fill(c))
    });
    let d_custom = row()
        .flex_wrap()
        .gap(20.0)
        .center_y()
        .child(AntIcon::new(panda_svg).size(30.0).color(hex(0xEB2F96)).build(cx))
        .child(AntIcon::new(badge_dot_src).size(28.0).color(theme.primary.base).build(cx))
        .child(AntIcon::new(&icons::ROCKET).size(26.0).rotate(45.0).color(theme.success.base).build(cx));

    // 4. Iconfont & ScriptUrl (`demo/iconfont.tsx`, `demo/scriptUrl.tsx`)
    let iconfont_items = [
        ("icon-tuichu", &icons::LOGOUT, hex(0xFF4D4F)),
        ("icon-facebook", &icons::GLOBAL, hex(0x1677FF)),
        ("icon-twitter", &icons::SHARE_ALT, hex(0x13C2C2)),
    ];
    let d_iconfont = row()
        .flex_wrap()
        .gap(16.0)
        .center_y()
        .children(iconfont_items.into_iter().map(|(lbl, ic, c)| {
            row()
                .gap(6.0)
                .px(10.0)
                .py(6.0)
                .radius(theme.border_radius)
                .fill(theme.color_fill_quaternary)
                .center_y()
                .child(AntIcon::new(ic).size(20.0).color(c).build(cx))
                .child(text(lbl).font(theme.font_sm()).color(theme.color_text_secondary))
        }));

    let script_urls = [
        ("icon-javascript", &icons::CODE, hex(0xFAAD14)),
        ("icon-java", &icons::EXPERIMENT, hex(0xF5222D)),
        ("icon-python", &icons::DATABASE, hex(0x52C41A)),
    ];
    let d_script_url = row()
        .flex_wrap()
        .gap(16.0)
        .center_y()
        .children(script_urls.into_iter().map(|(lbl, ic, c)| {
            row()
                .gap(6.0)
                .px(10.0)
                .py(6.0)
                .radius(theme.border_radius)
                .fill(theme.color_fill_quaternary)
                .center_y()
                .child(AntIcon::new(ic).size(20.0).color(c).build(cx))
                .child(text(lbl).font(theme.font_sm()).color(theme.color_text_secondary))
        }));

    // 5. Built-in Icon Catalog (`icon-catalog`)
    let source_list: Vec<(&'static str, &'static rune::Icon)> = match local.style_filter.as_str() {
        "Outlined" => icons::outlined_icons().to_vec(),
        "Filled" => icons::filled_icons().to_vec(),
        _ => icons::all_icons(),
    };
    let filtered: Vec<(&'static str, &'static rune::Icon)> = source_list
        .into_iter()
        .filter(|(name, _)| {
            local.keyword.is_empty()
                || name.to_ascii_lowercase().contains(&local.keyword.to_ascii_lowercase())
        })
        .collect();
    let matched_count = filtered.len();
    let display_limit = if local.show_all { matched_count } else { 24.min(matched_count) };
    let d_catalog = col()
        .w_full()
        .gap(12.0)
        .child(
            row()
                .w_full()
                .flex_wrap()
                .justify_between()
                .center_y()
                .gap(8.0)
                .child(
                    Segmented::new(
                        "icon-doc-style-seg",
                        vec![
                            SegmentedOption::new("All", format!("All ({})", icons::all_icons().len())),
                            SegmentedOption::new("Outlined", format!("Outlined ({})", icons::outlined_icons().len())),
                            SegmentedOption::new("Filled", format!("Filled ({})", icons::filled_icons().len())),
                        ],
                        local.style_filter,
                    )
                    .on_change(|gs: &mut GalleryState, v, _| {
                        mutate_doc::<IconDocState>(gs, "icon", "state", |i| i.style_filter = v.to_owned());
                    })
                    .build(cx),
                )
                .child(
                    row()
                        .gap(8.0)
                        .center_y()
                        .child(Text::new(format!("{matched_count} icons")).secondary().build(cx))
                        .child(
                            Button::new(if local.show_all { "Collapse" } else { "Expand All" })
                                .key("icon-doc-toggle")
                                .size(ComponentSize::Small)
                                .on_press(|gs: &mut GalleryState| {
                                    mutate_doc::<IconDocState>(gs, "icon", "state", |i| i.show_all = !i.show_all);
                                })
                                .build(cx),
                        ),
                ),
        )
        .child(
            row().w_full().flex_wrap().gap(10.0).children(
                filtered.into_iter().take(display_limit).map(|(name, ic)| {
                    let copy_name = name;
                    col()
                        .key(format!("ic-doc-tile-{name}"))
                        .role("button")
                        .label(name)
                        .w(130.0)
                        .py(12.0)
                        .px(8.0)
                        .gap(6.0)
                        .center()
                        .radius(theme.border_radius)
                        .fill(theme.color_fill_quaternary)
                        .hover_group_pointer()
                        .hover_fill(theme.primary.bg)
                        .cursor(Cursor::Pointer)
                        .focusable(true)
                        .keyboard_focus_only()
                        .on_press(move |gs: &mut GalleryState, tx: &mut rune::Tx| {
                            tx.copy(format!("icons::{copy_name}"));
                            gs.copied_count += 1;
                            gs.feedback.message.success(format!("已复制: icons::{copy_name}"));
                        })
                        .child(AntIcon::new(ic).size(20.0).color(theme.color_text).group_color(theme.primary.base).build(cx))
                        .child(text(name).w_full().align(rune::Align::Center).font(theme.font_sm()).color(theme.color_text_secondary).truncate())
                }),
            ),
        );

    let demos = vec![
        CodeBoxSpec::new("icon-basic", "基本用法 (basic)", "通过 AntIcon::new(&icons::...) 使用内置标准 SVG 图标，支持 rotate 与 spin。", "AntIcon::new(&icons::SYNC).spin(true).build(cx)", d_basic),
        CodeBoxSpec::new("icon-two-tone", "双色图标与多色 (two-tone)", "使用 AntIcon::two_tone 保留官方多色 SVG 填充色，支持 recolor_two_tone 实时换色。", "AntIcon::two_tone(&icons::HEART_TWO_TONE).size(26.0).build(cx)", d_two_tone),
        CodeBoxSpec::new("icon-custom", "自定义图标 (custom)", "通过 IconSource::svg 与 IconSource::custom 渲染任意运行期 SVG 与元素节点。", "AntIcon::new(IconSource::svg(\"name\", svg_str)).build(cx)", d_custom),
        CodeBoxSpec::new("icon-iconfont", "自定义字库映射 (iconfont)", "为业务 iconfont 命名空间统一映射强类型静态矢量符号。", "AntIcon::new(&icons::LOGOUT).size(20.0).build(cx)", d_iconfont),
        CodeBoxSpec::new("icon-script-url", "多脚本资源集合 (scriptUrl)", "聚合多个远端/本地字体集资产于同一主题图标渲染管线。", "AntIcon::new(&icons::CODE).size(20.0).build(cx)", d_script_url),
        CodeBoxSpec::new("icon-catalog", "官方矢量图标目录", "浏览全部内置官方 Outlined 与 Filled 图标并点击复制标识符。", "icons::all_icons()", d_catalog),
    ];

    let apis = vec![
        ApiRow::new("AntIcon::new / two_tone", "构造单色或保留原色双色 SVG 图标", "impl Into<IconSource>", "-"),
        ApiRow::new("size / color / group_color", "图标尺寸、前景色及悬停组响应色", "f32 / Color", "16.0"),
        ApiRow::new("spin / rotate", "持续 1s GPU 旋转动画与固定旋转角度", "bool / f32", "false / 0.0"),
        ApiRow::new("recolor_two_tone", "运行期替换双色图标主辅色", "IconSource", "-"),
        ApiRow::new("IconSource::svg / custom", "运行期动态 SVG 或自定义元素闭包装载", "IconSource", "-"),
    ];

    let tokens = vec![
        TokenRow::new("color_text", "单色图标默认前景色", "Color", "rgba(0,0,0,0.88)"),
        TokenRow::new("primary.base", "双色图标默认主轮廓色", "Color", "#1677FF"),
    ];

    render_doc_page(meta, s, cx, true, demos, apis, tokens)
}
