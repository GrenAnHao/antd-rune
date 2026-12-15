//! Dedicated Ant Design v6 documentation page for `Rate` (covering all 8 official
//! demos: basic, size, half, text, disabled, clear, character, character-function).

use antd_rune::data_entry::slider_rate::RatePart;
use antd_rune::icons;
use antd_rune::prelude::*;
use rune::{El, col, row, text};

use crate::catalog::ComponentMeta;
use crate::code_box::{ApiRow, CodeBoxSpec, TokenRow, render_doc_page};
use crate::docs::{mutate_doc, read_doc};
use crate::state::GalleryState;

#[derive(Clone)]
struct RateLocal {
    tip_val: f32,
}

impl Default for RateLocal {
    fn default() -> Self {
        Self { tip_val: 3.0 }
    }
}

pub fn render(meta: &ComponentMeta, s: &GalleryState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let tip_val = read_doc::<RateLocal>(cx, "rate").tip_val;
    let tip_labels = ["terrible", "bad", "normal", "good", "wonderful"];
    let cur_tip = if tip_val >= 1.0 {
        tip_labels.get((tip_val.round() as usize).saturating_sub(1)).copied().unwrap_or("")
    } else {
        ""
    };

    // 1. basic.tsx
    let d_basic = Rate::new("rate-doc-basic", 0.0).build(cx);

    // 2. size.tsx
    let d_size = col()
        .gap(12.0)
        .child(row().gap(12.0).center_y().child(Rate::new("rate-doc-sz-lg", 0.0).size(ComponentSize::Large).build(cx)).child(text("Large (25px)").font(theme.font_sm()).color(theme.color_text_tertiary)))
        .child(row().gap(12.0).center_y().child(Rate::new("rate-doc-sz-md", 0.0).size(ComponentSize::Middle).build(cx)).child(text("Middle (20px)").font(theme.font_sm()).color(theme.color_text_tertiary)))
        .child(row().gap(12.0).center_y().child(Rate::new("rate-doc-sz-sm", 0.0).size(ComponentSize::Small).build(cx)).child(text("Small (15px)").font(theme.font_sm()).color(theme.color_text_tertiary)));

    // 3. half.tsx
    let d_half = row()
        .flex_wrap().gap(16.0).center_y()
        .child(
            Rate::new("rate-doc-half", s.rate_val)
                .allow_half(true)
                .on_change(|st: &mut GalleryState, v, _| st.rate_val = v)
                .build(cx),
        )
        .child(Tag::new(format!("{:.1} 星", s.rate_val)).color(TagColor::Warning).build(cx));

    // 4. text.tsx
    let d_tooltips = row()
        .flex_wrap().gap(14.0).center_y()
        .child(
            Rate::new("rate-doc-tips", tip_val)
                .tooltips(tip_labels)
                .on_change(|st: &mut GalleryState, v, _| mutate_doc::<RateLocal>(st, "rate", "rate", |l| l.tip_val = v))
                .build(cx),
        )
        .child(text(if cur_tip.is_empty() { "未评分" } else { cur_tip }).font(theme.font_base()).color(theme.color_text_secondary));

    // 5. disabled.tsx
    let d_disabled = Rate::new("rate-doc-disabled", 2.0).disabled(true).build(cx);

    // 6. clear.tsx
    let d_clear = col()
        .gap(12.0)
        .child(
            row().gap(12.0).center_y()
                .child(Rate::new("rate-doc-clr-yes", 3.0).allow_clear(true).build(cx))
                .child(text("allowClear: true").font(theme.font_sm()).color(theme.color_text_secondary)),
        )
        .child(
            row().gap(12.0).center_y()
                .child(Rate::new("rate-doc-clr-no", 3.0).allow_clear(false).build(cx))
                .child(text("allowClear: false").font(theme.font_sm()).color(theme.color_text_secondary)),
        );

    // 7. character.tsx
    let d_char = col()
        .gap(12.0)
        .child(Rate::new("rate-doc-heart", 0.0).allow_half(true).character_icon(&icons::HEART_FILLED).color(hex(0xEB2F96)).build(cx))
        .child(Rate::new("rate-doc-letter", 0.0).allow_half(true).character("A").font_size(36.0).build(cx))
        .child(Rate::new("rate-doc-cjk", 0.0).allow_half(true).character("好").build(cx));

    // 8. character-function.tsx
    let d_char_fn = col()
        .gap(12.0)
        .child(
            Rate::new("rate-doc-fn-num", 2.0)
                .character_fn(|idx, ui_cx| text(format!("{}", idx + 1)).font(ui_cx.theme().font_strong()))
                .build(cx),
        )
        .child(
            Rate::new("rate-doc-fn-ic", 3.0)
                .character_fn(|idx, ui_cx| {
                    let ic = match idx {
                        0 | 1 => &icons::FROWN,
                        2 => &icons::SMILE,
                        _ => &icons::LIKE,
                    };
                    AntIcon::new(ic).size(20.0).color(ui_cx.theme().color_text).build(ui_cx)
                })
                .map_part(RatePart::Star, |el_n, _| el_n)
                .build(cx),
        );

    render_doc_page(
        meta, s, cx, true,
        vec![
            CodeBoxSpec::new("rate-basic", "基本用法", "最简单的 5 星评分用法。", "Rate::new(\"rate\", 0.0).build(cx)", d_basic),
            CodeBoxSpec::new("rate-size", "三种尺寸", "支持 Large (25px) / Middle (20px) / Small (15px) 三种尺寸评分。", "Rate::new(\"rate\", 0.0).size(ComponentSize::Large).build(cx)", d_size).ribbon("6.0+"),
            CodeBoxSpec::new("rate-half", "半星与键盘微调", "开启 allow_half(true) 支持半星点击及键盘方向键按 0.5 步进。", "Rate::new(\"rate\", s.rate_val).allow_half(true).build(cx)", d_half),
            CodeBoxSpec::new("rate-tooltips", "文案展现与悬停提示", "通过 tooltips 为每一级星标配置悬停气泡与描述文案。", "Rate::new(\"rate\", v).tooltips(labels).build(cx)", d_tooltips),
            CodeBoxSpec::new("rate-disabled", "只读 (disabled)", "只读态无法点击、悬停预览或键盘交互。", "Rate::new(\"rate\", 2.0).disabled(true).build(cx)", d_disabled),
            CodeBoxSpec::new("rate-clear", "清除状态 (allowClear)", "控制再次点击当前星级是否重置为 0。", "Rate::new(\"rate\", 3.0).allow_clear(false).build(cx)", d_clear),
            CodeBoxSpec::new("rate-char", "自定义字符与尺寸", "支持 HEART_FILLED 图标、font_size(36.0) 大字号字符或中文字符。", "Rate::new(\"rate\", 0.0).character(\"A\").font_size(36.0).allow_half(true).build(cx)", d_char),
            CodeBoxSpec::new("rate-char-fn", "函数按位自定义字符 (character_fn)", "character_fn(|idx, cx| ...) 按 0 起始索引定制每颗星字符或图标。", "Rate::new(\"rate\", 2.0).character_fn(|i, cx| ...).build(cx)", d_char_fn),
        ],
        vec![
            ApiRow::new("value / count", "当前评分与星数", "f32 / usize", "0.0 / 5"),
            ApiRow::new("allow_half / allow_clear / disabled", "半星 / 点击清除 / 只读", "bool", "false / true / false"),
            ApiRow::new("character / character_slot / character_fn", "自定义字符、Slot 或按索引渲染函数", "String / Slot / Fn(usize, &UiCtx) -> El", "STAR_FILLED"),
            ApiRow::new("font_size / tooltips / on_hover_change", "自定义字号、提示文案及悬停预览回调", "f32 / Vec<String> / Fn", "-"),
            ApiRow::new("parts / map_part / map_root", "RatePart 语义子节点定制钩子", "PartModifiers<RatePart>", "-"),
        ],
        vec![
            TokenRow::new("starColor / starBg", "点亮星星金色 / 未点亮底色", "Color", "#FADB14 / rgba(0,0,0,0.06)"),
            TokenRow::new("starSize / SM / LG", "中 / 小 / 大星星尺寸", "f32", "20.0 / 15.0 / 25.0"),
        ],
    )
}
