//! Unit tests for `data_entry/` Wave 3B foundation migrations:
//! `InputPart` modifiers, `IconSource`, `WidgetStore` scope isolation & unmount GC,
//! lazy `AntLocale` resolution + explicit override precedence, and `Upload` + `DesktopHost`.

use std::rc::Rc;
use std::sync::Arc;

use rune::{Cx, El, Env, Icon, Runtime, TextEdit, col, row, text};

use super::*;
use antd_primitives::app_root::{AntApp, configure_cx};
use crate::context::UiCtx;
use crate::host::{DesktopHost, HeadlessHost};
use crate::icons;
use crate::locale::AntLocale;
use crate::primitives::{IconSource, PartModifiers};
use crate::store::{DEFAULT_GRACE_EPOCHS, WidgetStore};
use crate::theme::AntTheme;
use crate::types::{Variant, hex};

fn find_el<S: 'static>(rt: &Runtime<S>, key: &str) -> Option<rune::ElementInfo> {
    rt.elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some(key))
}

fn a11y_text<S: 'static>(rt: &Runtime<S>) -> String {
    rt.accessibility_json().to_string()
}

#[test]
fn input_supports_part_modifiers_icon_source_and_variants() {
    #[derive(Clone)]
    struct InState {
        store: WidgetStore,
        edit: TextEdit,
    }

    fn view(s: &InState, cx: &mut Cx<InState>) -> El {
        let theme = AntTheme::light();
        configure_cx(cx, &theme);
        let ui_cx = UiCtx::new(
            theme,
            AntLocale::en_us(),
            s.store.clone(),
            Rc::new(HeadlessHost::new()),
        );
        let custom_svg: IconSource = Arc::new(Icon {
            name: "in-badge",
            view: 16.0,
            body: r#"<circle cx="8" cy="8" r="5" fill="currentColor"/>"#,
        })
        .into();

        let mods = PartModifiers::new()
            .map_root(|e, t| e.fill(t.primary.bg))
            .map_part(InputPart::Root, |e, _| e.key("in-part-root"))
            .map_part(InputPart::Frame, |e, _| e.label("Custom Frame"))
            .map_part(InputPart::Prefix, |e, _| e.key("in-part-prefix"))
            .map_part(InputPart::Suffix, |e, _| e.key("in-part-suffix"))
            .map_part(InputPart::ClearButton, |e, _| e.label("Custom Clear"))
            .map_part(InputPart::Count, |e, _| e.key("in-part-count"));

        let page = col()
            .w(360.0)
            .padding(16.0)
            .gap(8.0)
            .child(
                Input::new("p-in", &s.edit)
                    .prefix_icon(&icons::SEARCH)
                    .suffix_icon(custom_svg)
                    .allow_clear(true)
                    .show_count(true)
                    .max_length(20)
                    .parts(mods)
                    .on_edit(|st: &mut InState| &mut st.edit)
                    .build(&ui_cx),
            )
            .child(
                Input::new("p-filled", &s.edit)
                    .variant(Variant::Filled)
                    .build(&ui_cx),
            )
            .child(
                Input::new("p-under", &s.edit)
                    .variant(Variant::Underlined)
                    .build(&ui_cx),
            )
            .child(
                Input::new("p-borderless", &s.edit)
                    .variant(Variant::Borderless)
                    .build(&ui_cx),
            );

        AntApp::new(page).build(&ui_cx)
    }

    let app = rune::App::new(rune::AppSpec::new(
        "input-parts",
        (420.0, 320.0),
        || InState {
            store: WidgetStore::new(),
            edit: TextEdit::new("hello"),
        },
        view,
    ));
    let mut rt = app.headless_runtime((420.0, 320.0), Env::new(false, 1.0));
    rt.frame(0.0);
    assert!(rt.duplicate_keys().is_empty());
    assert!(find_el(&rt, "in-part-root").is_some());
    assert!(find_el(&rt, "in-part-prefix").is_some());
    assert!(find_el(&rt, "in-part-suffix").is_some());
    assert!(find_el(&rt, "in-part-count").is_some());

    let a11y = a11y_text(&rt);
    assert!(a11y.contains("Custom Frame"));
    assert!(a11y.contains("Custom Clear"));

    rt.click("p-in/clear");
    rt.frame(0.016);
    assert!(rt.state.edit.text.is_empty());
}

#[test]
fn upload_uses_desktop_host_pick_files_and_tracks_store_uniquely() {
    struct UpState {
        store: WidgetStore,
        host: HeadlessHost,
    }

    fn view(s: &UpState, cx: &mut Cx<UpState>) -> El {
        let theme = AntTheme::light();
        configure_cx(cx, &theme);
        let host_rc: Rc<dyn DesktopHost> = Rc::new(s.host.clone());
        let ui_cx = UiCtx::new(theme, AntLocale::en_us(), s.store.clone(), host_rc);

        let page = col()
            .w(420.0)
            .padding(16.0)
            .gap(12.0)
            .child(Upload::new("up-multi", Vec::new()).build(&ui_cx))
            .child(Upload::new("up-single", Vec::new()).max_count(1).build(&ui_cx));

        AntApp::new(page).build(&ui_cx)
    }

    let host = HeadlessHost::new();
    host.push_files(["/docs/spec.pdf", "/assets/logo.png"]);
    host.push_files(["/docs/notes.md"]);
    host.push_files(["/tmp/first.png", "/tmp/second.png"]);

    let host_ref = host.clone();
    let mut rt = Runtime::new(
        UpState {
            store: WidgetStore::new(),
            host: host_ref,
        },
        view,
        (480.0, 420.0),
        Env::new(false, 1.0),
    );
    rt.frame(0.0);

    rt.click("up-multi/btn");
    rt.frame(0.016);
    let reqs = host.dialog_requests();
    assert_eq!(reqs.len(), 1);
    assert!(reqs[0].multiple);

    let a11y = a11y_text(&rt);
    assert!(a11y.contains("spec.pdf"));
    assert!(a11y.contains("logo.png"));

    rt.click("up-multi/del-u-1");
    rt.frame(0.016);
    let a11y = a11y_text(&rt);
    assert!(!a11y.contains("spec.pdf"));
    assert!(a11y.contains("logo.png"));

    rt.click("up-multi/btn");
    rt.frame(0.016);
    assert!(rt.duplicate_keys().is_empty());
    let a11y = a11y_text(&rt);
    assert!(a11y.contains("notes.md"));
    assert!(a11y.contains("logo.png"));

    rt.click("up-single/btn");
    rt.frame(0.016);
    let reqs = host.dialog_requests();
    assert_eq!(reqs.len(), 3);
    assert!(!reqs[2].multiple);
    let a11y = a11y_text(&rt);
    assert!(a11y.contains("first.png"));
    assert!(!a11y.contains("second.png"));
}

#[test]
fn lazy_locale_resolves_zh_cn_scoped_en_us_and_explicit_overrides() {
    struct I18nState {
        store: WidgetStore,
        tr_state: TransferState,
    }

    fn view(s: &I18nState, cx: &mut Cx<I18nState>) -> El {
        let theme = AntTheme::light();
        configure_cx(cx, &theme);
        let zh_cx = UiCtx::new(
            theme,
            AntLocale::zh_cn(),
            s.store.clone(),
            Rc::new(HeadlessHost::new()),
        );
        let en_cx = zh_cx.with_locale(AntLocale::en_us()).with_scope("en-sub");

        let page = col()
            .w(960.0)
            .padding(16.0)
            .gap(12.0)
            .child(
                row()
                    .gap(8.0)
                    .child(Select::new("sel-zh", Vec::new()).open(true).build(&zh_cx))
                    .child(
                        Select::new("sel-ovr", Vec::new())
                            .placeholder("Custom Pick")
                            .build(&zh_cx),
                    )
                    .child(Select::new("sel-en", Vec::new()).open(true).build(&en_cx))
                    .child(Cascader::new("cas-zh", Vec::new(), Vec::new()).build(&zh_cx)),
            )
            .child(
                row()
                    .gap(8.0)
                    .child(
                        DatePicker::new("dp-zh", None, CalendarDate::new(2026, 12, 1))
                            .today(CalendarDate::new(2026, 12, 12))
                            .open(true)
                            .build(&zh_cx),
                    )
                    .child(
                        DatePicker::new("dp-en", None, CalendarDate::new(2026, 12, 1))
                            .today(CalendarDate::new(2026, 12, 12))
                            .open(true)
                            .build(&en_cx),
                    )
                    .child(TimePicker::new("tp-zh", None).open(true).build(&zh_cx)),
            )
            .child(
                Transfer::new(
                    "tr-zh",
                    vec![
                        TransferItem::new("k1", "Alpha"),
                        TransferItem::new("k2", "Beta"),
                    ],
                )
                .show_search(true)
                .build(&s.tr_state, &zh_cx),
            )
            .child(Upload::new("up-zh", Vec::new()).build(&zh_cx))
            .child(
                Upload::new("up-zh-ovr", Vec::new())
                    .button_text("Drop Here")
                    .build(&zh_cx),
            )
            .child(
                FormItem::new("fi-req", text("field-1"))
                    .label("邮箱")
                    .required(true)
                    .required_error(true)
                    .build(&zh_cx),
            )
            .child(
                FormItem::new("fi-opt", text("field-2"))
                    .label("备注")
                    .required_mark(form::RequiredMark::Optional)
                    .build(&zh_cx),
            );

        AntApp::new(page).build(&zh_cx)
    }

    let app = rune::App::new(rune::AppSpec::new(
        "lazy-i18n",
        (1040.0, 960.0),
        || I18nState {
            store: WidgetStore::new(),
            tr_state: TransferState::default(),
        },
        view,
    ));
    let mut rt = app.headless_runtime((1040.0, 960.0), Env::new(false, 1.0));
    rt.frame(0.0);

    let a11y = a11y_text(&rt);
    assert!(a11y.contains("请选择"));
    assert!(a11y.contains("Custom Pick"));
    assert!(a11y.contains("Please select"));
    assert!(a11y.contains("请选择日期"));
    assert!(a11y.contains("今天"));
    assert!(a11y.contains("2026年"));
    assert!(a11y.contains("12月"));
    assert!(a11y.contains("Today"));
    assert!(a11y.contains("Select date"));
    assert!(a11y.contains("请选择时间"));
    assert!(a11y.contains("此刻"));
    assert!(a11y.contains("确定"));
    assert!(a11y.contains("2 项"));
    assert!(a11y.contains("请输入搜索内容"));
    assert!(a11y.contains("暂无数据"));
    assert!(a11y.contains("点击上传"));
    assert!(a11y.contains("Drop Here"));
    assert!(a11y.contains("请输入邮箱"));
    assert!(a11y.contains("（可选）"));
}

#[test]
fn widget_store_isolates_scopes_and_reclaims_unmounted_picker_state() {
    struct ScopeState {
        store: WidgetStore,
        mount_left: bool,
    }

    fn view(s: &ScopeState, cx: &mut Cx<ScopeState>) -> El {
        let theme = AntTheme::light();
        configure_cx(cx, &theme);
        let root_cx = UiCtx::new(
            theme,
            AntLocale::en_us(),
            s.store.clone(),
            Rc::new(HeadlessHost::new()),
        );
        let left_cx = root_cx.with_scope("left");
        let right_cx = root_cx.with_scope("right");

        let mut content = row().padding(16.0).gap(24.0);
        if s.mount_left {
            content = content.child(ColorPicker::new("cp-a", hex(0x1677FF)).build(&left_cx));
        }
        content = content.child(ColorPicker::new("cp-b", hex(0x52C41A)).build(&right_cx));
        AntApp::new(content).build(&root_cx)
    }

    let store = WidgetStore::new();
    let store_ref = store.clone();
    let mut rt = Runtime::new(
        ScopeState {
            store: store_ref,
            mount_left: true,
        },
        view,
        (600.0, 480.0),
        Env::new(false, 1.0),
    );
    rt.frame(0.0);

    rt.click("cp-a/trigger");
    rt.frame(0.016);
    assert!(find_el(&rt, "cp-a/popup").is_some());
    assert!(find_el(&rt, "cp-b/popup").is_none());
    assert!(store.active_entry_count() > 0);

    rt.update(|st, _| st.mount_left = false);
    for _ in 0..=DEFAULT_GRACE_EPOCHS + 1 {
        rt.invalidate();
        rt.frame(0.016);
    }
    assert_eq!(store.active_entry_count(), 0);
}
