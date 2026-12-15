//! Dedicated 1:1 Official Ant Design v6.7.3 `Empty 空状态` documentation page.

use antd_rune::data_display::collapse_desc::{Empty, EmptyPart};
use antd_rune::icons;
use antd_rune::prelude::*;
use rune::{El, col, row, text};

use crate::catalog::ComponentMeta;
use crate::code_box::{ApiRow, CodeBoxSpec, TokenRow, render_doc_page};
use crate::docs::{mutate_doc, read_doc};
use crate::state::GalleryState;

#[derive(Clone)]
struct EmptyDocState {
    customize_cp: bool,
}

impl Default for EmptyDocState {
    fn default() -> Self {
        Self { customize_cp: true }
    }
}

pub fn render(meta: &ComponentMeta, s: &GalleryState, cx: &UiCtx) -> El {
    doc_empty(meta, s, cx)
}

pub fn doc_empty(meta: &ComponentMeta, s: &GalleryState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let st: EmptyDocState = read_doc(cx, "state");

    // 1. Basic (`demo/basic.tsx`)
    let d_basic = Empty::new().key("emp-doc-basic").build(cx);

    // 2. Simple (`demo/simple.tsx`)
    let d_simple = Empty::new().key("emp-doc-simple").simple(true).build(cx);

    // 3. Customize (`demo/customize.tsx`)
    let mut parts = PartModifiers::default();
    parts.push_part(EmptyPart::Description, |el, t| el.color(t.primary.base));
    let d_custom = Empty::new()
        .key("emp-doc-custom")
        .icon(&icons::INBOX)
        .description("Customize Description")
        .parts(parts)
        .footer(
            Button::new("Create Now")
                .key("emp-custom-btn")
                .primary()
                .on_press_tx(|gs: &mut GalleryState, tx| {
                    gs.feedback.message.push_timed(NoticeKind::Success, "Created new empty resource", tx);
                })
                .build(cx),
        )
        .build(cx);

    // 4. ConfigProvider (`demo/config-provider.tsx`)
    let cp = if st.customize_cp {
        ConfigProvider::from_ctx(cx).render_empty(|comp, hcx| {
            let t = hcx.theme();
            col()
                .w_full()
                .py(20.0)
                .center()
                .gap(6.0)
                .child(AntIcon::new(&icons::SMILE).size(24.0).color(t.color_text_tertiary).build(hcx))
                .child(text(format!("{comp}: Data Not Found")).font(t.font_base()).color(t.color_text_secondary))
        })
    } else {
        ConfigProvider::from_ctx(cx).clear_render_empty()
    };
    let d_cp = col()
        .gap(12.0)
        .child(
            row()
                .gap(8.0)
                .center_y()
                .child(
                    Switch::new("emp-cp-sw", st.customize_cp)
                        .on_change(|gs: &mut GalleryState| {
                            mutate_doc::<EmptyDocState>(gs, "empty", "state", |e| e.customize_cp = !e.customize_cp);
                        })
                        .build(cx),
                )
                .child(Text::new(if st.customize_cp { "customize renderEmpty" } else { "default Empty" }).build(cx)),
        )
        .child(cp.render_ctx(cx, |scx| {
            col()
                .gap(12.0)
                .child(Text::new("Select").strong(true).build(scx))
                .child(Empty::for_component("Select").key("emp-cp-sel").build(scx))
                .child(Divider::new().build(scx))
                .child(Text::new("Table").strong(true).build(scx))
                .child(Empty::for_component("Table").key("emp-cp-tbl").build(scx))
        }));

    // 5. No Description (`demo/description.tsx`)
    let _ = theme;
    let d_desc = Empty::new().key("emp-doc-nodesc").no_description().build(cx);

    let demos = vec![
        CodeBoxSpec::new("emp-basic", "基本 (basic)", "简单的默认空状态插画展示。", "Empty::new().build(cx)", d_basic),
        CodeBoxSpec::new("emp-simple", "选择图片 (simple)", "可以通过 simple(true) 选用另一套简洁轮廓风格空状态图。", "Empty::new().simple(true).build(cx)", d_simple),
        CodeBoxSpec::new("emp-custom", "自定义 (customize)", "自定义图标/元素、描述文案与底部操作按钮。", "Empty::new().icon(&icons::INBOX).description(\"...\").footer(btn).build(cx)", d_custom),
        CodeBoxSpec::new("emp-config-provider", "全局化配置 (config-provider)", "通过 ConfigProvider::render_empty 全局替换 Table / Select 等容器空状态视图。", "ConfigProvider::from_ctx(cx).render_empty(|comp, cx| ...)", d_cp),
        CodeBoxSpec::new("emp-description", "无描述 (description)", "设置 no_description() 隐藏底部描述文字。", "Empty::new().no_description().build(cx)", d_desc),
    ];

    let apis = vec![
        ApiRow::new("description / no_description", "自定义空状态描述文案或隐藏描述", "Option<String>", "cx.locale().empty.description"),
        ApiRow::new("simple", "切换简洁版矢量插画", "bool", "false"),
        ApiRow::new("icon / image", "覆盖默认插画的图标或自定义元素", "Option<IconSource> / Option<El>", "None"),
        ApiRow::new("footer", "底部扩展动作区域", "Option<El>", "None"),
        ApiRow::new("Empty::for_component", "通过 ConfigProvider::render_empty 钩子按组件解析空状态", "impl Into<String>", "-"),
        ApiRow::new("parts", "语义子部件样式注入", "PartModifiers<EmptyPart>", "Default"),
    ];

    let tokens = vec![
        TokenRow::new("color_text_tertiary", "空状态描述文本前景色", "Color", "rgba(0,0,0,0.45)"),
    ];

    render_doc_page(meta, s, cx, true, demos, apis, tokens)
}
