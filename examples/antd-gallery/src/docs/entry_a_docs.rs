//! Dedicated doc pages for Data Entry Part A (`checkbox`, `form`).
//! `auto-complete`, `cascader`, `color-picker`, `date-picker`, `input`, `input-number`,
//! and `mentions` are implemented in standalone `*_doc.rs` modules.

use antd_rune::prelude::*;
use rune::{El, col, row};

use crate::catalog::ComponentMeta;
use crate::code_box::{ApiRow, CodeBoxSpec, TokenRow, render_doc_page};
use crate::docs::{mutate_doc, read_doc};
use crate::state::GalleryState;

#[path = "entry_a_form.rs"]
mod entry_a_form;

#[derive(Clone)]
struct CheckboxLocal {
    ctrl_checked: bool,
    ctrl_disabled: bool,
    grp_plain: Vec<String>,
    grp_mixed: Vec<String>,
    grp_vert: Vec<String>,
    grid_vals: Vec<String>,
}

impl Default for CheckboxLocal {
    fn default() -> Self {
        Self {
            ctrl_checked: true,
            ctrl_disabled: false,
            grp_plain: vec!["Apple".into()],
            grp_mixed: vec!["Pear".into()],
            grp_vert: vec!["Orange".into()],
            grid_vals: vec!["A".into(), "C".into()],
        }
    }
}

fn toggle_vec_item(list: &mut Vec<String>, val: &str) {
    if let Some(pos) = list.iter().position(|x| x == val) {
        list.remove(pos);
    } else {
        list.push(val.to_owned());
    }
}

pub fn render(
    meta: &ComponentMeta,
    s: &GalleryState,
    cx: &UiCtx,
) -> El {
    match meta.slug {
        "checkbox" => doc_checkbox(meta, s, cx),
        _ => entry_a_form::doc_form(meta, s, cx),
    }
}

fn doc_checkbox(meta: &ComponentMeta, s: &GalleryState, cx: &UiCtx) -> El {
    let local: CheckboxLocal = read_doc(cx, "cb");
    let (ctrl_chk, ctrl_dis, grp_plain, grp_mixed, grp_vert, grid_vals) = (
        local.ctrl_checked,
        local.ctrl_disabled,
        local.grp_plain,
        local.grp_mixed,
        local.grp_vert,
        local.grid_vals,
    );

    let d_basic = Checkbox::new("cb-doc-single", s.single_checked)
        .label("Checkbox")
        .on_change(|st: &mut GalleryState| st.single_checked = !st.single_checked)
        .build(cx);

    let d_disabled = col()
        .gap(10.0)
        .child(Checkbox::new("cb-doc-dis1", false).label("Disabled").disabled(true).build(cx))
        .child(Checkbox::new("cb-doc-dis-ind", false).indeterminate(true).label("Indeterminate Disabled").disabled(true).build(cx))
        .child(Checkbox::new("cb-doc-dis2", true).label("Checked Disabled").disabled(true).build(cx));

    let ctrl_lbl = format!(
        "{}-{}",
        if ctrl_chk { "Checked" } else { "Unchecked" },
        if ctrl_dis { "Disabled" } else { "Enabled" }
    );
    let d_controller = col()
        .gap(12.0)
        .child(
            Checkbox::new("cb-doc-ctrl", ctrl_chk)
                .label(ctrl_lbl)
                .disabled(ctrl_dis)
                .on_change(|st: &mut GalleryState| mutate_doc::<CheckboxLocal>(st, "checkbox", "cb", |l| l.ctrl_checked = !l.ctrl_checked))
                .build(cx),
        )
        .child(
            row()
                .gap(8.0)
                .child(
                    Button::new(if ctrl_chk { "Uncheck" } else { "Check" })
                        .key("cb-doc-ctrl-chk-btn")
                        .primary()
                        .size(ComponentSize::Small)
                        .on_press(|st: &mut GalleryState| mutate_doc::<CheckboxLocal>(st, "checkbox", "cb", |l| l.ctrl_checked = !l.ctrl_checked))
                        .build(cx),
                )
                .child(
                    Button::new(if ctrl_dis { "Enable" } else { "Disable" })
                        .key("cb-doc-ctrl-dis-btn")
                        .primary()
                        .size(ComponentSize::Small)
                        .on_press(|st: &mut GalleryState| mutate_doc::<CheckboxLocal>(st, "checkbox", "cb", |l| l.ctrl_disabled = !l.ctrl_disabled))
                        .build(cx),
                ),
        );

    let d_group = col()
        .gap(12.0)
        .child(
            CheckboxGroup::new(
                "cb-doc-grp-1",
                vec![ChoiceOption::new("Apple", "Apple"), ChoiceOption::new("Pear", "Pear"), ChoiceOption::new("Orange", "Orange")],
                grp_plain,
            )
            .on_toggle(|st: &mut GalleryState, val, _| mutate_doc::<CheckboxLocal>(st, "checkbox", "cb", |l| toggle_vec_item(&mut l.grp_plain, val)))
            .build(cx),
        )
        .child(
            CheckboxGroup::new(
                "cb-doc-grp-2",
                vec![
                    ChoiceOption::new("Apple", "Apple"),
                    ChoiceOption::new("Pear", "Pear"),
                    ChoiceOption::new("Orange", "Orange (Disabled)").disabled(true),
                ],
                grp_mixed,
            )
            .on_toggle(|st: &mut GalleryState, val, _| mutate_doc::<CheckboxLocal>(st, "checkbox", "cb", |l| toggle_vec_item(&mut l.grp_mixed, val)))
            .build(cx),
        )
        .child(
            CheckboxGroup::new(
                "cb-doc-grp-vert",
                vec![ChoiceOption::new("Apple", "Apple"), ChoiceOption::new("Pear", "Pear"), ChoiceOption::new("Orange", "Orange")],
                grp_vert,
            )
            .vertical(true)
            .on_toggle(|st: &mut GalleryState, val, _| mutate_doc::<CheckboxLocal>(st, "checkbox", "cb", |l| toggle_vec_item(&mut l.grp_vert, val)))
            .build(cx),
        );

    let all_opts = ["Apple", "Pear", "Orange"];
    let all_checked = s.checked_list.len() == all_opts.len();
    let indet = !s.checked_list.is_empty() && !all_checked;
    let d_all = col()
        .gap(12.0)
        .child(
            Checkbox::new("cb-doc-all", all_checked)
                .indeterminate(indet)
                .label("Check all (全选 / 半选)")
                .on_change(|st: &mut GalleryState| {
                    if st.checked_list.len() == 3 {
                        st.checked_list.clear();
                    } else {
                        st.checked_list = vec!["Apple".into(), "Pear".into(), "Orange".into()];
                    }
                })
                .build(cx),
        )
        .child(Divider::new().margin(4.0).build(cx))
        .child(
            CheckboxGroup::new(
                "cb-doc-grp",
                vec![ChoiceOption::new("Apple", "Apple"), ChoiceOption::new("Pear", "Pear"), ChoiceOption::new("Orange", "Orange")],
                s.checked_list.clone(),
            )
            .on_toggle(|st: &mut GalleryState, val, _| toggle_vec_item(&mut st.checked_list, val))
            .build(cx),
        );

    let grid_item = |v: &'static str| {
        let on = grid_vals.iter().any(|x| x == v);
        Col::new(
            8,
            Checkbox::new(format!("cb-doc-grid-{v}"), on)
                .label(v)
                .on_change(move |st: &mut GalleryState| mutate_doc::<CheckboxLocal>(st, "checkbox", "cb", |l| toggle_vec_item(&mut l.grid_vals, v)))
                .build(cx),
        )
    };
    let d_layout = col()
        .gap(10.0)
        .child(
            Row::new()
                .gutter(8.0, 10.0)
                .col(grid_item("A")).col(grid_item("B")).col(grid_item("C"))
                .col(grid_item("D")).col(grid_item("E"))
                .build(cx),
        )
        .child(Text::new(format!("已勾选: [{}]", grid_vals.join(", "))).secondary().build(cx));

    render_doc_page(
        meta,
        s,
        cx,
        true,
        vec![
            CodeBoxSpec::new("chk-basic", "基本用法", "简单的 checkbox，支持点击及键盘空格切换。", "Checkbox::new(\"chk\", s.checked).label(\"Checkbox\").on_change(...).build(&theme)", d_basic),
            CodeBoxSpec::new("chk-disabled", "不可用", "checkbox 不可用状态（未选禁用、半选禁用、已选禁用）。", "Checkbox::new(\"d\", false).indeterminate(true).disabled(true).build(&theme)", d_disabled),
            CodeBoxSpec::new("chk-controller", "受控的 Checkbox", "联动外部按钮实时控制 Checkbox 的选中与禁用状态。", "Checkbox::new(\"c\", checked).disabled(disabled).on_change(...).build(&theme)", d_controller),
            CodeBoxSpec::new("chk-group", "Checkbox 组", "方便的从选项数组生成多选框组，支持单项禁用与纵向布局。", "CheckboxGroup::new(\"grp\", options, selected).vertical(false).on_toggle(...).build(&theme)", d_group),
            CodeBoxSpec::new("chk-all", "全选与半选 (indeterminate)", "在实现全选效果时，indeterminate 属性负责表现部分选中的方块态。", "Checkbox::new(\"all\", all_checked).indeterminate(indet).build(&theme)", d_all),
            CodeBoxSpec::new("chk-layout", "栅格布局", "Checkbox 与 Grid Row/Col 组合使用，可实现灵活的多列网格排布。", "Row::new().gutter(8.0, 10.0).col(Col::new(8, Checkbox::new(...).build(&theme))).build(&theme)", d_layout),
        ],
        vec![
            ApiRow::new("checked", "指定当前是否选中", "bool", "false"),
            ApiRow::new("indeterminate", "设置半选状态样式，只负责视觉呈现", "bool", "false"),
            ApiRow::new("disabled", "失效状态", "bool", "false"),
            ApiRow::new("label / aria_label", "文本标签 / 无障碍朗读名称", "Option<String>", "None"),
            ApiRow::new("on_change", "勾选变化时的回调函数", "Fn(&mut S)", "-"),
            ApiRow::new("CheckboxGroup::options", "指定可选项及单项 disabled 配置", "Vec<ChoiceOption>", "[]"),
            ApiRow::new("CheckboxGroup::vertical", "是否纵向排列多选组", "bool", "false"),
            ApiRow::new("CheckboxGroup::on_toggle", "切换某项选中状态回调", "Fn(&mut S, &str, &mut Tx)", "-"),
        ],
        vec![
            TokenRow::new("controlInteractiveSize", "复选方框尺寸", "f32", "16.0"),
            TokenRow::new("borderRadiusSM", "复选方框圆角", "f32", "4.0"),
            TokenRow::new("colorPrimary", "选中填充及悬浮边框色", "Color", "#1677FF"),
            TokenRow::new("colorBgContainerDisabled", "禁用态背景色", "Color", "rgba(0,0,0,0.04)"),
        ],
    )
}
