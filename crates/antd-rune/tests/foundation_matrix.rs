//! Comprehensive end-to-end integration tests for the `UiCtx`, `WidgetStore`, `AntLocale`,
//! `DensityProfile`, `DesktopHost`/`HeadlessHost`, `IconSource`/`Slot`/`PartModifiers`,
//! and `RuneTestHarness` foundation contracts (Tasks 4.1–5.3 & 6.3).

#![forbid(unsafe_code)]

use std::rc::Rc;
use std::sync::Arc;

use antd_rune::data_entry::form::RequiredMark;
use antd_rune::icons;
use antd_rune::locale::is_zh_cn_tag;
use antd_rune::prelude::*;
use antd_rune::testing::{
    MatrixConfig, MatrixLocale, MotionCurveSpec, RuneTestHarness, run_matrix, run_matrix_with,
};
use rune::{Color, Icon, TextEdit, col, el, row, text};

#[derive(Clone, Debug, PartialEq)]
struct SurfacePanelToken {
    bg: Color,
    accent: Color,
}

impl CustomToken for SurfacePanelToken {
    fn derive(theme: &AntTheme) -> Self {
        Self {
            bg: theme.color_bg_elevated,
            accent: theme.primary.base,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct ToolbarCopyLocale {
    title: &'static str,
}

impl CustomLocale for ToolbarCopyLocale {
    fn for_locale(lang_tag: &str) -> Self {
        if is_zh_cn_tag(lang_tag) {
            Self { title: "工具栏" }
        } else {
            Self { title: "Toolbar" }
        }
    }
}

fn has_live_text<S: 'static>(h: &RuneTestHarness<S>, needle: &str) -> bool {
    h.elements()
        .into_iter()
        .any(|e| !e.exiting && e.text.as_deref() == Some(needle))
}

fn has_any_text_containing<S: 'static>(h: &RuneTestHarness<S>, needle: &str) -> bool {
    h.elements()
        .into_iter()
        .any(|e| !e.exiting && e.text.as_deref().is_some_and(|t| t.contains(needle)))
}

fn has_live_label<S: 'static>(h: &RuneTestHarness<S>, key: &str, expected: &str) -> bool {
    h.elements()
        .into_iter()
        .any(|e| !e.exiting && e.key.as_deref() == Some(key) && e.label.as_deref() == Some(expected))
}

fn has_live_key<S: 'static>(h: &RuneTestHarness<S>, key: &str) -> bool {
    h.elements()
        .into_iter()
        .any(|e| !e.exiting && e.key.as_deref() == Some(key))
}

#[test]
fn foundation_8way_theme_density_locale_matrix_and_store_gc() {
    #[derive(Clone)]
    struct MatrixAppState {
        mount_dynamic: bool,
        modal_open: bool,
        selected_city: Option<String>,
        active_tab: String,
    }

    impl Default for MatrixAppState {
        fn default() -> Self {
            Self {
                mount_dynamic: false,
                modal_open: false,
                selected_city: None,
                active_tab: "t1".into(),
            }
        }
    }

    let report = run_matrix_with(
        MatrixConfig {
            viewport: (1280.0, 900.0),
            check_overflows: true,
        },
        |_| MatrixAppState::default(),
        |s, cx| {
            let ext_tok = cx.theme_ext::<SurfacePanelToken>();
            let ext_loc = cx.locale_ext::<ToolbarCopyLocale>();

            let header = row()
                .key("hdr")
                .px(12.0)
                .py(6.0)
                .gap(8.0)
                .fill(ext_tok.bg)
                .center_y()
                .child(text(ext_loc.title).key("ext-title").color(ext_tok.accent))
                .child(
                    Button::new("Action")
                        .key("density-btn")
                        .primary()
                        .on_press(|st: &mut MatrixAppState| st.modal_open = true)
                        .build(cx),
                );

            let tabs = Tabs::new(
                "mx-tabs",
                s.active_tab.clone(),
                vec![
                    TabPane::new("t1", "Alpha", text("Tab Alpha")),
                    TabPane::new("t2", "Beta", text("Tab Beta")),
                ],
            )
            .on_change(|st: &mut MatrixAppState, k, _| st.active_tab = k.to_owned())
            .build(cx);

            let select = Select::new(
                "mx-sel",
                vec![
                    SelectOption::new("hz", "Hangzhou"),
                    SelectOption::new("bj", "Beijing"),
                ],
            )
            .value(s.selected_city.as_deref())
            .on_choose(|st: &mut MatrixAppState, v, _| st.selected_city = Some(v.to_owned()))
            .build(cx);

            let pagination = Pagination::new("mx-pg", 2, 120)
                .show_total_range(true)
                .show_quick_jumper(true)
                .build(cx);

            let empty = Empty::new().key("mx-empty").build(cx);

            let mut root = col()
                .key("mx-root")
                .w_full()
                .padding(16.0)
                .gap(12.0)
                .child(header)
                .child(tabs)
                .child(select)
                .child(pagination)
                .child(empty);

            if s.mount_dynamic {
                root = root
                    .child(
                        Text::new("cargo test --workspace")
                            .key("mx-dyn-typo")
                            .copyable_default()
                            .build(cx),
                    )
                    .child(
                        Popconfirm::uncontrolled(
                            "mx-dyn-pc",
                            "Confirm?",
                            Button::new("Delete").key("mx-dyn-pc-btn").build(cx),
                        )
                        .build(cx),
                    );
            }

            if s.modal_open {
                Modal::new("mx-modal", true, "Confirm", text("Proceed?"))
                    .on_ok(|st: &mut MatrixAppState, _| st.modal_open = false)
                    .on_cancel(|st: &mut MatrixAppState, _| st.modal_open = false)
                    .build(cx);
            }

            root
        },
        |h, variant| {
            let btn_h = h.presented("density-btn").expect("density-btn presented").0[3];
            if variant.density == DensityProfile::IdeDense {
                assert!(
                    btn_h < 28.0,
                    "IdeDense button height must scale below 28px, got {btn_h}"
                );
            } else {
                assert!(
                    (btn_h - 32.0).abs() <= 1.0,
                    "Standard button height expected ~32px, got {btn_h}"
                );
            }

            match variant.locale {
                MatrixLocale::EnUs => {
                    assert!(has_live_text(h, "Toolbar"));
                    assert!(has_live_text(h, "Please select"));
                    assert!(has_live_text(h, "No data"));
                    assert!(has_live_text(h, "Go to"));
                }
                MatrixLocale::ZhCn => {
                    assert!(has_live_text(h, "工具栏"));
                    assert!(has_live_text(h, "请选择"));
                    assert!(has_live_text(h, "暂无数据"));
                    assert!(has_live_text(h, "跳至"));
                }
            }

            // Open modal -> check localized OK/Cancel -> close via OK -> no sticky focus
            h.click_key("density-btn");
            h.pump_until_idle(1.0 / 60.0, 30);
            assert!(has_live_key(h, "mx-modal/ok"));
            match variant.locale {
                MatrixLocale::EnUs => {
                    assert!(has_live_text(h, "OK"));
                    assert!(has_live_text(h, "Cancel"));
                }
                MatrixLocale::ZhCn => {
                    // Button autoInsertSpace inserts space in 2-Han-char labels ("确 定", "取 消").
                    assert!(has_live_text(h, "确 定"));
                    assert!(has_live_text(h, "取 消"));
                }
            }
            h.click_key("mx-modal/ok");
            h.pump_until_idle(1.0 / 60.0, 30);
            assert!(!has_live_key(h, "mx-modal/ok"));
            h.assert_no_sticky_mouse_focus();

            // Capture baseline after steady layout commits, then mount -> interact -> unmount -> GC.
            h.pump_rendered_frames(2, 1.0 / 60.0);
            let gc_baseline = h.store().active_entry_count();
            h.state_mut().mount_dynamic = true;
            h.pump_rendered_frames(2, 1.0 / 60.0);
            match variant.locale {
                MatrixLocale::EnUs => assert!(has_live_label(h, "mx-dyn-typo-copy", "Copy")),
                MatrixLocale::ZhCn => assert!(has_live_label(h, "mx-dyn-typo-copy", "复制")),
            }

            h.click_key("mx-dyn-typo-copy");
            h.click_key("mx-dyn-pc-btn");
            assert!(h.store().active_entry_count() > gc_baseline);
            h.state_mut().mount_dynamic = false;
            h.pump_grace_epochs(1.0 / 60.0);
            h.assert_store_gc_clean(gc_baseline);
        },
    );

    assert_eq!(report.variants.len(), 8);
}

#[test]
fn table_cell_nested_select_popup_and_display_i18n_switching() {
    #[derive(Clone)]
    struct RowItem {
        id: &'static str,
        name: &'static str,
        role: String,
    }

    #[derive(Clone)]
    struct TableAppState {
        rows: Vec<RowItem>,
        show_tour: bool,
    }

    let mut h = RuneTestHarness::new(
        TableAppState {
            rows: vec![
                RowItem {
                    id: "u1",
                    name: "Alice",
                    role: "admin".into(),
                },
                RowItem {
                    id: "u2",
                    name: "Bob",
                    role: "viewer".into(),
                },
            ],
            show_tour: false,
        },
        |s, cx| {
            let role_opts = vec![
                SelectOption::new("admin", "Admin"),
                SelectOption::new("editor", "Editor"),
                SelectOption::new("viewer", "Viewer"),
            ];
            let tbl = Table::new(
                "users-tbl",
                vec![
                    TableColumn::text("name", "Name", ColumnWidth::Fixed(140.0), |r: &RowItem| {
                        r.name.into()
                    }),
                    TableColumn::custom(
                        "role",
                        "Role",
                        ColumnWidth::Fixed(180.0),
                        move |r: &RowItem, idx, cell_cx| {
                            Select::new(format!("cell-sel-{}", r.id), role_opts.clone())
                                .width(150.0)
                                .value(Some(r.role.as_str()))
                                .on_choose(move |st: &mut TableAppState, v, _| {
                                    st.rows[idx].role = v.to_owned();
                                })
                                .build(cell_cx)
                        },
                    ),
                ],
                &s.rows,
                |r| r.id.into(),
            )
            .build(cx);

            let empty = Empty::new().key("disp-empty").build(cx);
            let cal = Calendar::new("disp-cal", CalendarDate::new(2026, 12, 12))
                .fullscreen(false)
                .build(cx);
            let qr = QrCode::new("disp-qr", "https://ant.design")
                .status(QrStatus::Expired)
                .build(cx);
            let img = AntImage::new("disp-img", "Banner").size(100.0, 60.0).build(cx);
            let tour = Tour::new(
                "disp-tour",
                s.show_tour,
                1,
                vec![
                    TourStep::new("One", "First"),
                    TourStep::new("Two", "Second"),
                ],
            )
            .build(cx);

            col()
                .key("disp-root")
                .w_full()
                .padding(16.0)
                .gap(12.0)
                .child(tbl)
                .child(row().gap(12.0).child(empty).child(cal).child(qr).child(img))
                .child(tour)
        },
        (1200.0, 860.0),
    );

    h.assert_no_duplicate_keys();

    // Click nested Select inside row 0 cell -> opens popup at overlay root -> select "Editor"
    h.click_key("cell-sel-u1/trigger");
    h.pump_until_idle(1.0 / 60.0, 20);
    assert!(
        has_live_key(&h, "cell-sel-u1/popup"),
        "nested Select inside TableColumn::custom must emit popup via &UiCtx"
    );
    h.click_key("cell-sel-u1/opt-1");
    h.pump_until_idle(1.0 / 60.0, 20);
    assert!(!has_live_key(&h, "cell-sel-u1/popup"));
    assert_eq!(h.state().rows[0].role, "editor");
    h.assert_no_sticky_mouse_focus();

    // Open Tour after interactive Table click checks so its mask doesn't intercept table clicks.
    h.state_mut().show_tour = true;
    h.pump_rendered_frames(1, 1.0 / 60.0);
    h.pump_until_idle(1.0 / 60.0, 20);

    // en-US checks across Empty, Calendar, QRCode, Image, Tour
    let en = AntLocale::en_us();
    assert!(has_live_text(&h, &en.empty.description));
    assert!(has_live_text(&h, &en.calendar.today));
    assert!(has_live_text(&h, &en.qrcode.expired));
    assert!(has_live_text(&h, &en.qrcode.refresh));
    assert!(has_live_label(&h, "disp-img/thumb", "Preview Banner"));
    assert!(has_live_text(&h, &en.tour.previous));
    assert!(has_live_text(&h, &en.tour.finish));

    // Switch to zh-CN dynamically -> all display widgets update lazily
    h.set_locale(AntLocale::zh_cn());
    let zh = AntLocale::zh_cn();
    assert!(has_live_text(&h, &zh.empty.description));
    assert!(has_live_text(&h, &zh.calendar.today));
    assert!(has_live_text(&h, &zh.qrcode.expired));
    assert!(has_live_text(&h, &zh.qrcode.refresh));
    assert!(has_live_label(&h, "disp-img/thumb", "预览 Banner"));
    assert!(has_live_text(&h, &zh.tour.previous));
    assert!(has_live_text(&h, &zh.tour.finish));
}

#[test]
fn general_parts_icon_source_slot_and_motion_zero_fps_idle() {
    #[derive(Clone, Default)]
    struct GenState {
        tab: String,
    }

    let mut h = RuneTestHarness::new(
        GenState { tab: "a".into() },
        |s, cx| {
            let dyn_icon: IconSource = Arc::new(Icon {
                name: "dyn-star",
                view: 16.0,
                body: r#"<circle cx="8" cy="8" r="5" fill="currentColor"/>"#,
            })
            .into();
            let custom_icon = IconSource::custom(|ctx, sz, c| {
                el().key("custom-ic-node")
                    .w(sz)
                    .h(sz)
                    .radius(sz * 0.5)
                    .fill(if ctx.theme().dark { Color::WHITE } else { c })
            });

            let btn_mods = PartModifiers::new()
                .map_root(|e, t| e.fill(t.info.bg))
                .map_part(ButtonPart::Icon, |e, _| e.key("btn-part-ic"))
                .map_part(ButtonPart::Label, |e, _| e.key("btn-part-lbl"));

            let btn = Button::new("PartBtn")
                .key("part-btn")
                .icon(dyn_icon)
                .parts(btn_mods)
                .build(cx);

            let slot_text: Slot = "PlainSlot".into();
            let slot_custom = Slot::render(|ctx| {
                row()
                    .key("slot-custom-row")
                    .gap(4.0)
                    .child(text("Rich").color(ctx.theme().primary.base))
            })
            .with_search_text("Rich");
            assert_eq!(slot_text.search_text(), Some("PlainSlot"));
            assert_eq!(slot_custom.search_text(), Some("Rich"));

            let seg = Segmented::new(
                "idle-seg",
                vec![
                    SegmentedOption::new("a", "Short"),
                    SegmentedOption::new("b", "Much Longer Option"),
                ],
                &s.tab,
            )
            .on_change(|st: &mut GenState, v, _| st.tab = v.to_owned())
            .build(cx);

            col()
                .key("gen-root")
                .padding(16.0)
                .gap(12.0)
                .child(btn)
                .child(AntIcon::new(custom_icon).size(18.0).build(cx))
                .child(slot_text.render_el(cx))
                .child(slot_custom.render_el(cx))
                .child(seg)
        },
        (720.0, 400.0),
    );

    assert!(h.find("part-btn").is_some());
    assert!(h.find("btn-part-ic").is_some());
    assert!(h.find("btn-part-lbl").is_some());
    assert!(h.find("custom-ic-node").is_some());
    assert!(h.find("slot-custom-row").is_some());

    // Motion & reduced motion curve + 0-FPS idle verification via RuneTestHarness
    h.assert_motion_and_reduced_motion(
        MotionCurveSpec::new("idle-seg/thumb", 1.0 / 60.0, 0.35),
        |harness| {
            harness.update_state(|st, tx| {
                st.tab = "a".into();
                tx.settle();
            });
            harness.pump_rendered_frames(1, 1.0 / 60.0);
        },
        |harness| {
            harness.update_state(|st, tx| {
                st.tab = "b".into();
                tx.animated();
            });
        },
    );
}

#[test]
fn data_entry_field_chrome_input_part_host_upload_and_zh_cn_i18n() {
    #[derive(Clone)]
    struct EntryI18nState {
        edit: TextEdit,
        transfer: TransferState,
        show_popups: bool,
    }

    let mut h = RuneTestHarness::with_config(
        EntryI18nState {
            edit: TextEdit::new("abc"),
            transfer: TransferState::default(),
            show_popups: false,
        },
        |s, cx| {
            let input_mods = PartModifiers::new()
                .map_part(InputPart::Root, |e, _| e.key("in-mod-root"))
                .map_part(InputPart::Prefix, |e, _| e.key("in-mod-pre"))
                .map_part(InputPart::Suffix, |e, _| e.key("in-mod-suf"))
                .map_part(InputPart::Count, |e, _| e.key("in-mod-cnt"));

            let inp_out = Input::new("fc-out", &s.edit)
                .width(180.0)
                .prefix_icon(&icons::USER)
                .suffix_icon(&icons::INFO_CIRCLE)
                .allow_clear(true)
                .show_count(true)
                .parts(input_mods)
                .on_edit(|st: &mut EntryI18nState| &mut st.edit)
                .build(cx);
            let inp_fill = Input::new("fc-fill", &s.edit)
                .width(180.0)
                .variant(Variant::Filled)
                .on_edit(|st: &mut EntryI18nState| &mut st.edit)
                .build(cx);
            let inp_under = Input::new("fc-under", &s.edit)
                .width(180.0)
                .variant(Variant::Underlined)
                .on_edit(|st: &mut EntryI18nState| &mut st.edit)
                .build(cx);
            let inp_none = Input::new("fc-none", &s.edit)
                .width(180.0)
                .variant(Variant::Borderless)
                .on_edit(|st: &mut EntryI18nState| &mut st.edit)
                .build(cx);

            let sel = Select::new("de-sel", Vec::new()).open(s.show_popups).build(cx);
            let cas = Cascader::new("de-cas", Vec::new(), Vec::new()).build(cx);
            let ts = TreeSelect::new("de-ts", Vec::new()).build(cx);
            let dp = DatePicker::new("de-dp", None, CalendarDate::new(2026, 12, 1))
                .today(CalendarDate::new(2026, 12, 12))
                .open(s.show_popups)
                .build(cx);
            let rp = RangePicker::new("de-rp", None, None, CalendarDate::new(2026, 12, 1))
                .build(cx);
            let tp = TimePicker::new("de-tp", None).open(s.show_popups).build(cx);
            let tr = Transfer::new(
                "de-tr",
                vec![
                    TransferItem::new("1", "Item 1"),
                    TransferItem::new("2", "Item 2"),
                ],
            )
            .show_search(true)
            .build(&s.transfer, cx);
            let up = Upload::new("de-up", Vec::new()).build(cx);
            let fi_req = FormItem::new("de-fi-req", text("v"))
                .label("用户名")
                .required(true)
                .required_error(true)
                .build(cx);
            let fi_opt = FormItem::new("de-fi-opt", text("v"))
                .label("简介")
                .required_mark(RequiredMark::Optional)
                .build(cx);

            col()
                .key("de-root")
                .w(900.0)
                .padding(16.0)
                .gap(8.0)
                .child(row().gap(8.0).child(inp_out).child(inp_fill).child(inp_under).child(inp_none))
                .child(row().gap(8.0).child(sel).child(cas).child(ts))
                .child(row().gap(8.0).child(dp).child(rp).child(tp))
                .child(tr)
                .child(up)
                .child(fi_req)
                .child(fi_opt)
        },
        (1100.0, 960.0),
        ThemeConfig::default(),
        AntLocale::zh_cn(),
    );

    assert!(h.find("in-mod-root").is_some());
    assert!(h.find("in-mod-pre").is_some());
    assert!(h.find("in-mod-suf").is_some());
    assert!(h.find("in-mod-cnt").is_some());

    // 4-variant FieldChrome focus transition check on Filled input
    let fill_idle = h
        .elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some("fc-fill/box"))
        .expect("fc-fill/box")
        .fill;
    h.click_key("fc-fill");
    h.pump_until_idle(1.0 / 60.0, 20);
    let fill_focused = h
        .elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some("fc-fill/box"))
        .expect("fc-fill/box")
        .fill;
    assert_ne!(fill_idle, fill_focused, "Filled FieldChrome must flip fill on focus");
    h.click_key("fc-out");
    h.pump_until_idle(1.0 / 60.0, 20);
    let fill_restored = h
        .elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some("fc-fill/box"))
        .expect("fc-fill/box")
        .fill;
    assert_eq!(fill_restored, fill_idle, "Filled FieldChrome must restore on blur");

    // Mock HeadlessHost Upload file selection via cx.host().pick_files(...)
    h.host().push_files(["/workspace/report.pdf", "/workspace/logo.png"]);
    h.click_key("de-up/btn");
    assert_eq!(h.host().dialog_requests().len(), 1);
    assert!(has_any_text_containing(&h, "report.pdf"));
    assert!(has_any_text_containing(&h, "logo.png"));

    // Open picker popups after FieldChrome + Upload click checks so scrims don't intercept clicks.
    h.state_mut().show_popups = true;
    h.pump_rendered_frames(1, 1.0 / 60.0);
    h.pump_until_idle(1.0 / 60.0, 20);

    // zh-CN copy across Select / Cascader / TreeSelect / DatePicker / RangePicker / TimePicker / Transfer / Upload / Form
    let zh = AntLocale::zh_cn();
    assert!(has_live_text(&h, &zh.select.placeholder));
    assert!(has_live_text(&h, &zh.select.not_found));
    assert!(has_live_text(&h, &zh.date_picker.placeholder));
    assert!(has_live_text(&h, &zh.date_picker.today));
    assert!(has_live_text(&h, &zh.date_picker.range_placeholder_start));
    assert!(has_live_text(&h, &zh.date_picker.range_placeholder_end));
    assert!(has_live_text(&h, &zh.time_picker.placeholder));
    assert!(has_live_text(&h, &zh.time_picker.now));
    assert!(has_live_text(&h, &zh.upload.click_to_upload));
    assert!(has_any_text_containing(&h, &zh.transfer.items_unit));
    assert!(has_any_text_containing(&h, "请输入用户名"));
    assert!(has_any_text_containing(&h, &zh.form.optional));

    // Switch back to en-US and verify lazy update
    h.set_locale(AntLocale::en_us());
    let en = AntLocale::en_us();
    assert!(has_live_text(&h, &en.select.placeholder));
    assert!(has_live_text(&h, &en.date_picker.placeholder));
    assert!(has_live_text(&h, &en.date_picker.today));
    assert!(has_live_text(&h, &en.date_picker.range_placeholder_start));
    assert!(has_live_text(&h, &en.time_picker.placeholder));
    assert!(has_live_text(&h, &en.upload.click_to_upload));
    assert!(has_any_text_containing(&h, "Please enter 用户名"));

    // Matrix sanity smoke via `run_matrix`
    let smoke = run_matrix(
        (640.0, 360.0),
        || (),
        |_, cx| {
            Button::new("OK")
                .key("ok-btn")
                .primary()
                .build(cx)
        },
        |harness, _| {
            harness.click_key("ok-btn");
            harness.assert_no_sticky_mouse_focus();
        },
    );
    assert_eq!(smoke.variants.len(), 8);
}

#[test]
fn layout_feedback_and_navigation_store_isolation_and_i18n() {
    #[derive(Clone, Default)]
    struct LfState {
        show_overlays: bool,
    }

    let make_feedback_harness = |locale: AntLocale| {
        RuneTestHarness::with_config(
            LfState::default(),
            |s, cx| {
                col()
                    .key("lf-root")
                    .padding(16.0)
                    .gap(12.0)
                    .child(Alert::new("Notice").key("lf-alert").closable(true).build(cx))
                    .child(
                        Popconfirm::uncontrolled(
                            "lf-pc",
                            "Proceed?",
                            Button::new("Run").key("lf-pc-btn").build(cx),
                        )
                        .build(cx),
                    )
                    .child(
                        Splitter::new("lf-split", text("A"), text("B"))
                            .collapsible(true)
                            .build(cx),
                    )
                    .child(
                        Drawer::new("lf-drw", s.show_overlays, "Panel", text("Body"))
                            .on_close(|_: &mut LfState, _| {})
                            .build(cx),
                    )
                    .child(
                        Modal::new("lf-mdl", s.show_overlays, "Dialog", text("Body"))
                            .on_ok(|_: &mut LfState, _| {})
                            .on_cancel(|_: &mut LfState, _| {})
                            .build(cx),
                    )
                    .child(
                        Pagination::new("lf-pg", 1, 100)
                            .show_total_range(true)
                            .build(cx),
                    )
            },
            (960.0, 720.0),
            ThemeConfig::default(),
            locale,
        )
    };

    let mut h1 = make_feedback_harness(AntLocale::en_us());
    let mut h2 = make_feedback_harness(AntLocale::zh_cn());

    // Mutate Alert/Popconfirm/Splitter state in h1 while scrims are closed; h2 remains isolated
    h1.click_key("lf-alert-close");
    h1.click_key("lf-pc-btn");
    assert!(has_live_key(&h1, "lf-pc/card"));
    assert!(!has_live_key(&h2, "lf-pc/card"));
    assert!(has_live_key(&h2, "lf-alert"));

    // Open Drawer & Modal to verify localized en-US vs zh-CN labels
    h1.state_mut().show_overlays = true;
    h1.pump_rendered_frames(1, 1.0 / 60.0);
    h2.state_mut().show_overlays = true;
    h2.pump_rendered_frames(1, 1.0 / 60.0);

    // Verify Modal/Drawer/Popconfirm/Pagination en-US vs zh-CN labels
    assert!(has_live_label(&h1, "lf-mdl/close", "Close"));
    assert!(has_live_label(&h1, "lf-drw/close", "Close"));
    assert!(has_live_text(&h1, "OK"));
    assert!(has_live_text(&h1, "Cancel"));
    assert!(has_live_text(&h1, "1-10 of 100 items"));

    assert!(has_live_label(&h2, "lf-mdl/close", "关闭"));
    assert!(has_live_label(&h2, "lf-drw/close", "关闭"));
    assert!(has_live_text(&h2, "确 定"));
    assert!(has_live_text(&h2, "取 消"));
    assert!(has_live_text(&h2, "第 1-10 条 / 共 100 条"));

    // Standalone UiCtx with NoopHost sanity
    let cx = UiCtx::new(
        AntTheme::light(),
        AntLocale::en_us(),
        WidgetStore::new(),
        Rc::new(antd_rune::NoopHost),
    );
    assert!(cx.host().read_clipboard_text().is_none());
}
