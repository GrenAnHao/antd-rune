//! Dedicated doc pages for Data Entry Part B (`switch`, `transfer`, `upload`).
//! `radio`, `rate`, `select`, `slider`, `time-picker`, and `tree-select` live in standalone
//! `*_doc.rs` files.

#[path = "entry_b_pick_transfer.rs"]
mod entry_b_pick_transfer;

use antd_rune::prelude::*;
use rune::{El, col};

use crate::catalog::ComponentMeta;
use crate::code_box::{ApiRow, CodeBoxSpec, TokenRow, render_doc_page};
use crate::docs::{mutate_doc, read_doc};
use crate::state::GalleryState;

#[derive(Clone)]
struct SwitchLocal { disabled: bool }
impl Default for SwitchLocal {
    fn default() -> Self { Self { disabled: true } }
}

pub fn render(
    meta: &ComponentMeta,
    s: &GalleryState,
    cx: &UiCtx,
) -> El {
    match meta.slug {
        "switch" => doc_switch(meta, s, cx),
        "transfer" => entry_b_pick_transfer::doc_transfer(meta, s, cx),
        _ => entry_b_pick_transfer::doc_upload(meta, s, cx),
    }
}

fn doc_switch(meta: &ComponentMeta, s: &GalleryState, cx: &UiCtx) -> El {
    let sw_dis = read_doc::<SwitchLocal>(cx, "switch").disabled;

    let d_basic = Switch::new("sw-doc-1", s.switch_on)
        .on_change(|st: &mut GalleryState| st.switch_on = !st.switch_on)
        .build(cx);

    let d_disabled = col()
        .gap(8.0)
        .items_start()
        .child(Switch::new("sw-doc-dis", true).disabled(sw_dis).build(cx))
        .child(
            Button::new("Toggle disabled")
                .key("sw-doc-toggle-dis")
                .primary()
                .on_press(|st: &mut GalleryState| {
                    mutate_doc::<SwitchLocal>(st, "switch", "switch", |l| l.disabled = !l.disabled);
                })
                .build(cx),
        );

    let d_text = col()
        .gap(16.0)
        .items_start()
        .child(
            Switch::new("sw-doc-txt", true)
                .checked_children("On")
                .unchecked_children("Off")
                .build(cx),
        )
        .child(
            Switch::new("sw-doc-num", true)
                .checked_children("1")
                .unchecked_children("0")
                .build(cx),
        )
        .child(
            Switch::new("sw-doc-ic", true)
                .checked_icon(&icons::CHECK)
                .unchecked_icon(&icons::CLOSE)
                .build(cx),
        )
        .child(
            Switch::new("sw-doc-ic-txt", true)
                .checked_icon(&icons::SMILE)
                .checked_children("Happy")
                .unchecked_icon(&icons::FROWN)
                .unchecked_children("Sad")
                .build(cx),
        );

    let d_size = col()
        .gap(5.0)
        .items_start()
        .child(Switch::new("sw-doc-md", true).build(cx))
        .child(
            Switch::new("sw-doc-sm", s.switch_small_on)
                .small(true)
                .on_change(|st: &mut GalleryState| st.switch_small_on = !st.switch_small_on)
                .build(cx),
        );

    let d_loading = col()
        .gap(5.0)
        .items_start()
        .child(Switch::new("sw-doc-load", true).loading(true).build(cx))
        .child(Switch::new("sw-doc-load-sm", false).small(true).loading(true).build(cx));

    render_doc_page(
        meta,
        s,
        cx,
        true,
        vec![
            CodeBoxSpec::new("sw-basic", "基本", "最简单的用法，0.2s ease-in-out 平滑过渡把手与点击弥散 <Wave /> 波纹。", "Switch::new(\"sw\", s.on).on_change(|st| st.on = !st.on).build(&theme)", d_basic),
            CodeBoxSpec::new("sw-disabled", "不可用", "Switch 失效状态（禁用后隐藏把手阴影并屏蔽交互与波纹）。", "Switch::new(\"sw\", true).disabled(true).build(&theme)", d_disabled),
            CodeBoxSpec::new("sw-text", "文字和图标", "带有文字和图标，轨道宽度由左右最长文案与官方 SVG 图标自然撑开并平滑滑移切换。", "Switch::new(\"sw\", true).checked_icon(&icons::CHECK).unchecked_icon(&icons::CLOSE).build(&theme)", d_text),
            CodeBoxSpec::new("sw-size", "两种大小", "size=\"small\" 表示小号开关（28×16），默认为标准 44×22 尺寸。", "Switch::new(\"sw-sm\", s.on).small(true).on_change(...).build(&theme)", d_size),
            CodeBoxSpec::new("sw-loading", "加载中", "标识开关操作仍在执行中，把手内嵌官方 SPINNING LoadingOutlined 图标并屏蔽交互与阴影。", "Switch::new(\"sw\", true).loading(true).build(&theme)", d_loading),
        ],
        vec![
            ApiRow::new("checked", "指定当前是否选中", "bool", "false"),
            ApiRow::new("size / small", "开关大小 (Middle 44×22 / Small 28×16)", "ComponentSize / bool", "Middle / false"),
            ApiRow::new("disabled", "是否禁用", "bool", "false"),
            ApiRow::new("loading", "加载中的开关", "bool", "false"),
            ApiRow::new("wave", "是否开启点击弥散 <Wave /> 波纹效果", "bool", "true"),
            ApiRow::new("checked_children / unchecked_children", "开启与关闭状态内嵌文字", "Option<String>", "None"),
            ApiRow::new("checked_icon / unchecked_icon", "开启与关闭状态内嵌官方 SVG 图标", "Option<&'static Icon>", "None"),
            ApiRow::new("on_change", "变化时的回调函数（受控模式）", "Fn(&mut S)", "-"),
            ApiRow::new("on_click", "点击时的回调函数（兼容非受控点击监听）", "Fn(&mut S)", "-"),
        ],
        vec![
            TokenRow::new("trackHeight / trackHeightSM", "标准 / 小号开关轨道高度", "f32", "22.0 / 16.0"),
            TokenRow::new("trackMinWidth / SM", "标准 / 小号开关最小宽度", "f32", "44.0 / 28.0"),
            TokenRow::new("handleSize / handleSizeSM", "标准 / 小号圆形把手直径", "f32", "18.0 / 12.0"),
            TokenRow::new("trackPadding", "把手与轨道内边距", "f32", "2.0"),
            TokenRow::new("innerMinMargin / MaxMargin", "内容区域最小/最大水平留白", "f32", "9.0 / 24.0"),
            TokenRow::new("handleShadow", "开关把手底部柔和投影", "Shadow", "0 2px 4px rgba(0,35,11,0.2)"),
        ],
    )
}
