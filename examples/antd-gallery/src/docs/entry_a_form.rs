//! Submodule for `Form` documentation page (`Mentions` lives in `mentions_doc.rs`).

use antd_rune::data_entry::form::{FormLabelAlign, RequiredMark};
use antd_rune::prelude::*;
use rune::{El, TextEdit, col, row};

use crate::catalog::ComponentMeta;
use crate::code_box::{ApiRow, CodeBoxSpec, TokenRow, render_doc_page};
use crate::docs::{mutate_doc, read_doc};
use crate::state::GalleryState;

#[derive(Clone)]
struct FormMentionsDemoState {
    req_mark: RequiredMark,
    form_disabled: bool,
    form_variant: Variant,
    form_size: ComponentSize,
    fb_is_warning: bool,
    dis_check: bool,
    dis_radio: String,
    dis_switch: bool,
}

impl Default for FormMentionsDemoState {
    fn default() -> Self {
        Self {
            req_mark: RequiredMark::Optional,
            form_disabled: true,
            form_variant: Variant::Filled,
            form_size: ComponentSize::Middle,
            fb_is_warning: true,
            dis_check: true,
            dis_radio: "apple".into(),
            dis_switch: true,
        }
    }
}

pub(super) fn doc_form(
    meta: &ComponentMeta,
    s: &GalleryState,
    cx: &UiCtx,
) -> El {
    let lay_key = match s.form_layout {
        FormLayout::Horizontal => "Horizontal",
        FormLayout::Vertical => "Vertical",
        FormLayout::Inline => "Inline",
    };
    let lay = s.form_layout;

    let d_layout = col()
        .gap(14.0)
        .child(
            RadioGroup::new(
                "form-doc-lay",
                vec![
                    ChoiceOption::new("Horizontal", "Horizontal"),
                    ChoiceOption::new("Vertical", "Vertical"),
                    ChoiceOption::new("Inline", "Inline"),
                ],
                lay_key,
            )
            .option_type(RadioOptionType::Button)
            .on_change(|st: &mut GalleryState, v, _| {
                st.form_layout = match v {
                    "Vertical" => FormLayout::Vertical,
                    "Inline" => FormLayout::Inline,
                    _ => FormLayout::Horizontal,
                };
            })
            .build(cx),
        )
        .child(
            Form::new()
                .key("form-doc-inst")
                .layout(lay)
                .item(
                    FormItem::new(
                        "fi-doc-name",
                        Input::new("form-doc-name-in", &s.form_name)
                            .placeholder("请输入服务名称")
                            .status_opt(s.form_error.as_ref().map(|_| ValidateStatus::Error))
                            .on_edit(|st: &mut GalleryState| &mut st.form_name)
                            .on_change(|st: &mut GalleryState, _| {
                                if !st.form_name.text.trim().is_empty() {
                                    st.form_error = None;
                                }
                            })
                            .build(cx),
                    )
                    .label("Service Name")
                    .required(true)
                    .layout(lay)
                    .error(s.form_error.as_deref())
                    .build(cx),
                )
                .item(
                    FormItem::new(
                        "fi-doc-desc",
                        Input::new("form-doc-desc-in", &s.form_desc)
                            .placeholder("服务描述")
                            .on_edit(|st: &mut GalleryState| &mut st.form_desc)
                            .build(cx),
                    )
                    .label("Description")
                    .layout(lay)
                    .extra("选填：展示在控件下方的辅助提示文案")
                    .build(cx),
                )
                .build(cx),
        )
        .child(
            row()
                .flex_wrap().gap(8.0)
                .child(
                    Button::new("Submit 校验提交")
                        .key("form-doc-submit")
                        .primary()
                        .on_press(|st: &mut GalleryState| {
                            if st.form_name.text.trim().is_empty() {
                                st.form_error = Some("请输入必填的 Service Name！".into());
                            } else {
                                st.form_error = None;
                                st.feedback.message.success(format!("表单校验通过: {}", st.form_name.text.trim()));
                            }
                        })
                        .build(cx),
                )
                .child(
                    Button::new("清空触发校验")
                        .key("form-doc-clear-err")
                        .danger(true)
                        .on_press(|st: &mut GalleryState| {
                            st.form_name = TextEdit::default();
                            st.form_error = Some("Service Name 不能为空 (role=\"alert\")".into());
                        })
                        .build(cx),
                ),
        );

    let fm: FormMentionsDemoState = read_doc(cx, "state");
    let (req_mark, form_dis, form_var, form_sz, fb_warn, dis_chk, dis_rad, dis_sw) = (
        fm.req_mark,
        fm.form_disabled,
        fm.form_variant,
        fm.form_size,
        fm.fb_is_warning,
        fm.dis_check,
        fm.dis_radio,
        fm.dis_switch,
    );
    let rm_key = match req_mark {
        RequiredMark::Default => "Default",
        RequiredMark::Optional => "Optional",
        RequiredMark::Hidden => "Hidden",
        RequiredMark::Customize => "Customize",
    };
    let empty_ed = TextEdit::default();
    let d_req_mark = Form::new()
        .key("form-doc-rm")
        .layout(FormLayout::Vertical)
        .max_width(520.0)
        .item(
            FormItem::new(
                "fi-rm-mode",
                RadioGroup::new(
                    "form-rm-sw",
                    vec![
                        ChoiceOption::new("Default", "Default"),
                        ChoiceOption::new("Optional", "Optional"),
                        ChoiceOption::new("Hidden", "Hidden"),
                        ChoiceOption::new("Customize", "Customize"),
                    ],
                    rm_key,
                )
                .option_type(RadioOptionType::Button)
                .on_change(|st: &mut GalleryState, v, _| {
                    mutate_doc::<FormMentionsDemoState>(st, "form", "state", |l| {
                        l.req_mark = match v {
                            "Optional" => RequiredMark::Optional,
                            "Hidden" => RequiredMark::Hidden,
                            "Customize" => RequiredMark::Customize,
                            _ => RequiredMark::Default,
                        };
                    });
                })
                .build(cx),
            )
            .label("Required Mark")
            .required_mark(req_mark)
            .layout(FormLayout::Vertical)
            .build(cx),
        )
        .item(
            FormItem::new("fi-rm-a", Input::new("form-rm-a-in", &empty_ed).placeholder("input placeholder").build(cx))
                .label("Field A")
                .required(true)
                .required_mark(req_mark)
                .tooltip("This is a required field")
                .layout(FormLayout::Vertical)
                .build(cx),
        )
        .item(
            FormItem::new("fi-rm-b", Input::new("form-rm-b-in", &empty_ed).placeholder("input placeholder").build(cx))
                .label("Field B")
                .required_mark(req_mark)
                .tooltip("Tooltip with info icon")
                .layout(FormLayout::Vertical)
                .build(cx),
        )
        .build(cx);

    let ok_ed = TextEdit::new("ant-design-v6");
    let warn_ed = TextEdit::new("http://insecure.local");
    let err_ed = TextEdit::new("invalid");
    let val_ed = TextEdit::new("checking-unique-id...");
    let d_validation = col()
        .gap(10.0)
        .child(
            Form::new()
                .key("form-doc-val")
                .layout(FormLayout::Horizontal)
                .max_width(560.0)
                .item(
                    FormItem::new("fi-val-ok", Input::new("fi-val-ok-in", &ok_ed).build(cx))
                        .label("Success").layout(FormLayout::Horizontal).has_feedback(true)
                        .success(Some("校验通过")).build(cx),
                )
                .item(
                    FormItem::new(
                        "fi-val-warn",
                        Input::new("fi-val-warn-in", &warn_ed)
                            .status(if fb_warn { ValidateStatus::Warning } else { ValidateStatus::Error })
                            .build(cx),
                    )
                    .label("Warning / Toggle")
                    .layout(FormLayout::Horizontal)
                    .has_feedback(true)
                    .status(if fb_warn { ValidateStatus::Warning } else { ValidateStatus::Error })
                    .help(if fb_warn { "非阻塞警告：建议使用 HTTPS 地址" } else { "阻塞错误：必须使用 HTTPS" })
                    .build(cx),
                )
                .item(
                    FormItem::new("fi-val-err", Input::new("fi-val-err-in", &err_ed).status(ValidateStatus::Error).build(cx))
                        .label("Fail").layout(FormLayout::Horizontal).has_feedback(true)
                        .error(Some("Should be combination of numbers & alphabets")).build(cx),
                )
                .item(
                    FormItem::new("fi-val-ing", Input::new("fi-val-ing-in", &val_ed).build(cx))
                        .label("Validating").layout(FormLayout::Horizontal).has_feedback(true)
                        .validating(Some("The information is being validated...")).build(cx),
                )
                .build(cx),
        )
        .child(
            Button::new(if fb_warn { "切换为 Error 校验" } else { "切换为 Warning 非阻塞校验" })
                .key("form-val-toggle")
                .size(ComponentSize::Small)
                .on_press(|st: &mut GalleryState| mutate_doc::<FormMentionsDemoState>(st, "form", "state", |l| l.fb_is_warning = !l.fb_is_warning))
                .build(cx),
        );

    let dis_in_ed = TextEdit::new("Disabled form field");
    let d_disabled = col()
        .gap(14.0)
        .child(
            Checkbox::new("form-doc-dis-toggle", form_dis)
                .label("Form disabled")
                .on_change(|st: &mut GalleryState| mutate_doc::<FormMentionsDemoState>(st, "form", "state", |l| l.form_disabled = !l.form_disabled))
                .build(cx),
        )
        .child(
            Form::new()
                .key("form-doc-dis")
                .layout(FormLayout::Horizontal)
                .disabled(form_dis)
                .max_width(540.0)
                .item(
                    FormItem::new(
                        "fi-dis-cb",
                        Checkbox::new("fi-dis-cb-in", dis_chk).label("Checkbox").disabled(form_dis)
                            .on_change(|st: &mut GalleryState| mutate_doc::<FormMentionsDemoState>(st, "form", "state", |l| l.dis_check = !l.dis_check))
                            .build(cx),
                    ).label("Checkbox").layout(FormLayout::Horizontal).disabled(form_dis).build(cx),
                )
                .item(
                    FormItem::new(
                        "fi-dis-rad",
                        RadioGroup::new(
                            "fi-dis-rad-in",
                            vec![ChoiceOption::new("apple", "Apple").disabled(form_dis), ChoiceOption::new("pear", "Pear").disabled(form_dis)],
                            dis_rad,
                        )
                        .on_change(|st: &mut GalleryState, v, _| mutate_doc::<FormMentionsDemoState>(st, "form", "state", |l| l.dis_radio = v.to_owned()))
                        .build(cx),
                    ).label("Radio").layout(FormLayout::Horizontal).disabled(form_dis).build(cx),
                )
                .item(
                    FormItem::new("fi-dis-inp", Input::new("fi-dis-inp-in", &dis_in_ed).disabled(form_dis).build(cx))
                        .label("Input").layout(FormLayout::Horizontal).disabled(form_dis).build(cx),
                )
                .item(
                    FormItem::new("fi-dis-num", InputNumber::new("fi-dis-num-in", 12.0).disabled(form_dis).build(cx))
                        .label("InputNumber").layout(FormLayout::Horizontal).disabled(form_dis).build(cx),
                )
                .item(
                    FormItem::new(
                        "fi-dis-dp",
                        DatePicker::new("fi-dis-dp-in", Some(CalendarDate::new(2026, 12, 12)), CalendarDate::new(2026, 12, 1))
                            .disabled(form_dis).build(cx),
                    ).label("DatePicker").layout(FormLayout::Horizontal).disabled(form_dis).build(cx),
                )
                .item(
                    FormItem::new(
                        "fi-dis-sw",
                        Switch::new("fi-dis-sw-in", dis_sw).disabled(form_dis)
                            .on_change(|st: &mut GalleryState| mutate_doc::<FormMentionsDemoState>(st, "form", "state", |l| l.dis_switch = !l.dis_switch))
                            .build(cx),
                    ).label("Switch").layout(FormLayout::Horizontal).disabled(form_dis).build(cx),
                )
                .item(
                    FormItem::new("fi-dis-btn", Button::new("Button").key("fi-dis-btn-in").disabled(form_dis).build(cx))
                        .label("Button").layout(FormLayout::Horizontal).disabled(form_dis).build(cx),
                )
                .build(cx),
        );

    let var_key = match form_var {
        Variant::Outlined => "Outlined",
        Variant::Filled => "Filled",
        Variant::Borderless => "Borderless",
        Variant::Underlined => "Underlined",
    };
    let sz_key = match form_sz {
        ComponentSize::Small => "Small",
        ComponentSize::Middle => "Middle",
        ComponentSize::Large => "Large",
    };
    let d_var_sz = col()
        .gap(12.0)
        .child(
            row().flex_wrap().gap(12.0).center_y()
                .child(
                    RadioGroup::new(
                        "form-var-sw",
                        vec![
                            ChoiceOption::new("Outlined", "Outlined"),
                            ChoiceOption::new("Filled", "Filled"),
                            ChoiceOption::new("Borderless", "Borderless"),
                            ChoiceOption::new("Underlined", "Underlined"),
                        ],
                        var_key,
                    )
                    .option_type(RadioOptionType::Button)
                    .on_change(|st: &mut GalleryState, v, _| {
                        mutate_doc::<FormMentionsDemoState>(st, "form", "state", |l| {
                            l.form_variant = match v {
                                "Filled" => Variant::Filled,
                                "Borderless" => Variant::Borderless,
                                "Underlined" => Variant::Underlined,
                                _ => Variant::Outlined,
                            };
                        });
                    })
                    .build(cx),
                )
                .child(
                    RadioGroup::new(
                        "form-sz-sw",
                        vec![ChoiceOption::new("Small", "Small"), ChoiceOption::new("Middle", "Middle"), ChoiceOption::new("Large", "Large")],
                        sz_key,
                    )
                    .option_type(RadioOptionType::Button)
                    .on_change(|st: &mut GalleryState, v, _| {
                        mutate_doc::<FormMentionsDemoState>(st, "form", "state", |l| {
                            l.form_size = match v {
                                "Small" => ComponentSize::Small,
                                "Large" => ComponentSize::Large,
                                _ => ComponentSize::Middle,
                            };
                        });
                    })
                    .build(cx),
                ),
        )
        .child(
            Form::new()
                .key("form-doc-vs")
                .layout(FormLayout::Horizontal)
                .max_width(540.0)
                .item(
                    FormItem::new("fi-vs-in", Input::new("fi-vs-in-el", &empty_ed).variant(form_var).size(form_sz).placeholder("Input").build(cx))
                        .label("Input").label_align(FormLabelAlign::End).size(form_sz).layout(FormLayout::Horizontal).build(cx),
                )
                .item(
                    FormItem::new("fi-vs-num", InputNumber::new("fi-vs-num-el", 88.0).variant(form_var).size(form_sz).build(cx))
                        .label("InputNumber").size(form_sz).layout(FormLayout::Horizontal).build(cx),
                )
                .item(
                    FormItem::new(
                        "fi-vs-dp",
                        DatePicker::new("fi-vs-dp-el", Some(CalendarDate::new(2026, 12, 12)), CalendarDate::new(2026, 12, 1))
                            .variant(form_var).size(form_sz).build(cx),
                    ).label("DatePicker").size(form_sz).layout(FormLayout::Horizontal).build(cx),
                )
                .build(cx),
        );

    render_doc_page(
        meta,
        s,
        cx,
        false,
        vec![
            CodeBoxSpec::new("form-layout", "表单布局与实时校验播报", "支持 Horizontal / Vertical / Inline 三种排列模式（视口 < 576px 时 Horizontal 自动堆叠为 Vertical），校验错误挂载 role=\"alert\" 无障碍播报。", "Form::new().layout(s.form_layout).item(FormItem::new(\"name\", input).label(\"Service Name\").required(true).error(s.err.as_deref()).build(&theme)).build(&theme)", d_layout),
            CodeBoxSpec::new("form-required-mark", "必选样式 (requiredMark)", "通过 RequiredMark 切换默认红星、可选标识 (optional)、隐藏标记与自定义 Tag 样式，并配合 tooltip 展示字段提示。", "FormItem::new(\"a\", input).label(\"Field A\").required(true).required_mark(RequiredMark::Customize).tooltip(\"...\").build(&theme)", d_req_mark),
            CodeBoxSpec::new("form-validation", "自定义校验状态与反馈图标 (hasFeedback)", "支持 Success / Warning / Error / Validating 四种校验状态及官方反馈图标，并支持非阻塞警告提示。", "FormItem::new(\"ok\", input).has_feedback(true).success(Some(\"校验通过\")).build(&theme)", d_validation),
            CodeBoxSpec::new("form-disabled", "表单禁用 (disabled)", "一键切换整组表单组件为禁用态，覆盖 Checkbox / Radio / Input / InputNumber / DatePicker / Switch / Button。", "Form::new().disabled(disabled).item(...).build(&theme)", d_disabled),
            CodeBoxSpec::new("form-variant-size", "表单变体与尺寸", "统一预览表单内控件的 Outlined / Filled / Borderless / Underlined 变体与 Small / Middle / Large 三档尺寸。", "FormItem::new(\"in\", Input::new(...).variant(v).size(sz).build(&theme)).size(sz).build(&theme)", d_var_sz).ribbon("5.13+"),
        ],
        vec![
            ApiRow::new("Form::layout", "表单整体布局模式（<576px 时自动纵向）", "FormLayout (Horizontal | Vertical | Inline)", "Vertical"),
            ApiRow::new("FormItem::required / required_mark", "必填标识与四种必选展示模式", "bool / RequiredMark", "false / Default"),
            ApiRow::new("FormItem::label_align / colon / tooltip", "标签对齐 (start/end) / 冒号 / 提示图标", "FormLabelAlign / bool / Option<String>", "End / true / None"),
            ApiRow::new("FormItem::has_feedback / status", "校验反馈图标 / 校验状态", "bool / Option<ValidateStatus>", "false / None"),
            ApiRow::new("FormItem::error / warning / success / validating / extra", "错误、警告、成功、校验中与辅助文案", "Option<&str>", "None"),
            ApiRow::new("Form::disabled / max_width", "表单禁用态 / 最大宽度限制", "bool / Option<f32>", "false / None"),
        ],
        vec![
            TokenRow::new("labelRequiredMarkColor", "必填星号颜色", "Color", "#FF4D4F"),
            TokenRow::new("labelColor / labelFontSize", "标签文本颜色与字号", "Color / f32", "colorTextHeading / 14.0"),
            TokenRow::new("labelHeight", "水平标签高度", "f32", "32.0"),
            TokenRow::new("itemMarginBottom", "表单项底部外边距", "f32", "24.0 (Compact: 16.0)"),
            TokenRow::new("verticalLabelPadding", "垂直布局标签底部间距", "f32", "8.0"),
            TokenRow::new("labelColonMarginInlineStart / End", "冒号前后水平间距", "f32", "2.0 / 8.0"),
        ],
    )
}
