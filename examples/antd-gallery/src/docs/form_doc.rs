//! Standalone Ant Design v6.7.3 documentation page for `Form`
//! (existing demos + all 27 official mapped demos split cleanly across `form_doc.rs` &
//! `form_doc_extra.rs`, both `< 800L`).

#[path = "form_doc_extra.rs"]
mod form_doc_extra;

use antd_rune::prelude::*;
use rune::{El, TextEdit, col, el, row, text};

use crate::catalog::ComponentMeta;
use crate::code_box::{ApiRow, CodeBoxSpec, TokenRow, render_doc_page};
use crate::docs::{mutate_doc, read_doc};
use crate::state::GalleryState;

#[derive(Clone)]
pub(super) struct FormDocLocal {
    layout: FormLayout,
    req_mark: RequiredMark,
    fb_status: ValidateStatus,
    form_disabled: bool,
    variant: Variant,
    size: ComponentSize,
    basic_model: FormModel,
    basic_submitted: String,
    hooks_model: FormModel,
    warning_model: FormModel,
    watch_model: FormModel,
    trigger_model: FormModel,
    path_model: FormModel,
    list_state: FormListState<String>,
    drag_list_state: FormListState<String>,
    complex_list_state: FormListState<(String, String)>,
    pub(super) nest_model: FormModel,
    pub(super) custom_price: f64,
    pub(super) custom_currency: String,
    pub(super) global_model: FormModel,
    pub(super) context_users: Vec<String>,
    pub(super) context_modal_open: bool,
    pub(super) inline_login_model: FormModel,
    pub(super) login_model: FormModel,
    pub(super) deps_model: FormModel,
    pub(super) adv_search_expand: bool,
    pub(super) in_modal_open: bool,
    pub(super) in_modal_result: String,
    pub(super) without_num: f64,
    pub(super) dyn_rule_required: bool,
    pub(super) dyn_rule_model: FormModel,
    pub(super) scroll_model: FormModel,
    pub(super) normalize_model: FormModel,
}

impl Default for FormDocLocal {
    fn default() -> Self {
        let basic_model = FormModel::new()
            .with_initial_text("username", "")
            .with_initial_text("password", "")
            .with_field(
                "username",
                FormFieldSpec::new()
                    .label("Username")
                    .rule(FormRule::required().message("Please input your username!")),
            )
            .with_field(
                "password",
                FormFieldSpec::new()
                    .label("Password")
                    .rule(FormRule::required().message("Please input your password!")),
            );

        let hooks_model = FormModel::new()
            .with_field("note", FormFieldSpec::new().label("Note").rule(FormRule::required()));

        let warning_model = FormModel::new()
            .with_field(
                "url",
                FormFieldSpec::new()
                    .label("URL")
                    .rule(FormRule::url().warning_only(true))
                    .rule(FormRule::min_len(6).warning_only(true)),
            );

        let watch_model = FormModel::new()
            .with_initial_text("name", "Ant Design Rune")
            .with_initial_text("age", "6");

        let trigger_model = FormModel::new()
            .with_field(
                "field_a",
                FormFieldSpec::new()
                    .label("OnBlur Field")
                    .validate_trigger(vec![ValidateTrigger::OnBlur])
                    .rule(FormRule::min_len(3)),
            )
            .with_field(
                "field_b",
                FormFieldSpec::new()
                    .label("OnChange Field")
                    .validate_trigger(vec![ValidateTrigger::OnChange])
                    .rule(FormRule::required()),
            );

        let path_model = FormModel::new()
            .with_initial_text("user.name.first", "Alice")
            .with_initial_text("user.name.last", "Wang");

        let nest_model = FormModel::new()
            .with_messages(
                ValidateMessages::default()
                    .required("${label} is required!")
                    .email("${label} is not a valid email!"),
            )
            .with_field("name", FormFieldSpec::new().label("Name").rule(FormRule::required()))
            .with_field("email", FormFieldSpec::new().label("Email").rule(FormRule::email()));

        let global_model = FormModel::new().with_initial_text("username", "ant-rune");

        let inline_login_model = FormModel::new()
            .with_field("username", FormFieldSpec::new().label("Username").rule(FormRule::required()))
            .with_field("password", FormFieldSpec::new().label("Password").rule(FormRule::required()));

        let login_model = inline_login_model.clone();

        let deps_model = FormModel::new()
            .with_field("email", FormFieldSpec::new().label("E-mail").rule(FormRule::required()).rule(FormRule::email()))
            .with_field("password", FormFieldSpec::new().label("Password").rule(FormRule::required()))
            .with_field(
                "confirm",
                FormFieldSpec::new()
                    .label("Confirm Password")
                    .dependencies(vec!["password".into()])
                    .rule(FormRule::required())
                    .rule(FormRule::validator(|m, val| {
                        let pwd = m.get_text("password");
                        if val.as_str() == pwd {
                            Ok(())
                        } else {
                            Err("The new password that you entered do not match!".into())
                        }
                    })),
            );

        let scroll_model = FormModel::new()
            .with_initial_text("f1", "Filled")
            .with_field("f1", FormFieldSpec::new().label("Top Field").rule(FormRule::required()))
            .with_field("f2", FormFieldSpec::new().label("Target Error Field").rule(FormRule::required()));

        let normalize_model = FormModel::new()
            .with_initial_text("code", "ANTD")
            .with_field(
                "code",
                FormFieldSpec::new().normalize(|v| FormValue::Text(v.as_str().trim().to_ascii_uppercase())),
            );

        Self {
            layout: FormLayout::Horizontal,
            req_mark: RequiredMark::Optional,
            fb_status: ValidateStatus::Success,
            form_disabled: true,
            variant: Variant::Outlined,
            size: ComponentSize::Middle,
            basic_model,
            basic_submitted: String::new(),
            hooks_model,
            warning_model,
            watch_model,
            trigger_model,
            path_model,
            list_state: FormListState::new(["Passenger A".to_owned(), "Passenger B".to_owned()]),
            drag_list_state: FormListState::new([
                "First Field".to_owned(),
                "Second Field".to_owned(),
                "Third Field".to_owned(),
            ]),
            complex_list_state: FormListState::new([
                ("Hangzhou".to_owned(), "240".to_owned()),
                ("Shanghai".to_owned(), "320".to_owned()),
            ]),
            nest_model,
            custom_price: 100.0,
            custom_currency: "RMB".into(),
            global_model,
            context_users: vec!["Ada".into(), "Linus".into()],
            context_modal_open: false,
            inline_login_model,
            login_model,
            deps_model,
            adv_search_expand: false,
            in_modal_open: false,
            in_modal_result: "None".into(),
            without_num: 11.0,
            dyn_rule_required: true,
            dyn_rule_model: FormModel::new(),
            scroll_model,
            normalize_model,
        }
    }
}

fn build_bound_in(
    input_key: &'static str,
    field: &'static str,
    placeholder: &str,
    model: &FormModel,
    pick: fn(&mut FormDocLocal) -> &mut FormModel,
    cx: &UiCtx,
) -> El {
    let seed = TextEdit::new(model.get_text(field));
    Input::new(input_key, &seed)
        .placeholder(placeholder)
        .on_change(move |st: &mut GalleryState, _| {
            let txt = read_uncontrolled_input(&st.store, "doc/form", input_key);
            mutate_doc::<FormDocLocal>(st, "form", "form", |l| {
                pick(l).on_value_change(field, FormValue::Text(txt), &AntLocale::en_us());
            });
        })
        .build(cx)
}

pub fn doc_form(meta: &ComponentMeta, s: &GalleryState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let loc = read_doc::<FormDocLocal>(cx, "form");
    let empty_ed = TextEdit::default();

    // 1. form-layout
    let cur_lay_k = match loc.layout { FormLayout::Vertical => "vertical", FormLayout::Inline => "inline", FormLayout::Horizontal => "horizontal" };
    let d_layout = Form::new()
        .key("f-doc-layout").layout(loc.layout).label_width(96.0).max_width(600.0)
        .add_item(
            FormItem::render("f-doc-lay-sel", move |fcx| {
                RadioGroup::new("f-doc-lay-rg", vec![ChoiceOption::new("horizontal", "Horizontal"), ChoiceOption::new("vertical", "Vertical"), ChoiceOption::new("inline", "Inline")], cur_lay_k)
                    .option_type(RadioOptionType::Button)
                    .on_change(|st: &mut GalleryState, v, _| mutate_doc::<FormDocLocal>(st, "form", "form", |l| {
                        l.layout = match v { "vertical" => FormLayout::Vertical, "inline" => FormLayout::Inline, _ => FormLayout::Horizontal };
                    }))
                    .build(fcx)
            })
            .label("Form Layout"),
        )
        .add_item(FormItem::render("f-doc-fa", |fcx| { let ed = TextEdit::default(); Input::new("f-doc-fa-in", &ed).placeholder("input placeholder").build(fcx) }).label("Field A"))
        .add_item(FormItem::render("f-doc-fb-l", |fcx| { let ed = TextEdit::default(); Input::new("f-doc-fb-l-in", &ed).placeholder("input placeholder").build(fcx) }).label("Field B"))
        .item(row().pl(if loc.layout == FormLayout::Horizontal { 96.0 } else { 0.0 }).child(Button::new("Submit").primary().build(cx)))
        .build(cx);

    // 2. form-required-mark
    let cur_rm_k = match loc.req_mark { RequiredMark::Default => "default", RequiredMark::Optional => "optional", RequiredMark::Hidden => "hidden", RequiredMark::Customize => "customize" };
    let d_req_mark = Form::new()
        .key("f-doc-req").layout(FormLayout::Vertical).required_mark(loc.req_mark).max_width(600.0)
        .add_item(
            FormItem::render("f-rm-mode", move |fcx| {
                RadioGroup::new("f-rm-rg", vec![ChoiceOption::new("default", "Default"), ChoiceOption::new("optional", "Optional"), ChoiceOption::new("hidden", "Hidden"), ChoiceOption::new("customize", "Customize")], cur_rm_k)
                    .option_type(RadioOptionType::Button)
                    .on_change(|st: &mut GalleryState, v, _| mutate_doc::<FormDocLocal>(st, "form", "form", |l| {
                        l.req_mark = match v { "optional" => RequiredMark::Optional, "hidden" => RequiredMark::Hidden, "customize" => RequiredMark::Customize, _ => RequiredMark::Default };
                    }))
                    .build(fcx)
            })
            .label("Required Mark"),
        )
        .add_item(FormItem::render("f-rm-a", |fcx| { let ed = TextEdit::default(); Input::new("f-rm-a-in", &ed).placeholder("input placeholder").build(fcx) }).label("Field A").required(true).tooltip("This is a required field"))
        .add_item(FormItem::render("f-rm-b", |fcx| { let ed = TextEdit::default(); Input::new("f-rm-b-in", &ed).placeholder("input placeholder").build(fcx) }).label("Field B").required(false).tooltip("Tooltip with customize icon"))
        .item(row().child(Button::new("Submit").primary().build(cx)))
        .build(cx);

    // 3. Existing form-validation
    let d_validation = col().w_full().gap(10.0)
        .child(row().flex_wrap().gap(8.0).children([("Success", ValidateStatus::Success), ("Warning", ValidateStatus::Warning), ("Error", ValidateStatus::Error), ("Validating", ValidateStatus::Validating)].into_iter().map(|(lbl, st_val)| {
            Button::new(lbl).size(ComponentSize::Small).on_press(move |st: &mut GalleryState| mutate_doc::<FormDocLocal>(st, "form", "form", |l| l.fb_status = st_val)).build(cx)
        })))
        .child(FormItem::new("f-doc-fb", Input::new("f-doc-fb-in", &empty_ed).placeholder("Feedback preview").status(loc.fb_status).build(cx)).label("Validation").has_feedback(true).status(loc.fb_status).help("Animated disclosure alert feedback").build(cx));

    // 4. form-disabled (FieldScope cascade)
    let d_disabled = col()
        .w_full()
        .max_w(600.0)
        .gap(12.0)
        .child(
            Checkbox::new("f-doc-dis-chk", loc.form_disabled)
                .label("Form disabled")
                .on_change(|st: &mut GalleryState| {
                    mutate_doc::<FormDocLocal>(st, "form", "form", |l| l.form_disabled = !l.form_disabled);
                })
                .build(cx),
        )
        .child(
            Form::new()
                .key("f-doc-dis")
                .layout(FormLayout::Horizontal)
                .label_width(104.0)
                .disabled(loc.form_disabled)
                .add_item(FormItem::render("f-dis-chk", |fcx| Checkbox::new("f-dis-c", false).label("Checkbox").build(fcx)).label("Checkbox"))
                .add_item(FormItem::render("f-dis-rad", |fcx| {
                    RadioGroup::new("f-dis-r", vec![ChoiceOption::new("apple", "Apple"), ChoiceOption::new("pear", "Pear")], "").build(fcx)
                }).label("Radio"))
                .add_item(FormItem::render("f-dis-in", |fcx| {
                    let ed = TextEdit::default();
                    Input::new("f-dis-i", &ed).build(fcx)
                }).label("Input"))
                .add_item(FormItem::render("f-dis-sel", |fcx| {
                    Select::new("f-dis-se", vec![SelectOption::new("demo", "Demo")]).build(fcx)
                }).label("Select"))
                .add_item(FormItem::render("f-dis-cas", |fcx| {
                    Cascader::new("f-dis-ca", vec![CascaderNode::new("zhejiang", "Zhejiang")], Vec::new()).build(fcx)
                }).label("Cascader"))
                .add_item(FormItem::render("f-dis-num", |fcx| InputNumber::new_opt("f-dis-n", None).build(fcx)).label("InputNumber"))
                .add_item(FormItem::render("f-dis-sw", |fcx| Switch::new("f-dis-s", false).build(fcx)).label("Switch"))
                .build(cx),
        );

    // 5. Existing form-variant-size
    let d_var_sz = col()
        .w_full()
        .gap(10.0)
        .child(
            row()
                .flex_wrap()
                .gap(8.0)
                .children([
                    ("Outlined", Variant::Outlined),
                    ("Filled", Variant::Filled),
                    ("Borderless", Variant::Borderless),
                    ("Underlined", Variant::Underlined),
                ]
                .into_iter()
                .map(|(lbl, v)| {
                    Button::new(lbl)
                        .size(ComponentSize::Small)
                        .on_press(move |st: &mut GalleryState| {
                            mutate_doc::<FormDocLocal>(st, "form", "form", |l| l.variant = v);
                        })
                        .build(cx)
                })),
        )
        .child(
            Form::new()
                .key("f-doc-var")
                .size(loc.size)
                .add_item({
                    let cur_var = loc.variant;
                    FormItem::render("f-vs-in", move |fcx| {
                        let ed = TextEdit::default();
                        Input::new("f-vs-in-ctrl", &ed)
                            .variant(cur_var)
                            .placeholder("Cascaded size + variant")
                            .build(fcx)
                    })
                    .label("Field")
                })
                .build(cx),
        );

    // 6. form-basic
    let basic_u_seed = loc.basic_model.get_text("username").to_owned();
    let basic_p_seed = loc.basic_model.get_text("password").to_owned();
    let d_basic = col()
        .w_full()
        .max_w(600.0)
        .gap(8.0)
        .child(
            Form::new()
                .key("f-basic")
                .layout(FormLayout::Horizontal)
                .label_width(180.0)
                .add_item(
                    FormItem::render("f-b-u", move |fcx| {
                        let seed = TextEdit::new(basic_u_seed);
                        Input::new("f-b-u-in", &seed)
                            .on_change(|st: &mut GalleryState, _| {
                                let txt = read_uncontrolled_input(&st.store, "doc/form", "f-b-u-in");
                                mutate_doc::<FormDocLocal>(st, "form", "form", |l| {
                                    l.basic_model.on_value_change("username", FormValue::Text(txt), &AntLocale::en_us());
                                });
                            })
                            .build(fcx)
                    })
                    .label("Username")
                    .name("username")
                    .required(true)
                    .bind_model(&loc.basic_model),
                )
                .add_item(
                    FormItem::render("f-b-p", move |fcx| {
                        let seed = TextEdit::new(basic_p_seed);
                        PasswordInput::new("f-b-p-in", &seed, false)
                            .on_change(|st: &mut GalleryState, _| {
                                let txt = read_uncontrolled_input(&st.store, "doc/form", "f-b-p-in");
                                mutate_doc::<FormDocLocal>(st, "form", "form", |l| {
                                    l.basic_model.on_value_change("password", FormValue::Text(txt), &AntLocale::en_us());
                                });
                            })
                            .build(fcx)
                    })
                    .label("Password")
                    .name("password")
                    .required(true)
                    .bind_model(&loc.basic_model),
                )
                .item(
                    row().pl(180.0).pb(24.0).child(
                        Checkbox::new("f-b-rem", true).label("Remember me").build(cx),
                    ),
                )
                .item(
                    row().pl(180.0).child(
                        Button::new("Submit")
                            .key("f-basic-submit")
                            .primary()
                            .on_press(|st: &mut GalleryState| {
                                mutate_doc::<FormDocLocal>(st, "form", "form", |l| {
                                    l.basic_submitted = match l.basic_model.validate_all(&AntLocale::en_us()) {
                                        Ok(()) => format!("Submitted: {}", l.basic_model.get_text("username")),
                                        Err(_) => String::new(),
                                    };
                                });
                            })
                            .build(cx),
                    ),
                )
                .build(cx),
        )
        .children((!loc.basic_submitted.is_empty()).then(|| {
            text(loc.basic_submitted.clone()).font(theme.font_sm()).color(theme.color_text_secondary)
        }));

    // 7. form-control-hooks
    let d_hooks = Form::new()
        .key("f-hooks")
        .layout(FormLayout::Horizontal)
        .label_width(90.0)
        .add_item(
            FormItem::new(
                "f-hk-note",
                build_bound_in("f-hk-note-in", "note", "Enter note", &loc.hooks_model, |l| &mut l.hooks_model, cx),
            )
            .label("Note")
            .name("note")
            .required(true)
            .bind_model(&loc.hooks_model),
        )
        .item(
            row()
                .pl(90.0)
                .gap(8.0)
                .child(
                    Button::new("Submit")
                        .primary()
                        .size(ComponentSize::Small)
                        .on_press(|st: &mut GalleryState| {
                            mutate_doc::<FormDocLocal>(st, "form", "form", |l| {
                                let _ = l.hooks_model.validate_all(&AntLocale::en_us());
                            });
                        })
                        .build(cx),
                )
                .child(
                    Button::new("Fill form")
                        .size(ComponentSize::Small)
                        .on_press(|st: &mut GalleryState| {
                            write_uncontrolled_input(&st.store, "doc/form", "f-hk-note-in", "Hello world!");
                            mutate_doc::<FormDocLocal>(st, "form", "form", |l| {
                                l.hooks_model.on_value_change("note", FormValue::Text("Hello world!".into()), &AntLocale::en_us());
                            });
                        })
                        .build(cx),
                )
                .child(
                    Button::new("Reset")
                        .size(ComponentSize::Small)
                        .on_press(|st: &mut GalleryState| {
                            write_uncontrolled_input(&st.store, "doc/form", "f-hk-note-in", "");
                            mutate_doc::<FormDocLocal>(st, "form", "form", |l| l.hooks_model.reset_fields());
                        })
                        .build(cx),
                ),
        )
        .build(cx);

    // 8. form-layout-multiple & 9. form-layout-can-wrap
    let d_layout_multi = col()
        .w_full()
        .gap(8.0)
        .child(
            Form::new()
                .key("f-multi-layout")
                .layout(FormLayout::Horizontal)
                .label_width(96.0)
                .add_item(FormItem::new("f-ml-1", Input::new("f-ml-1-in", &empty_ed).build(cx)).label("horizontal").required(true))
                .add_item(FormItem::new("f-ml-2", Input::new("f-ml-2-in", &empty_ed).build(cx)).label("vertical").required(true).layout(FormLayout::Vertical))
                .add_item(FormItem::new("f-ml-3", Input::new("f-ml-3-in", &empty_ed).build(cx)).label("vertical2").required(true).layout(FormLayout::Vertical))
                .build(cx),
        )
        .child(Divider::new().margin(8.0).build(cx))
        .child(
            Form::new()
                .key("f-multi-layout-2")
                .layout(FormLayout::Vertical)
                .label_width(96.0)
                .add_item(FormItem::new("f-ml-4", Input::new("f-ml-4-in", &empty_ed).build(cx)).label("vertical").required(true))
                .add_item(FormItem::new("f-ml-5", Input::new("f-ml-5-in", &empty_ed).build(cx)).label("vertical2").required(true))
                .add_item(FormItem::new("f-ml-6", Input::new("f-ml-6-in", &empty_ed).build(cx)).label("horizontal").required(true).layout(FormLayout::Horizontal))
                .build(cx),
        );

    let d_label_wrap = Form::new()
        .key("f-wrap")
        .layout(FormLayout::Horizontal)
        .label_width(120.0)
        .label_wrap(true)
        .add_item(
            FormItem::new("f-wr-1", Input::new("f-wr-1-in", &empty_ed).placeholder("Wrapped label").build(cx))
                .label("Very long label that wraps cleanly over lines")
                .required(true),
        )
        .build(cx);

    // 10. form-warning-only
    let d_warning = Form::new()
        .key("f-warn")
        .layout(FormLayout::Vertical)
        .add_item(
            FormItem::new(
                "f-wn-url",
                build_bound_in("f-wn-url-in", "url", "https://ant.design", &loc.warning_model, |l| &mut l.warning_model, cx),
            )
            .label("URL")
            .name("url")
            .bind_model(&loc.warning_model),
        )
        .build(cx);

    // 11. form-useWatch
    let d_watch = col()
        .w_full()
        .gap(8.0)
        .child(
            Form::new()
                .key("f-watch")
                .layout(FormLayout::Inline)
                .add_item(
                    FormItem::new("f-wt-n", build_bound_in("f-wt-n-in", "name", "Name", &loc.watch_model, |l| &mut l.watch_model, cx))
                        .label("Name")
                        .name("name"),
                )
                .build(cx),
        )
        .child(
            text(format!("Watched Name: {}", loc.watch_model.get_text("name")))
                .font(theme.font_sm())
                .color(theme.primary.base),
        );

    // 12. form-validate-trigger
    let d_trigger = Form::new()
        .key("f-trig")
        .layout(FormLayout::Vertical)
        .add_item(
            FormItem::new(
                "f-tr-a",
                Input::new("f-tr-a-in", &TextEdit::new(loc.trigger_model.get_text("field_a")))
                    .placeholder("Validates onBlur (min 3)")
                    .on_blur(|st: &mut GalleryState, _| {
                        let txt = read_uncontrolled_input(&st.store, "doc/form", "f-tr-a-in");
                        mutate_doc::<FormDocLocal>(st, "form", "form", |l| {
                            l.trigger_model.set_text("field_a", txt);
                            l.trigger_model.on_field_blur("field_a", &AntLocale::en_us());
                        });
                    })
                    .build(cx),
            )
            .label("Validate onBlur (min 3)")
            .name("field_a")
            .bind_model(&loc.trigger_model),
        )
        .add_item(
            FormItem::new(
                "f-tr-b",
                build_bound_in("f-tr-b-in", "field_b", "Validates onChange", &loc.trigger_model, |l| &mut l.trigger_model, cx),
            )
            .label("Validate onChange")
            .name("field_b")
            .bind_model(&loc.trigger_model),
        )
        .build(cx);

    // 13. form-item-path
    let d_item_path = col()
        .w_full()
        .gap(8.0)
        .child(
            Form::new()
                .key("f-path")
                .layout(FormLayout::Inline)
                .add_item(FormItem::new("f-pt-f", build_bound_in("f-pt-f-in", "user.name.first", "First", &loc.path_model, |l| &mut l.path_model, cx)).label("First"))
                .add_item(FormItem::new("f-pt-l", build_bound_in("f-pt-l-in", "user.name.last", "Last", &loc.path_model, |l| &mut l.path_model, cx)).label("Last"))
                .build(cx),
        )
        .child(
            text(loc.path_model.snapshot_json_pretty())
                .font(theme.font_code())
                .color(theme.color_text_tertiary),
        );

    // 14. form-dynamic-form-items & 15. form-dynamic-form-items-drag-sorting & 16. complex
    let d_dyn_items = FormList::new(
        "f-list-basic",
        &loc.list_state,
        || "New Passenger".to_owned(),
        |fcx, row_ctx| {
            let ed = TextEdit::new(row_ctx.value.clone());
            row()
                .w_full()
                .gap(8.0)
                .center_y()
                .child(el().grow(1.0).min_w(0.0).child(Input::new(format!("f-lb-in-{}", row_ctx.row_key), &ed).placeholder("Passenger name").build(fcx)))
                .child(row_ctx.remove_button)
        },
    )
    .add_label("Add field")
    .insert_at_head_label("Add field at head")
    .on_add(|st: &mut GalleryState, at, item, _| {
        mutate_doc::<FormDocLocal>(st, "form", "form", |l| match at {
            Some(i) => { l.list_state.insert(i, item); }
            None => { l.list_state.add(item); }
        });
    })
    .on_remove(|st: &mut GalleryState, idx, _| {
        mutate_doc::<FormDocLocal>(st, "form", "form", |l| { l.list_state.remove(idx); });
    })
    .build(cx);

    let d_drag_list = FormList::new(
        "f-list-drag",
        &loc.drag_list_state,
        || "Added Field".to_owned(),
        |fcx, row_ctx| {
            let ed = TextEdit::new(row_ctx.value.clone());
            row()
                .w_full()
                .gap(8.0)
                .center_y()
                .children(row_ctx.drag_handle)
                .child(el().grow(1.0).min_w(0.0).child(Input::new(format!("f-ld-in-{}", row_ctx.row_key), &ed).placeholder("Drag to sort").build(fcx)))
                .child(row_ctx.remove_button)
        },
    )
    .draggable(true)
    .on_add(|st: &mut GalleryState, at, item, _| {
        mutate_doc::<FormDocLocal>(st, "form", "form", |l| match at {
            Some(i) => { l.drag_list_state.insert(i, item); }
            None => { l.drag_list_state.add(item); }
        });
    })
    .on_remove(|st: &mut GalleryState, idx, _| {
        mutate_doc::<FormDocLocal>(st, "form", "form", |l| { l.drag_list_state.remove(idx); });
    })
    .on_move(|st: &mut GalleryState, from, to, _| {
        mutate_doc::<FormDocLocal>(st, "form", "form", |l| l.drag_list_state.move_row(from, to));
    })
    .build(cx);

    let d_complex_list = FormList::new(
        "f-list-complex",
        &loc.complex_list_state,
        || ("New City".to_owned(), "100".to_owned()),
        |fcx, row_ctx| {
            let e1 = TextEdit::new(row_ctx.value.0.clone());
            let e2 = TextEdit::new(row_ctx.value.1.clone());
            row()
                .w_full()
                .gap(8.0)
                .center_y()
                .child(el().grow(1.0).min_w(0.0).child(Input::new(format!("f-lc-city-{}", row_ctx.row_key), &e1).placeholder("Sight").build(fcx)))
                .child(el().w(100.0).child(Input::new(format!("f-lc-price-{}", row_ctx.row_key), &e2).placeholder("Price").build(fcx)))
                .child(row_ctx.remove_button)
        },
    )
    .add_label("Add Sight")
    .on_add(|st: &mut GalleryState, at, item, _| {
        mutate_doc::<FormDocLocal>(st, "form", "form", |l| match at {
            Some(i) => { l.complex_list_state.insert(i, item); }
            None => { l.complex_list_state.add(item); }
        });
    })
    .on_remove(|st: &mut GalleryState, idx, _| {
        mutate_doc::<FormDocLocal>(st, "form", "form", |l| { l.complex_list_state.remove(idx); });
    })
    .build(cx);

    let mut specs = vec![
        CodeBoxSpec::new("form-basic", "基本使用", "基本的表单数据域控制展示，包含布局、初始化、验证与提交。", "Form::new().layout(FormLayout::Horizontal).add_item(...).build(cx)", d_basic),
        CodeBoxSpec::new("form-control-hooks", "表单方法调用", "通过 FormModel 在表单外部完成 Fill 与 Reset 状态编程控制。", "model.on_value_change(...); model.reset_fields();", d_hooks),
        CodeBoxSpec::new("form-layout", "表单布局与实时校验播报", "支持 Horizontal / Vertical / Inline 三种排列模式。", "Form::new().layout(layout).add_item(...).build(cx)", d_layout),
        CodeBoxSpec::new("form-layout-multiple", "混合表单布局", "整表 Vertical 与单个 FormItem::layout(Horizontal) 混排。", "FormItem::new(...).layout(FormLayout::Horizontal)", d_layout_multi),
        CodeBoxSpec::new("form-layout-can-wrap", "标签超长换行 (labelWrap)", "开启 label_wrap(true) 自动优雅折行。", "Form::new().label_wrap(true).build(cx)", d_label_wrap),
        CodeBoxSpec::new("form-required-mark", "必选样式 (requiredMark)", "默认红星、可选标识、自定义 Tag 或隐藏。", "Form::new().required_mark(mark).build(cx)", d_req_mark),
        CodeBoxSpec::new("form-warning-only", "校验警告 (warningOnly)", "仅提示黄色告警而不阻止提交。", "FormRule::url().warning_only(true)", d_warning),
        CodeBoxSpec::new("form-useWatch", "字段监听 (useWatch)", "监听字段变更并实时驱动派生 UI 展示。", "model.get_text(\"name\")", d_watch),
        CodeBoxSpec::new("form-validate-trigger", "校验时机 (validateTrigger)", "分别控制 OnBlur 与 OnChange 校验触发时机。", "FormFieldSpec::new().validate_trigger(vec![ValidateTrigger::OnBlur])", d_trigger),
        CodeBoxSpec::new("form-item-path", "字段嵌套路径", "扁平化嵌套字段路径展示在 FormModel 快照中。", "model.with_initial_text(\"user.name.first\", \"Alice\")", d_item_path),
        CodeBoxSpec::new("form-disabled", "表单禁用 (FieldScope 级联)", "Form.disabled 自动通过 FieldScope 向下禁用所有子控件。", "Form::new().disabled(true).build(cx)", d_disabled),
        CodeBoxSpec::new("form-variant-size", "表单变体与尺寸级联", "Form.size 通过 FieldScope 级联到所有子控件。", "Form::new().size(size).build(cx)", d_var_sz).ribbon("5.13+"),
        CodeBoxSpec::new("form-dynamic-form-items", "动态增减表单项 (FormList)", "动态追加、头部插入与移除行。", "FormList::new(\"f-list\", &state, default_fn, render_fn).build(cx)", d_dyn_items),
        CodeBoxSpec::new("form-dynamic-form-items-drag-sorting", "动态表单项拖拽排序", "集成 HolderOutlined 拖拽手柄，支持 Escape 取消回滚。", "FormList::new(...).draggable(true).on_move(...).build(cx)", d_drag_list),
        CodeBoxSpec::new("form-dynamic-form-items-complex", "动态增减嵌套表单项", "每行内部包含 Sight 与 Price 复合输入控件。", "FormList::new(...).build(cx)", d_complex_list),
        CodeBoxSpec::new("form-validation", "自定义校验状态与反馈图标", "Success / Warning / Error / Validating 四态动画展开。", "FormItem::new(...).has_feedback(true).status(status).build(cx)", d_validation),
    ];
    specs.extend(form_doc_extra::extra_form_demos(&loc, cx));

    render_doc_page(
        meta,
        s,
        cx,
        false,
        specs,
        vec![
            ApiRow::new("layout / label_wrap", "表单布局模式与标签超长换行", "FormLayout / bool", "Vertical / false"),
            ApiRow::new("FormList::draggable", "启用 FormList 拖拽排序与 Escape 回滚", "bool", "false"),
            ApiRow::new("FormFieldSpec::dependencies", "关联依赖字段变更触发重新校验", "Vec<String>", "[]"),
            ApiRow::new("Form::submit_and_scroll", "校验并平滑滚动聚焦首个失败字段", "Result", "-"),
            ApiRow::new("parts", "FormPart / FormItemPart 插槽扩展", "PartModifiers", "默认空"),
        ],
        vec![
            TokenRow::new("labelColor", "表单项标签颜色", "Color", "rgba(0,0,0,0.88)"),
            TokenRow::new("itemMarginBottom", "表单项底部间距", "f32", "24"),
        ],
    )
}
