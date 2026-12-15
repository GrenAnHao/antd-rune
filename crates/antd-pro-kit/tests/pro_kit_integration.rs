#![forbid(unsafe_code)]

use std::rc::Rc;

use antd_desktop::{TitleBar, VirtualDataGrid, GridColumn};
use antd_primitives::testing::{RuneTestHarness, run_matrix_with, MatrixConfig};
use antd_pro_kit::prelude::*;
use rune::{Key, col, row, text};

fn a11y_json<S: 'static>(h: &RuneTestHarness<S>) -> String {
    h.runtime().accessibility_json().to_string()
}

fn rect_of<S: 'static>(h: &RuneTestHarness<S>, key: &str) -> [f32; 4] {
    h.elements()
        .into_iter()
        .find(|e| !e.exiting && e.key.as_deref() == Some(key))
        .unwrap_or_else(|| panic!("Element `{key}` not found in runtime"))
        .rect
}

fn rich_fields() -> Vec<SchemaField> {
    vec![
        SchemaField::text("name", "Service Name")
            .required(true)
            .rule(FormRule::min_len(3))
            .hint("Lowercase service slug")
            .tooltip("Unique cluster identifier")
            .default_value("api-gw"),
        SchemaField::password("token", "Deploy Token").placeholder("Enter token"),
        SchemaField::textarea("notes", "Release Notes").rows(2),
        SchemaField::number("replicas", "Replicas")
            .min(1.0)
            .max(16.0)
            .step(1.0)
            .default_value(2.0),
        SchemaField::select(
            "tier",
            "Priority Tier",
            vec![
                SelectOption::new("p0", "P0 Critical"),
                SelectOption::new("p1", "P1 Standard"),
                SelectOption::new("p2", "P2 Low"),
            ],
        )
        .required(true),
        SchemaField::select(
            "zones",
            "Target Zones",
            vec![
                SelectOption::new("hz", "Hangzhou"),
                SelectOption::new("sh", "Shanghai"),
            ],
        )
        .multiple(true),
        SchemaField::switch("canary", "Canary Rollout")
            .checked_text("On")
            .unchecked_text("Off")
            .default_value(false),
        SchemaField::checkbox("confirm", "Confirm")
            .checkbox_label("Reviewed manifest")
            .default_value(false),
        SchemaField::checkbox_group(
            "checks",
            "Pre-flight Checks",
            vec![
                ChoiceOption::new("lint", "Lint"),
                ChoiceOption::new("smoke", "Smoke"),
            ],
        ),
        SchemaField::radio(
            "strategy",
            "Rollout Strategy",
            vec![
                ChoiceOption::new("blue-green", "Blue/Green"),
                ChoiceOption::new("canary", "Canary"),
            ],
        )
        .radio_button(RadioButtonStyle::Solid)
        .default_value("blue-green"),
        SchemaField::date("window", "Maintenance Date")
            .view_month(CalendarDate::new(2026, 12, 1)),
    ]
}

#[test]
fn schema_form_all_field_types_and_four_variants_render_cleanly() {
    #[derive(Clone, Copy)]
    struct VarState {
        variant: Variant,
    }

    let mut h = RuneTestHarness::new(
        VarState {
            variant: Variant::Outlined,
        },
        |s, cx| {
            SchemaForm::new("var-form", rich_fields())
                .variant(s.variant)
                .columns(2)
                .build(cx)
        },
        (1100.0, 960.0),
    );

    for v in [
        Variant::Outlined,
        Variant::Filled,
        Variant::Underlined,
        Variant::Borderless,
    ] {
        h.state_mut().variant = v;
        h.pump_rendered_frames(2, 1.0 / 60.0);
        h.assert_no_duplicate_keys();
        assert!(
            h.overflow_warnings().is_empty(),
            "Unexpected overflow in variant {v:?}: {:?}",
            h.overflow_warnings()
        );
        h.assert_no_sticky_mouse_focus();
    }

    let a11y = a11y_json(&h);
    assert!(a11y.contains("Service Name"));
    assert!(a11y.contains("Lowercase service slug"));
    assert!(a11y.contains("Submit"));
    assert!(a11y.contains("Reset"));
}

#[test]
fn schema_form_validation_submit_reset_and_uncontrolled_persistence() {
    #[derive(Default)]
    struct FormAppState {
        submitted: Vec<SchemaFormValues>,
        failed: Vec<Vec<SchemaFieldError>>,
        resets: usize,
        mount_form: bool,
    }

    let fields = vec![
        SchemaField::text("name", "Name")
            .required(true)
            .rule(FormRule::min_len(3))
            .hint("At least 3 chars")
            .default_value("init-svc"),
        SchemaField::text("email", "Email")
            .required(true)
            .rule(FormRule::email()),
        SchemaField::number("count", "Count")
            .min(1.0)
            .max(10.0)
            .step(1.0)
            .default_value(2.0),
        SchemaField::select(
            "role",
            "Role",
            vec![
                SelectOption::new("admin", "Administrator"),
                SelectOption::new("viewer", "Viewer"),
            ],
        )
        .required(true),
        SchemaField::switch("active", "Active").default_value(false),
        SchemaField::checkbox("terms", "Terms")
            .checkbox_label("Accept")
            .default_value(false),
        SchemaField::radio(
            "mode",
            "Mode",
            vec![
                ChoiceOption::new("fast", "Fast"),
                ChoiceOption::new("safe", "Safe"),
            ],
        )
        .default_value("fast"),
        SchemaField::date("due", "Due Date").view_month(CalendarDate::new(2026, 12, 1)),
    ];

    let mut h = RuneTestHarness::new(
        FormAppState {
            mount_form: true,
            ..Default::default()
        },
        move |s, cx| {
            if !s.mount_form {
                return col().key("unmounted").child(text("Closed"));
            }
            SchemaForm::new("svc-form", fields.clone())
                .on_submit(|st: &mut FormAppState, vals, _| st.submitted.push(vals))
                .on_submit_failed(|st: &mut FormAppState, errs, _| st.failed.push(errs))
                .on_reset(|st: &mut FormAppState, _| st.resets += 1)
                .build(cx)
        },
        (960.0, 960.0),
    );
    h.pump_rendered_frames(2, 1.0 / 60.0);

    // Hint visible; submitting before filling required fields fails with localized errors.
    assert!(a11y_json(&h).contains("At least 3 chars"));
    h.click_key("svc-form/submit");
    h.pump_rendered_frames(1, 1.0 / 60.0);
    assert!(h.state().submitted.is_empty());
    assert_eq!(h.state().failed.len(), 1);
    assert!(a11y_json(&h).contains("Please enter Email"));
    assert!(a11y_json(&h).contains("Please select Role"));

    // Type invalid email first -> email format error; then complete valid email -> clears.
    h.click_key("svc-form/field/email");
    h.type_text("alice");
    h.pump_rendered_frames(1, 1.0 / 60.0);
    assert!(a11y_json(&h).contains("Email is not a valid email"));
    h.type_text("@example.com");
    h.pump_rendered_frames(1, 1.0 / 60.0);
    assert!(!a11y_json(&h).contains("Email is not a valid email"));

    // Step count up: 2 -> 3.
    h.click_key("svc-form/field/count/up");
    h.pump_rendered_frames(1, 1.0 / 60.0);

    // Choose Select option 0 ("admin").
    h.click_key("svc-form/field/role/trigger");
    h.pump_rendered_frames(2, 1.0 / 60.0);
    h.click_key("svc-form/field/role/opt-0");
    h.pump_rendered_frames(1, 1.0 / 60.0);

    // Toggle Switch, Checkbox, Radio, and pick DatePicker day 15.
    h.click_key("svc-form/field/active");
    h.click_key("svc-form/field/terms");
    h.click_key("svc-form/field/mode/safe");
    h.click_key("svc-form/field/due/trigger");
    h.pump_rendered_frames(2, 1.0 / 60.0);
    h.click_key("svc-form/field/due/d-15");
    h.pump_rendered_frames(1, 1.0 / 60.0);

    // Pump past grace epochs and verify uncontrolled state persists across frames.
    h.pump_rendered_frames(6, 1.0 / 60.0);
    let snap = SchemaForm::read_values(&h.store(), "", "svc-form").expect("store state");
    assert_eq!(snap.text("email"), "alice@example.com");
    assert_eq!(snap.number("count"), Some(3.0));
    assert_eq!(snap.text("role"), "admin");
    assert!(snap.bool("active"));
    assert!(snap.bool("terms"));
    assert_eq!(snap.text("mode"), "safe");
    assert_eq!(snap.date("due"), Some(CalendarDate::new(2026, 12, 15)));

    // Submit succeeds with all edited values.
    h.click_key("svc-form/submit");
    h.pump_rendered_frames(1, 1.0 / 60.0);
    assert_eq!(h.state().submitted.len(), 1);
    let submitted = &h.state().submitted[0];
    assert_eq!(submitted.text("name"), "init-svc");
    assert_eq!(submitted.text("email"), "alice@example.com");
    assert_eq!(submitted.number("count"), Some(3.0));
    assert_eq!(submitted.text("role"), "admin");
    assert!(submitted.bool("active"));
    assert!(submitted.bool("terms"));
    assert_eq!(submitted.text("mode"), "safe");
    assert_eq!(submitted.date("due"), Some(CalendarDate::new(2026, 12, 15)));
    h.assert_no_sticky_mouse_focus();

    // Reset restores initial values and clears errors/touched.
    h.click_key("svc-form/reset");
    h.pump_rendered_frames(1, 1.0 / 60.0);
    assert_eq!(h.state().resets, 1);
    let after_reset = SchemaForm::read_values(&h.store(), "", "svc-form").expect("reset state");
    assert_eq!(after_reset.text("name"), "init-svc");
    assert_eq!(after_reset.text("email"), "");
    assert_eq!(after_reset.number("count"), Some(2.0));
    assert_eq!(after_reset.text("role"), "");
    assert!(!after_reset.bool("active"));
    assert!(!after_reset.bool("terms"));
    assert_eq!(after_reset.text("mode"), "fast");
    assert_eq!(after_reset.date("due"), None);
    h.assert_no_sticky_mouse_focus();

    // Unmounting reclaims all SchemaForm & child widget store entries cleanly.
    h.state_mut().mount_form = false;
    h.pump_grace_epochs(1.0 / 60.0);
    h.assert_store_gc_clean(0);
}

#[test]
fn schema_form_controlled_values_and_responsive_columns() {
    assert_eq!(SchemaForm::effective_columns_for_width(3, 1280.0), 3);
    assert_eq!(SchemaForm::effective_columns_for_width(3, 768.0), 3);
    assert_eq!(SchemaForm::effective_columns_for_width(3, 640.0), 2);
    assert_eq!(SchemaForm::effective_columns_for_width(3, 480.0), 1);

    struct CtrlState {
        values: SchemaFormValues,
    }

    let fields = vec![
        SchemaField::text("a", "Field A"),
        SchemaField::text("b", "Field B"),
        SchemaField::text("c", "Field C"),
    ];

    let mut h = RuneTestHarness::new(
        CtrlState {
            values: SchemaFormValues::new().with("a", "alpha"),
        },
        move |s, cx| {
            SchemaForm::new("ctrl-form", fields.clone())
                .values(&s.values)
                .columns(3)
                .on_values_change(|st: &mut CtrlState, next, _| st.values = next)
                .build(cx)
        },
        (1200.0, 600.0),
    );
    h.pump_rendered_frames(2, 1.0 / 60.0);

    // At 1200px (Lg/Xl), all 3 fields share row 0 horizontally.
    let ra = rect_of(&h, "ctrl-form/item/a");
    let rb = rect_of(&h, "ctrl-form/item/b");
    let rc = rect_of(&h, "ctrl-form/item/c");
    assert!((ra[1] - rb[1]).abs() < 2.0 && (rb[1] - rc[1]).abs() < 2.0);
    assert!(ra[0] < rb[0] && rb[0] < rc[0]);

    // Edit controlled text field A and verify parent state updates.
    h.click_key("ctrl-form/field/a");
    h.type_text("-1");
    h.pump_rendered_frames(1, 1.0 / 60.0);
    assert_eq!(h.state().values.text("a"), "alpha-1");

    // External state mutation syncs back to the input and Reset restores empty.
    h.state_mut().values.set("b", "beta");
    h.pump_rendered_frames(1, 1.0 / 60.0);
    assert_eq!(h.state().values.text("b"), "beta");

    // Resize to narrow 480px viewport -> collapses cleanly into 1 column with 0 overflows.
    h.set_viewport(480.0, 720.0);
    h.pump_rendered_frames(2, 1.0 / 60.0);
    assert!(h.overflow_warnings().is_empty());
    let ra_sm = rect_of(&h, "ctrl-form/item/a");
    let rb_sm = rect_of(&h, "ctrl-form/item/b");
    let rc_sm = rect_of(&h, "ctrl-form/item/c");
    assert!(ra_sm[1] < rb_sm[1] && rb_sm[1] < rc_sm[1]);

    h.click_key("ctrl-form/reset");
    h.pump_rendered_frames(1, 1.0 / 60.0);
    assert_eq!(h.state().values.text("a"), "");
    assert_eq!(h.state().values.text("b"), "");
}

#[test]
fn pro_toolbar_and_crud_toolbar_interactions_and_responsive_wrap() {
    #[derive(Default)]
    struct TbState {
        live_query: String,
        submitted_query: String,
        view: String,
        filter: Option<String>,
        tags: Vec<String>,
        density: Option<DensityProfile>,
        reloads: usize,
        resets: usize,
        created: usize,
        bulk_deleted: usize,
        bulk_exported: usize,
        cleared_sel: usize,
        selected_count: usize,
    }

    let mut h = RuneTestHarness::new(
        TbState {
            view: "table".into(),
            selected_count: 3,
            ..Default::default()
        },
        |s, cx| {
            let pro = ProToolbar::new("pro-tb")
                .title("Deployments")
                .total_count(8)
                .view_options(vec![
                    ProToolbarViewOption::new("table", "Table"),
                    ProToolbarViewOption::new("cards", "Cards"),
                ])
                .filter_options(vec![
                    SelectOption::new("active", "Active"),
                    SelectOption::new("paused", "Paused"),
                ])
                .filter_tags(vec![
                    ProToolbarTag::new("p0", "P0"),
                    ProToolbarTag::new("canary", "Canary"),
                ])
                .show_density(true)
                .show_reload(true)
                .show_reset(true)
                .selected_count(s.selected_count)
                .on_search_change(|st: &mut TbState, q, _| st.live_query = q.to_owned())
                .on_search(|st: &mut TbState, q, _| st.submitted_query = q.to_owned())
                .on_view_change(|st: &mut TbState, v, _| st.view = v.to_owned())
                .on_filter_change(|st: &mut TbState, f, _| st.filter = f.map(str::to_owned))
                .on_tags_change(|st: &mut TbState, tags| st.tags = tags)
                .on_density_change(|st: &mut TbState, d, _| st.density = Some(d))
                .on_reload(|st: &mut TbState, _| st.reloads += 1)
                .on_reset(|st: &mut TbState, _| st.resets += 1)
                .on_clear_selection(|st: &mut TbState, _| {
                    st.cleared_sel += 1;
                    st.selected_count = 0;
                })
                .build(cx);

            let crud = CrudToolbar::new("crud-tb")
                .title("Work Orders")
                .total_count(0)
                .selected_count(2)
                .empty(true)
                .bordered(true)
                .on_create(|st: &mut TbState, _| st.created += 1)
                .on_bulk_export(|st: &mut TbState, _| st.bulk_exported += 1)
                .on_bulk_delete(|st: &mut TbState, _| st.bulk_deleted += 1)
                .build(cx);

            col().w_full().padding(12.0).gap(16.0).child(pro).child(crud)
        },
        (1100.0, 800.0),
    );
    h.pump_rendered_frames(2, 1.0 / 60.0);

    // Search typing + Enter submit + button submit.
    h.click_key("pro-tb/search");
    h.type_text("edge");
    h.pump_rendered_frames(1, 1.0 / 60.0);
    assert_eq!(h.state().live_query, "edge");
    h.press_key(Key::Enter);
    h.pump_rendered_frames(1, 1.0 / 60.0);
    assert_eq!(h.state().submitted_query, "edge");

    // View switch (Segmented).
    h.click_key("pro-tb/view/cards");
    h.pump_rendered_frames(1, 1.0 / 60.0);
    assert_eq!(h.state().view, "cards");

    // Filter select choose & clear.
    h.click_key("pro-tb/filter/trigger");
    h.pump_rendered_frames(2, 1.0 / 60.0);
    h.click_key("pro-tb/filter/opt-0");
    h.pump_rendered_frames(1, 1.0 / 60.0);
    assert_eq!(h.state().filter.as_deref(), Some("active"));
    h.click_key("pro-tb/filter/clear");
    h.pump_rendered_frames(1, 1.0 / 60.0);
    assert_eq!(h.state().filter, None);

    // Quick filter CheckableTag.
    h.click_key("pro-tb/tag/p0");
    h.pump_rendered_frames(1, 1.0 / 60.0);
    assert_eq!(h.state().tags, vec!["p0".to_owned()]);

    // Density Dropdown selection (item-3 = IdeDense).
    h.click_key("pro-tb/density-btn");
    h.pump_rendered_frames(2, 1.0 / 60.0);
    h.click_key("pro-tb/density/item-3");
    h.pump_rendered_frames(1, 1.0 / 60.0);
    assert_eq!(h.state().density, Some(DensityProfile::IdeDense));

    // Reload & Reset.
    h.click_key("pro-tb/reload");
    h.pump_rendered_frames(1, 1.0 / 60.0);
    assert_eq!(h.state().reloads, 1);

    h.click_key("pro-tb/reset");
    h.pump_rendered_frames(1, 1.0 / 60.0);
    assert_eq!(h.state().resets, 1);
    assert_eq!(
        ProToolbar::read_state(&h.store(), "", "pro-tb").search,
        ""
    );

    // Clear selection & CrudToolbar create / bulk export / bulk delete.
    h.click_key("pro-tb/clear-sel");
    h.click_key("crud-tb/create");
    h.click_key("crud-tb/bulk/export");
    h.click_key("crud-tb/bulk/delete");
    h.pump_rendered_frames(1, 1.0 / 60.0);
    assert_eq!(h.state().cleared_sel, 1);
    assert_eq!(h.state().created, 1);
    assert_eq!(h.state().bulk_exported, 1);
    assert_eq!(h.state().bulk_deleted, 1);
    h.assert_no_sticky_mouse_focus();
    h.assert_no_duplicate_keys();

    // Responsive wrap check at 480px narrow desktop viewport.
    h.set_viewport(480.0, 820.0);
    h.pump_rendered_frames(2, 1.0 / 60.0);
    assert!(
        h.overflow_warnings().is_empty(),
        "Toolbar overflow at 480px: {:?}",
        h.overflow_warnings()
    );
    let left_r = rect_of(&h, "pro-tb/left");
    let right_r = rect_of(&h, "pro-tb/right");
    assert!(
        right_r[1] >= left_r[1] + 20.0,
        "Expected right cluster to wrap below left cluster at 480px: left={left_r:?}, right={right_r:?}"
    );
}

#[test]
fn single_frame_cross_crate_locale_propagation_and_8way_matrix() {
    #[derive(Clone)]
    struct GridItem {
        id: String,
    }

    let form_fields = vec![
        SchemaField::text("name", "Name").required(true),
        SchemaField::select(
            "tier",
            "Tier",
            vec![SelectOption::new("a", "Alpha")],
        ),
    ];

    let grid_rows = Rc::new(Vec::<GridItem>::new());
    let grid_cols = vec![GridColumn::text("id", "ID", |r: &GridItem| r.id.clone()).width(120.0)];

    let mut h = RuneTestHarness::new(
        (),
        move |_, cx| {
            // 1. antd-widgets (`Select`, `Empty` / `AntLocale`)
            let widget_empty = Empty::new().key("w-empty").simple(true).build(cx);
            let widget_select = Select::new("w-sel", Vec::new()).build(cx);

            // 2. antd-desktop (`TitleBar`, `VirtualDataGrid` / `DesktopLocale`)
            let desktop_title = TitleBar::new("d-titlebar").title("Console").build(cx);
            let desktop_grid = VirtualDataGrid::new(
                "d-grid",
                grid_cols.clone(),
                grid_rows.clone(),
                |r| r.id.clone(),
            )
            .height(120.0)
            .build(cx);

            // 3. antd-pro-kit (`CrudToolbar`, `SchemaForm` / `ProLocale`)
            let pro_toolbar = CrudToolbar::new("p-crud")
                .selected_count(2)
                .empty(true)
                .on_bulk_delete(|_: &mut (), _| {})
                .build(cx);
            let pro_form = SchemaForm::new("p-form", form_fields.clone())
                .on_submit(|_: &mut (), _, _| {})
                .build(cx);

            col()
                .w_full()
                .padding(12.0)
                .gap(12.0)
                .child(desktop_title)
                .child(row().gap(12.0).child(widget_select).child(widget_empty))
                .child(desktop_grid)
                .child(pro_toolbar)
                .child(pro_form)
        },
        (1200.0, 920.0),
    );
    h.pump_rendered_frames(2, 1.0 / 60.0);

    // Trigger required validation on SchemaForm while in en-US.
    h.click_key("p-form/submit");
    h.pump_rendered_frames(1, 1.0 / 60.0);

    let en_a11y = a11y_json(&h);
    // antd-widgets
    assert!(en_a11y.contains("Please select"));
    assert!(en_a11y.contains("No data"));
    // antd-desktop
    assert!(en_a11y.contains("Minimize"));
    assert!(en_a11y.contains("Close"));
    // antd-pro-kit
    assert!(en_a11y.contains("Submit"));
    assert!(en_a11y.contains("Reset"));
    assert!(en_a11y.contains("Please enter Name"));
    assert!(en_a11y.contains("New"));
    assert!(en_a11y.contains("Reload"));
    assert!(en_a11y.contains("Delete Selected"));
    assert!(en_a11y.contains("2 items selected"));
    assert!(en_a11y.contains("No matching items"));

    // Switch root UiCtx locale to zh-CN (`set_locale` renders ONE dt=0 frame immediately!).
    h.set_locale(AntLocale::zh_cn());
    let zh_a11y = a11y_json(&h);

    // All three crates update inside that exact same single frame!
    // antd-widgets (`AntLocale`)
    assert!(zh_a11y.contains("请选择"));
    assert!(zh_a11y.contains("暂无数据"));
    // antd-desktop (`DesktopLocale`)
    assert!(zh_a11y.contains("最小化"));
    assert!(zh_a11y.contains("关闭"));
    // antd-pro-kit (`ProLocale`)
    assert!(zh_a11y.contains("提交"));
    assert!(zh_a11y.contains("重置"));
    assert!(zh_a11y.contains("请输入Name"));
    assert!(zh_a11y.contains("新建"));
    assert!(zh_a11y.contains("刷新"));
    assert!(zh_a11y.contains("批量删除"));
    assert!(zh_a11y.contains("已选择 2 项"));
    assert!(zh_a11y.contains("暂无匹配数据"));

    // Switch back to en-US in a single frame.
    h.set_locale(AntLocale::en_us());
    let back_en = a11y_json(&h);
    assert!(back_en.contains("Minimize"));
    assert!(back_en.contains("Submit"));
    assert!(back_en.contains("Please enter Name"));

    // 8-way (Light/Dark x Standard/IdeDense x en-US/zh-CN) matrix check.
    let report = run_matrix_with(
        MatrixConfig {
            viewport: (1280.0, 900.0),
            check_overflows: true,
        },
        |_| (),
        |_, cx| {
            let tb = CrudToolbar::new("mx-tb")
                .title("Matrix")
                .selected_count(1)
                .on_bulk_delete(|_: &mut (), _| {})
                .build(cx);
            let sf = SchemaForm::new(
                "mx-form",
                vec![
                    SchemaField::text("svc", "Service").required(true),
                    SchemaField::number("n", "Count").default_value(1.0),
                    SchemaField::switch("sw", "Enabled").default_value(true),
                ],
            )
            .columns(2)
            .build(cx);
            col().w_full().padding(12.0).gap(12.0).child(tb).child(sf)
        },
        |harness, variant| {
            let loc = harness.locale().ext::<ProLocale>();
            let text_dump = a11y_json(harness);
            assert!(text_dump.contains(&loc.form.submit), "variant={}", variant.id());
            assert!(text_dump.contains(&loc.crud.create_action), "variant={}", variant.id());
            harness.assert_no_sticky_mouse_focus();
        },
    );
    assert_eq!(report.variants.len(), 8);
}
