//! Dedicated Ant Design v6 documentation page for `Radio` & `RadioGroup`
//! (covering all 10 official non-debug demos: basic, disabled, radiogroup, radiogroup-more,
//! radiogroup-block, radiogroup-options, radiobutton, radiogroup-with-name, size,
//! radiobutton-solid).

use antd_rune::data_entry::choice::RadioPart;
use antd_rune::prelude::*;
use rune::{El, col, row};

use crate::catalog::ComponentMeta;
use crate::code_box::{ApiRow, CodeBoxSpec, TokenRow, render_doc_page};
use crate::docs::{mutate_doc, read_doc};
use crate::state::GalleryState;

#[derive(Clone, Default)]
struct RadioLocal {
    disabled: bool,
    opt_v1: String,
    opt_v2: String,
    opt_v3: String,
    opt_v4: String,
}

impl RadioLocal {
    fn seeded() -> Self {
        Self {
            disabled: true,
            opt_v1: "Apple".into(),
            opt_v2: "Apple".into(),
            opt_v3: "Apple".into(),
            opt_v4: "Apple".into(),
        }
    }
}

pub fn render(meta: &ComponentMeta, s: &GalleryState, cx: &UiCtx) -> El {
    let local = cx.store().get_or_insert_with(cx.scope(), "radio", RadioLocal::seeded);
    let rad_dis = read_doc::<RadioLocal>(cx, "radio").disabled;

    let opts = || {
        vec![
            ChoiceOption::new("Hangzhou", "Hangzhou"),
            ChoiceOption::new("Shanghai", "Shanghai"),
            ChoiceOption::new("Beijing", "Beijing"),
            ChoiceOption::new("Chengdu", "Chengdu").disabled(true),
        ]
    };
    let fruit_opts = || {
        vec![
            ChoiceOption::new("Apple", "Apple"),
            ChoiceOption::new("Pear", "Pear"),
            ChoiceOption::new("Orange", "Orange"),
        ]
    };
    let fruit_with_dis = || {
        vec![
            ChoiceOption::new("Apple", "Apple"),
            ChoiceOption::new("Pear", "Pear"),
            ChoiceOption::new("Orange", "Orange").disabled(true),
        ]
    };

    // 1. basic.tsx + disabled.tsx
    let d_basic = col()
        .gap(12.0).items_start()
        .child(
            row().flex_wrap().gap(16.0).center_y()
                .child(Radio::new("rad-doc-single", "Radio", true).build(cx))
                .child(Radio::new("rad-doc-dis-off", "Disabled", false).disabled(rad_dis).build(cx))
                .child(Radio::new("rad-doc-dis-on", "Disabled Checked", true).disabled(rad_dis).build(cx)),
        )
        .child(
            Button::new("Toggle disabled").key("rad-doc-toggle-dis").primary().size(ComponentSize::Small)
                .on_press(|st: &mut GalleryState| mutate_doc::<RadioLocal>(st, "radio", "radio", |l| l.disabled = !l.disabled))
                .build(cx),
        );

    // 2. radiogroup.tsx + radiogroup-more.tsx
    let d_group = col()
        .gap(14.0)
        .child(RadioGroup::new("rad-doc-circle", opts(), s.radio_val.clone()).on_change(|st: &mut GalleryState, v, _| st.radio_val = v.to_owned()).build(cx))
        .child(RadioGroup::new("rad-doc-vert", opts(), s.radio_val.clone()).vertical(true).on_change(|st: &mut GalleryState, v, _| st.radio_val = v.to_owned()).build(cx));

    // 3. radiogroup-block.tsx
    let d_block = col()
        .w_full().gap(12.0)
        .child(RadioGroup::new("rad-doc-blk-def", fruit_opts(), "Apple").block(true).build(cx))
        .child(RadioGroup::new("rad-doc-blk-solid", fruit_opts(), "Apple").option_type(RadioOptionType::Button).button_style(RadioButtonStyle::Solid).block(true).build(cx))
        .child(RadioGroup::new("rad-doc-blk-out", fruit_opts(), "Pear").option_type(RadioOptionType::Button).button_style(RadioButtonStyle::Outline).block(true).build(cx));

    // 4. radiogroup-options.tsx
    let d_options = col()
        .gap(12.0)
        .child(
            RadioGroup::new_strings("rad-doc-opts-plain", ["Apple", "Pear", "Orange"], local.opt_v1)
                .on_change(|st: &mut GalleryState, v, _| mutate_doc::<RadioLocal>(st, "radio", "radio", |l| l.opt_v1 = v.to_owned()))
                .build(cx),
        )
        .child(
            RadioGroup::new("rad-doc-opts-dis", fruit_with_dis(), local.opt_v2)
                .on_change(|st: &mut GalleryState, v, _| mutate_doc::<RadioLocal>(st, "radio", "radio", |l| l.opt_v2 = v.to_owned()))
                .build(cx),
        )
        .child(
            RadioGroup::new("rad-doc-opts-btn", fruit_opts(), local.opt_v3)
                .option_type(RadioOptionType::Button)
                .on_change(|st: &mut GalleryState, v, _| mutate_doc::<RadioLocal>(st, "radio", "radio", |l| l.opt_v3 = v.to_owned()))
                .build(cx),
        )
        .child(
            RadioGroup::new("rad-doc-opts-solid-lg", fruit_with_dis(), local.opt_v4)
                .option_type(RadioOptionType::Button)
                .button_style(RadioButtonStyle::Solid)
                .size(ComponentSize::Large)
                .on_change(|st: &mut GalleryState, v, _| mutate_doc::<RadioLocal>(st, "radio", "radio", |l| l.opt_v4 = v.to_owned()))
                .build(cx),
        );

    // 5. radiobutton.tsx + radiobutton-solid.tsx
    let d_button = col()
        .gap(10.0)
        .child(RadioGroup::new("rad-doc-outline", opts(), s.radio_val.clone()).option_type(RadioOptionType::Button).button_style(RadioButtonStyle::Outline).on_change(|st: &mut GalleryState, v, _| st.radio_val = v.to_owned()).build(cx))
        .child(RadioGroup::new("rad-doc-solid", opts(), s.radio_val.clone()).option_type(RadioOptionType::Button).button_style(RadioButtonStyle::Solid).on_change(|st: &mut GalleryState, v, _| st.radio_val = v.to_owned()).build(cx))
        .child(RadioGroup::new("rad-doc-btn-dis", opts(), "Hangzhou").option_type(RadioOptionType::Button).disabled(true).build(cx));

    // 6. radiogroup-with-name.tsx
    let d_with_name = RadioGroup::new(
        "rad-doc-with-name",
        vec![
            ChoiceOption::new("1", "A"),
            ChoiceOption::new("2", "B"),
            ChoiceOption::new("3", "C"),
            ChoiceOption::new("4", "D"),
        ],
        "1",
    )
    .name("radiogroup")
    .map_part(RadioPart::Indicator, |el_n, _| el_n)
    .build(cx);

    // 7. size.tsx
    let d_size = col()
        .gap(10.0)
        .child(RadioGroup::new("rad-doc-lg", opts(), s.radio_val.clone()).option_type(RadioOptionType::Button).size(ComponentSize::Large).on_change(|st: &mut GalleryState, v, _| st.radio_val = v.to_owned()).build(cx))
        .child(RadioGroup::new("rad-doc-md", opts(), s.radio_val.clone()).option_type(RadioOptionType::Button).size(ComponentSize::Middle).on_change(|st: &mut GalleryState, v, _| st.radio_val = v.to_owned()).build(cx))
        .child(RadioGroup::new("rad-doc-sm", opts(), s.radio_val.clone()).option_type(RadioOptionType::Button).button_style(RadioButtonStyle::Solid).size(ComponentSize::Small).on_change(|st: &mut GalleryState, v, _| st.radio_val = v.to_owned()).build(cx));

    render_doc_page(
        meta, s, cx, true,
        vec![
            CodeBoxSpec::new("radio-basic", "基本与不可用", "16×16 无锯齿同心圆点单选框，支持 Toggle disabled 动态切换禁用状态。", "Radio::new(\"rad\", \"Radio\", true).disabled(false).build(cx)", d_basic),
            CodeBoxSpec::new("radio-group", "单选组合与垂直排列", "支持方向键在启用选项间切换、横向换行及 vertical(true) 垂直堆叠。", "RadioGroup::new(\"rg\", options, val).vertical(true).build(cx)", d_group),
            CodeBoxSpec::new("radio-block", "Block 单选组合", "block(true) 将单选组横向拉满容器并等分选项宽度。", "RadioGroup::new(\"rg-blk\", opts, \"Apple\").option_type(RadioOptionType::Button).block(true).build(cx)", d_block).ribbon("5.21+"),
            CodeBoxSpec::new("radio-options", "配置方式生成 (options / new_strings)", "通过纯字符串数组或 ChoiceOption（含单项 disabled）快速构建默认或按钮风格组合。", "RadioGroup::new_strings(\"rg\", [\"Apple\", \"Pear\", \"Orange\"], \"Apple\").build(cx)", d_options),
            CodeBoxSpec::new("radio-button", "描边、填底按钮样式与禁用", "Outline / Solid 风格配合相邻 1px 共享边框。", "RadioGroup::new(\"rg-btn\", opts, val).option_type(RadioOptionType::Button).button_style(RadioButtonStyle::Solid).build(cx)", d_button),
            CodeBoxSpec::new("radio-with-name", "统一组名与无障碍语义 (name)", "为所有子单选框配置共享组名与无障碍角色关联。", "RadioGroup::new(\"rg\", opts, \"1\").name(\"radiogroup\").build(cx)", d_with_name),
            CodeBoxSpec::new("radio-size", "大、中、小三种大小", "Large (40px) / Middle (32px) / Small (24px) 按钮组合尺寸。", "RadioGroup::new(\"rg-lg\", opts, val).option_type(RadioOptionType::Button).size(ComponentSize::Large).build(cx)", d_size),
        ],
        vec![
            ApiRow::new("RadioGroup::new / new_strings", "结构化选项列表或纯字符串切片构造器", "Vec<ChoiceOption> / IntoIterator<Into<String>>", "[]"),
            ApiRow::new("name / option_type / button_style", "共享组名、圆点/按钮类型及描边/填底风格", "Option<String> / RadioOptionType / RadioButtonStyle", "Default / Outline"),
            ApiRow::new("size / vertical / block / disabled", "尺寸、垂直排列、等宽铺满、整组/单项禁用", "ComponentSize / bool", "Middle / false"),
            ApiRow::new("parts / map_part / map_root", "RadioPart 语义子节点定制钩子", "PartModifiers<RadioPart>", "-"),
        ],
        vec![
            TokenRow::new("radioSize / dotSize", "单选圆框与中心白点尺寸", "f32", "16.0 / 6.0"),
            TokenRow::new("buttonSolidCheckedBg", "实心单选按钮激活背景色", "Color", "#1677FF"),
        ],
    )
}
