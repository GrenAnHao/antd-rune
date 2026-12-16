//! Extra interactive official `Form` demos (`form-doc-extra.rs`, split cleanly `< 800L`):
//! customized-form-controls, global-state, form-context, inline-login, login, register,
//! advanced-search, form-in-modal, time-related-controls, without-form-create, dynamic-rule,
//! form-dependencies, validate-scroll-to-field, getValueProps-normalize.

use antd_rune::prelude::*;
use rune::{El, TextEdit, col, el, row, text};

use super::FormDocLocal;
use crate::code_box::CodeBoxSpec;
use crate::docs::mutate_doc;
use crate::state::GalleryState;

fn sync_model(st: &mut GalleryState, pick: fn(&mut FormDocLocal) -> &mut FormModel, key: &str, field: &str) {
    let txt = read_uncontrolled_input(&st.store, "doc/form", key);
    mutate_doc::<FormDocLocal>(st, "form", "form", |l| {
        let m = pick(l);
        m.on_value_change(field, FormValue::Text(txt), &AntLocale::en_us());
    });
}

#[allow(clippy::too_many_arguments)]
fn build_bound_input(
    input_key: &'static str,
    control_key: Option<&'static str>,
    field: &'static str,
    placeholder: &str,
    prefix: Option<&'static rune::Icon>,
    model: &FormModel,
    pick: fn(&mut FormDocLocal) -> &mut FormModel,
    cx: &UiCtx,
) -> El {
    let seed = TextEdit::new(model.get_text(field));
    let mut inp = Input::new(input_key, &seed)
        .placeholder(placeholder)
        .on_change(move |st: &mut GalleryState, _| sync_model(st, pick, input_key, field));
    if let Some(ic) = prefix {
        inp = inp.prefix_icon(ic);
    }
    let _ = control_key;
    inp.build(cx)
}

fn build_bound_input_dyn(
    input_key: String,
    field: &'static str,
    placeholder: &str,
    model: &FormModel,
    pick: fn(&mut FormDocLocal) -> &mut FormModel,
    cx: &UiCtx,
) -> El {
    let seed = TextEdit::new(model.get_text(field));
    let k_cb = input_key.clone();
    Input::new(input_key, &seed)
        .placeholder(placeholder)
        .on_change(move |st: &mut GalleryState, _| sync_model(st, pick, &k_cb, field))
        .build(cx)
}

pub(super) fn extra_form_demos(loc: &FormDocLocal, cx: &UiCtx) -> Vec<CodeBoxSpec> {
    let theme = cx.theme();
    let empty_ed = TextEdit::default();

    // 17. form-nest-messages
    let d_nest_msgs = Form::new()
        .key("f-nest-msgs")
        .layout(FormLayout::Horizontal)
        .label_width(90.0)
        .add_item(
            FormItem::new("f-nm-n", build_bound_input("f-nm-n-in", None, "name", "Name", None, &loc.nest_model, |l| &mut l.nest_model, cx))
                .label("Name")
                .name("name")
                .required(true)
                .bind_model(&loc.nest_model),
        )
        .add_item(
            FormItem::new("f-nm-e", build_bound_input("f-nm-e-in", None, "email", "Invalid triggers message", None, &loc.nest_model, |l| &mut l.nest_model, cx))
                .label("Email")
                .name("email")
                .bind_model(&loc.nest_model),
        )
        .item(
            row().pl(90.0).child(
                Button::new("Validate")
                    .size(ComponentSize::Small)
                    .primary()
                    .on_press(|st: &mut GalleryState| {
                        mutate_doc::<FormDocLocal>(st, "form", "form", |l| {
                            let _ = l.nest_model.validate_all(&AntLocale::en_us());
                        });
                    })
                    .build(cx),
            ),
        )
        .build(cx);

    // 18. form-complex-form-control
    let d_complex_ctrl = Form::new()
        .key("f-complex-ctrl")
        .layout(FormLayout::Horizontal)
        .label_width(96.0)
        .add_item(
            FormItem::render("f-cc-multi", |fcx| {
                let e = TextEdit::default();
                row()
                    .gap(8.0)
                    .center_y()
                    .child(el().w(160.0).child(Input::new("f-cc-u", &e).placeholder("Username").build(fcx)))
                    .child(text("Need help?").font(fcx.theme().font_sm()).color(fcx.theme().primary.base))
            })
            .label("Username")
            .required(true),
        )
        .add_item(
            FormItem::render("f-cc-birth", |fcx| {
                let e = TextEdit::default();
                row()
                    .gap(8.0)
                    .center_y()
                    .child(el().w(100.0).child(Input::new("f-cc-yr", &e).placeholder("Year").build(fcx)))
                    .child(el().w(100.0).child(Input::new("f-cc-mo", &e).placeholder("Month").build(fcx)))
            })
            .label("BirthDate"),
        )
        .build(cx);

    // 19. form-customized-form-controls (compound Price + Currency inside FormItem)
    let cur_price = loc.custom_price;
    let cur_currency = loc.custom_currency.clone();
    let d_customized = Form::new()
        .key("f-custom-ctrl")
        .layout(FormLayout::Inline)
        .add_item(
            FormItem::render("f-cc-price", move |fcx| {
                row()
                    .gap(8.0)
                    .center_y()
                    .child(
                        InputNumber::new("f-cc-num", cur_price)
                            .min(0.0)
                            .width(100.0)
                            .on_change(|st: &mut GalleryState, v, _| {
                                mutate_doc::<FormDocLocal>(st, "form", "form", |l| {
                                    l.custom_price = v;
                                });
                            })
                            .build(fcx),
                    )
                    .child(el().w(104.0).child(
                        Select::new(
                            "f-cc-cur",
                            vec![SelectOption::new("RMB", "RMB"), SelectOption::new("Dollar", "Dollar")],
                        )
                        .value(Some(cur_currency.as_str()))
                        .on_choose(|st: &mut GalleryState, v, _| {
                            mutate_doc::<FormDocLocal>(st, "form", "form", |l| {
                                l.custom_currency = v.to_owned();
                            });
                        })
                        .build(fcx),
                    ))
            })
            .label("Price")
            .status_opt((loc.custom_price <= 0.0).then_some(ValidateStatus::Error))
            .error((loc.custom_price <= 0.0).then_some("Price must be greater than zero!"))
            .extra(format!(
                "Value: {} {}",
                loc.custom_price, loc.custom_currency
            )),
        )
        .build(cx);

    // 20. form-global-state
    let d_global_state = col()
        .w_full()
        .gap(10.0)
        .child(
            Form::new()
                .key("f-global")
                .layout(FormLayout::Horizontal)
                .label_width(92.0)
                .add_item(
                    FormItem::new(
                        "f-gl-user",
                        build_bound_input("f-gl-user-in", None, "username", "Account name", None, &loc.global_model, |l| &mut l.global_model, cx),
                    )
                    .label("Username")
                    .name("username")
                    .bind_model(&loc.global_model),
                )
                .build(cx),
        )
        .child(
            el().w_full()
                .padding(10.0)
                .radius(theme.border_radius)
                .fill(theme.color_fill_alter)
                .child(
                    text(loc.global_model.snapshot_json_pretty())
                        .font(theme.font_code())
                        .color(theme.color_text_secondary),
                ),
        );

    // 21. form-form-context
    if loc.context_modal_open {
        let modal_form = Form::new()
            .key("f-ctx-modal-form")
            .layout(FormLayout::Vertical)
            .add_item(
                FormItem::new(
                    "f-ctx-m-name",
                    Input::new("f-ctx-m-name-in", &empty_ed).placeholder("New user name").build(cx),
                )
                .label("User Name")
                .required(true),
            )
            .build(cx);
        let modal = Modal::new("f-ctx-modal", true, "Create New User", modal_form)
            .width(380.0)
            .ok_text("Add User")
            .on_ok(|st: &mut GalleryState, _| {
                let n = read_uncontrolled_input(&st.store, "doc/form", "f-ctx-m-name-in");
                write_uncontrolled_input(&st.store, "doc/form", "f-ctx-m-name-in", "");
                mutate_doc::<FormDocLocal>(st, "form", "form", |l| {
                    if !n.trim().is_empty() {
                        l.context_users.push(n.trim().to_owned());
                    }
                    l.context_modal_open = false;
                });
            })
            .on_cancel(|st: &mut GalleryState, _| {
                mutate_doc::<FormDocLocal>(st, "form", "form", |l| l.context_modal_open = false);
            })
            .build(cx);
        cx.push_modal(modal);
    }
    let d_context = col()
        .w_full()
        .gap(10.0)
        .child(
            Form::new()
                .key("f-ctx")
                .layout(FormLayout::Horizontal)
                .label_width(116.0)
                .add_item(
                    FormItem::new(
                        "f-ctx-grp",
                        Input::new("f-ctx-grp-in", &empty_ed).placeholder("Group name").build(cx),
                    )
                    .label("Group Name")
                    .required(true),
                )
                .add_item(
                    FormItem::new(
                        "f-ctx-list",
                        row()
                            .flex_wrap()
                            .gap(6.0)
                            .center_y()
                            .children(loc.context_users.iter().map(|u| Tag::new(u.clone()).preset(PresetColor::Blue).build(cx)))
                            .child(
                                Button::new("Add User")
                                    .size(ComponentSize::Small)
                                    .on_press(|st: &mut GalleryState| {
                                        mutate_doc::<FormDocLocal>(st, "form", "form", |l| {
                                            l.context_modal_open = true;
                                        });
                                    })
                                    .build(cx),
                            ),
                    )
                    .label("User List"),
                )
                .build(cx),
        );

    // 22. form-inline-login
    let inline_ok = loc.inline_login_model.is_submittable(cx.locale());
    let d_inline_login = Form::new()
        .key("f-inline-login")
        .layout(FormLayout::Inline)
        .add_item(
            FormItem::new(
                "f-il-user",
                build_bound_input("f-il-user-in", None, "username", "Username", Some(&icons::USER), &loc.inline_login_model, |l| &mut l.inline_login_model, cx),
            )
            .name("username")
            .bind_model(&loc.inline_login_model),
        )
        .add_item(
            FormItem::new(
                "f-il-pwd",
                build_bound_input("f-il-pwd-in", None, "password", "Password", Some(&icons::LOCK), &loc.inline_login_model, |l| &mut l.inline_login_model, cx),
            )
            .name("password")
            .bind_model(&loc.inline_login_model),
        )
        .add_item(
            FormItem::new(
                "f-il-sub",
                Button::new("Log in")
                    .primary()
                    .disabled(!inline_ok)
                    .on_press(|st: &mut GalleryState| {
                        mutate_doc::<FormDocLocal>(st, "form", "form", |l| {
                            let _ = l.inline_login_model.validate_all(&AntLocale::en_us());
                        });
                    })
                    .build(cx),
            ),
        )
        .build(cx);

    // 23. form-login
    let d_login = Form::new()
        .key("f-login")
        .max_width(340.0)
        .layout(FormLayout::Vertical)
        .add_item(
            FormItem::new(
                "f-lg-u",
                build_bound_input("f-lg-u-in", None, "username", "Username", Some(&icons::USER), &loc.login_model, |l| &mut l.login_model, cx),
            )
            .name("username")
            .bind_model(&loc.login_model),
        )
        .add_item(
            FormItem::new(
                "f-lg-p",
                build_bound_input("f-lg-p-in", None, "password", "Password", Some(&icons::LOCK), &loc.login_model, |l| &mut l.login_model, cx),
            )
            .name("password")
            .bind_model(&loc.login_model),
        )
        .item(
            row()
                .w_full()
                .pb(12.0)
                .justify_between()
                .center_y()
                .child(Checkbox::new("f-lg-rem", true).label("Remember me").build(cx))
                .child(text("Forgot password").font(theme.font_sm()).color(theme.primary.base)),
        )
        .item(
            Button::new("Log in")
                .primary()
                .block(true)
                .on_press(|st: &mut GalleryState| {
                    mutate_doc::<FormDocLocal>(st, "form", "form", |l| {
                        let _ = l.login_model.validate_all(&AntLocale::en_us());
                    });
                })
                .build(cx),
        )
        .build(cx);

    // 24. form-register & 30. form-form-dependencies (`password` + `confirm` with dependencies)
    let make_dep_form = |fkey: &'static str| {
        Form::new()
            .key(fkey)
            .layout(FormLayout::Horizontal)
            .label_width(136.0)
            .max_width(480.0)
            .add_item(
                FormItem::new(
                    format!("{fkey}-email"),
                    build_bound_input_dyn(format!("{fkey}-em-in"), "email", "name@example.com", &loc.deps_model, |l| &mut l.deps_model, cx),
                )
                .label("E-mail")
                .name("email")
                .required(true)
                .bind_model(&loc.deps_model),
            )
            .add_item(
                FormItem::new(
                    format!("{fkey}-pwd"),
                    build_bound_input_dyn(format!("{fkey}-pw-in"), "password", "Password", &loc.deps_model, |l| &mut l.deps_model, cx),
                )
                .label("Password")
                .name("password")
                .required(true)
                .bind_model(&loc.deps_model),
            )
            .add_item(
                FormItem::new(
                    format!("{fkey}-cfm"),
                    build_bound_input_dyn(format!("{fkey}-cf-in"), "confirm", "Confirm password", &loc.deps_model, |l| &mut l.deps_model, cx),
                )
                .label("Confirm Password")
                .name("confirm")
                .required(true)
                .bind_model(&loc.deps_model),
            )
            .item(
                row().pl(136.0).child(
                    Button::new("Validate Dependencies")
                        .primary()
                        .on_press(|st: &mut GalleryState| {
                            mutate_doc::<FormDocLocal>(st, "form", "form", |l| {
                                let _ = l.deps_model.validate_all(&AntLocale::en_us());
                            });
                        })
                        .build(cx),
                ),
            )
            .build(cx)
    };
    let d_register = make_dep_form("f-reg");
    let d_dependencies = make_dep_form("f-deps");

    // 25. form-advanced-search
    let count_fields = if loc.adv_search_expand { 6 } else { 3 };
    let mut grid_rows = col().w_full().gap(8.0);
    for chunk_start in (0..count_fields).step_by(3) {
        let mut r = row().w_full().flex_wrap().gap(12.0);
        for idx in chunk_start..(chunk_start + 3).min(count_fields) {
            r = r.child(
                el().w(160.0).child(
                    FormItem::new(
                        format!("f-as-{idx}"),
                        Input::new(format!("f-as-in-{idx}"), &empty_ed)
                            .placeholder(format!("Field {}", idx + 1))
                            .build(cx),
                    )
                    .label(format!("Field {}", idx + 1))
                    .layout(FormLayout::Vertical)
                    .build(cx),
                ),
            );
        }
        grid_rows = grid_rows.child(r);
    }
    let d_adv_search = col()
        .w_full()
        .gap(8.0)
        .child(grid_rows)
        .child(
            row()
                .w_full()
                .justify_end()
                .gap(8.0)
                .center_y()
                .child(Button::new("Search").primary().size(ComponentSize::Small).build(cx))
                .child(Button::new("Clear").size(ComponentSize::Small).build(cx))
                .child(
                    Button::new(if loc.adv_search_expand { "Collapse" } else { "Expand" })
                        .link_btn()
                        .size(ComponentSize::Small)
                        .on_press(|st: &mut GalleryState| {
                            mutate_doc::<FormDocLocal>(st, "form", "form", |l| {
                                l.adv_search_expand = !l.adv_search_expand;
                            });
                        })
                        .build(cx),
                ),
        );

    // 26. form-form-in-modal
    if loc.in_modal_open {
        let body = Form::new()
            .key("f-modal-form")
            .layout(FormLayout::Vertical)
            .add_item(
                FormItem::new(
                    "f-mf-title",
                    Input::new("f-mf-title-in", &empty_ed).placeholder("Collection title").build(cx),
                )
                .label("Title")
                .required(true),
            )
            .add_item(
                FormItem::new(
                    "f-mf-desc",
                    Input::new("f-mf-desc-in", &empty_ed).placeholder("Description").build(cx),
                )
                .label("Description"),
            )
            .build(cx);
        let modal = Modal::new("f-create-modal", true, "Create a new collection", body)
            .width(420.0)
            .ok_text("Create")
            .on_ok(|st: &mut GalleryState, _| {
                let t = read_uncontrolled_input(&st.store, "doc/form", "f-mf-title-in");
                mutate_doc::<FormDocLocal>(st, "form", "form", |l| {
                    l.in_modal_result = if t.trim().is_empty() {
                        "Public Collection".into()
                    } else {
                        t.trim().to_owned()
                    };
                    l.in_modal_open = false;
                });
            })
            .on_cancel(|st: &mut GalleryState, _| {
                mutate_doc::<FormDocLocal>(st, "form", "form", |l| l.in_modal_open = false);
            })
            .build(cx);
        cx.push_modal(modal);
    }
    let d_in_modal = row()
        .gap(12.0)
        .center_y()
        .child(
            Button::new("New Collection")
                .primary()
                .on_press(|st: &mut GalleryState| {
                    mutate_doc::<FormDocLocal>(st, "form", "form", |l| l.in_modal_open = true);
                })
                .build(cx),
        )
        .child(
            text(format!("Last created: {}", loc.in_modal_result))
                .font(theme.font_sm())
                .color(theme.color_text_secondary),
        );

    // 27. form-time-related-controls
    let seed_d = CalendarDate::new(2026, 12, 15);
    let d_time = Form::new()
        .key("f-time")
        .layout(FormLayout::Horizontal)
        .label_width(120.0)
        .add_item(
            FormItem::render("f-tm-dp", move |fcx| {
                DatePicker::new("f-tm-dp-in", Some(seed_d), seed_d).build(fcx)
            })
            .label("DatePicker"),
        )
        .add_item(
            FormItem::render("f-tm-rp", move |fcx| {
                RangePicker::new("f-tm-rp-in", Some(seed_d), Some(CalendarDate::new(2026, 12, 22)), seed_d).build(fcx)
            })
            .label("RangePicker"),
        )
        .add_item(
            FormItem::render("f-tm-tp", |fcx| {
                TimePicker::new("f-tm-tp-in", Some(TimeValue::new(9, 30, 0))).build(fcx)
            })
            .label("TimePicker"),
        )
        .build(cx);

    // 28. form-without-form-create
    let no_form_err = (loc.without_num < 8.0 || loc.without_num > 12.0)
        .then_some("Prime between 8 & 12 is 11!");
    let d_without = FormItem::new(
        "f-wo-item",
        InputNumber::new("f-wo-num", loc.without_num)
            .min(8.0)
            .max(12.0)
            .on_change(|st: &mut GalleryState, v, _| {
                mutate_doc::<FormDocLocal>(st, "form", "form", |l| l.without_num = v);
            })
            .build(cx),
    )
    .label("Number")
    .status(if no_form_err.is_some() {
        ValidateStatus::Error
    } else {
        ValidateStatus::Success
    })
    .error(no_form_err)
    .help("A prime is a natural number greater than 1.")
    .build(cx);

    // 29. form-dynamic-rule
    let dyn_err = (loc.dyn_rule_required && loc.dyn_rule_model.get_text("nickname").trim().is_empty())
        .then_some("Please input your nickname");
    let d_dynamic_rule = Form::new()
        .key("f-dyn-rule")
        .layout(FormLayout::Horizontal)
        .label_width(110.0)
        .add_item(
            FormItem::new(
                "f-dr-name",
                Input::new("f-dr-name-in", &empty_ed).placeholder("Please input your name").build(cx),
            )
            .label("Name")
            .required(true),
        )
        .add_item(
            FormItem::new(
                "f-dr-nick",
                build_bound_input("f-dr-nick-in", None, "nickname", "Please input your nickname", None, &loc.dyn_rule_model, |l| &mut l.dyn_rule_model, cx),
            )
            .label("Nickname")
            .required(loc.dyn_rule_required)
            .error(dyn_err),
        )
        .item(
            row().pl(110.0).child(
                Checkbox::new("f-dr-chk", loc.dyn_rule_required)
                    .label("Nickname is required")
                    .on_change(|st: &mut GalleryState| {
                        mutate_doc::<FormDocLocal>(st, "form", "form", |l| {
                            l.dyn_rule_required = !l.dyn_rule_required;
                        });
                    })
                    .build(cx),
            ),
        )
        .build(cx);

    // 31. form-validate-scroll-to-field
    let cx_scroll = cx.clone();
    let d_scroll = col()
        .w_full()
        .gap(10.0)
        .child(
            Form::new()
                .key("f-scroll-form")
                .scroll_height(180.0)
                .scroll_to_first_error(true)
                .layout(FormLayout::Vertical)
                .add_item(
                    FormItem::new(
                        "f-sc-1",
                        build_bound_input("f-sc-1-in", None, "f1", "First field", None, &loc.scroll_model, |l| &mut l.scroll_model, cx),
                    )
                    .name("f1")
                    .control_key("f-sc-1-in")
                    .label("Top Field")
                    .required(true)
                    .bind_model(&loc.scroll_model),
                )
                .item(el().w_full().h(120.0).fill(theme.color_fill_alter).radius(theme.border_radius).center().child(text("Scroll spacer section").font(theme.font_sm()).color(theme.color_text_tertiary)))
                .add_item(
                    FormItem::new(
                        "f-sc-2",
                        build_bound_input("f-sc-2-in", None, "f2", "Bottom required field", None, &loc.scroll_model, |l| &mut l.scroll_model, cx),
                    )
                    .name("f2")
                    .control_key("f-sc-2-in")
                    .label("Target Error Field")
                    .required(true)
                    .bind_model(&loc.scroll_model),
                )
                .build(cx),
        )
        .child(
            Button::new("Validate & Scroll to First Error")
                .primary()
                .on_press_tx(move |st: &mut GalleryState, tx| {
                    mutate_doc::<FormDocLocal>(st, "form", "form", |l| {
                        let _ = Form::submit_and_scroll(
                            &cx_scroll,
                            "f-scroll-form",
                            &mut l.scroll_model,
                            FormScrollOptions::default(),
                            tx,
                        );
                    });
                })
                .build(cx),
        );

    // 32. form-getValueProps-normalize
    let norm_val = loc.normalize_model.get_text("code").to_owned();
    let d_normalize = col()
        .w_full()
        .gap(8.0)
        .child(
            Form::new()
                .key("f-norm")
                .layout(FormLayout::Horizontal)
                .label_width(110.0)
                .add_item(
                    FormItem::new(
                        "f-norm-code",
                        build_bound_input("f-norm-in", None, "code", "Type lowercase (normalized UPPER)", None, &loc.normalize_model, |l| &mut l.normalize_model, cx),
                    )
                    .label("Normalized")
                    .name("code")
                    .bind_model(&loc.normalize_model),
                )
                .build(cx),
        )
        .child(
            text(format!("Stored normalized value: \"{norm_val}\""))
                .font(theme.font_sm())
                .color(theme.color_text_secondary),
        );

    vec![
        CodeBoxSpec::new("form-nest-messages", "自定义校验模板 (ValidateMessages)", "使用 ValidateMessages 自定义必选与格式异常提示模板。", "FormModel::new().with_messages(ValidateMessages::default().required(...))", d_nest_msgs),
        CodeBoxSpec::new("form-complex-form-control", "复杂表单控件组合", "单个 FormItem 内嵌入多个子输入框与行内提示。", "FormItem::render(\"id\", |cx| row()...).build(cx)", d_complex_ctrl),
        CodeBoxSpec::new("form-customized-form-controls", "自定义表单控件", "自定义数值+币种组合控件接入 FormItem。", "FormItem::render(\"price\", ...).label(\"Price\").build(cx)", d_customized),
        CodeBoxSpec::new("form-global-state", "表单数据存储于上层状态", "实时将 FormModel 状态同步展示为 JSON 快照。", "model.snapshot_json_pretty()", d_global_state),
        CodeBoxSpec::new("form-form-context", "多表单联动", "弹窗子表单新增成员后回填至主表单展示。", "Form::new().add_item(...).build(cx)", d_context),
        CodeBoxSpec::new("form-inline-login", "内联登录栏", "当账户或密码未满足规则时自动禁用登录按钮。", "Form::new().layout(FormLayout::Inline).build(cx)", d_inline_login),
        CodeBoxSpec::new("form-login", "登录框", "经典带前缀图标、记住密码与登录按钮表单。", "Form::new().max_width(340.0).build(cx)", d_login),
        CodeBoxSpec::new("form-register", "注册新用户", "包含邮箱校验与密码一致性联动校验。", "FormModel::with_field(\"confirm\", FormFieldSpec::new().dependencies(...))", d_register),
        CodeBoxSpec::new("form-advanced-search", "高级搜索", "多列搜索网格，支持展开/收起更多条件字段。", "Form::new().build(cx)", d_adv_search),
        CodeBoxSpec::new("form-form-in-modal", "弹出层中的新建表单", "点击按钮打开内置表单的 Modal 对话框。", "Modal::new(\"m\", open, title, Form::new()...).build(cx)", d_in_modal),
        CodeBoxSpec::new("form-time-related-controls", "时间类控件", "DatePicker、RangePicker、TimePicker 继承 Form 字段尺寸上下文。", "Form::new().add_item(...).build(cx)", d_time),
        CodeBoxSpec::new("form-without-form-create", "自行处理表单数据", "直接使用 FormItem 包装受控控件与提示信息。", "FormItem::new(\"k\", input).status(status).error(err).build(cx)", d_without),
        CodeBoxSpec::new("form-dynamic-rule", "动态校验规则", "勾选框动态切换字段必选属性与实时错误提示。", "FormItem::new(...).required(required).error(err).build(cx)", d_dynamic_rule),
        CodeBoxSpec::new("form-form-dependencies", "校验与字段依赖 (Dependencies)", "密码变更时自动重新验证确认密码依赖规则。", "FormFieldSpec::new().dependencies(vec![\"password\".into()])", d_dependencies),
        CodeBoxSpec::new("form-validate-scroll-to-field", "校验滑动到对应字段 (scrollToFirstError)", "提交验证失败时使用平滑弹簧滚动至首个错误字段并自动聚焦。", "Form::submit_and_scroll(cx, key, &mut model, opts, tx)", d_scroll),
        CodeBoxSpec::new("form-getValueProps-normalize", "字段归一化 (Normalize)", "输入通过 FormFieldSpec::normalize 自动清洗并转为大写存储。", "FormFieldSpec::new().normalize(|v| ...)", d_normalize),
    ]
}
