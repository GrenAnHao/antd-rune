//! Headless `Runtime` visual & geometry tests for `RangePicker` range bands,
//! out-of-view trailing cells, hover preview text, and flipped arrow placement.

#![forbid(unsafe_code)]

use std::rc::Rc;

use antd_rune::prelude::*;
use rune::{Color, Cx, El, Env, Runtime, col};

fn rect_of<S: 'static>(rt: &Runtime<S>, key: &str) -> [f32; 4] {
    rt.elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some(key))
        .unwrap_or_else(|| panic!("expected key `{key}`"))
        .rect
}

fn fill_of<S: 'static>(rt: &Runtime<S>, key: &str) -> Color {
    rt.elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some(key))
        .unwrap_or_else(|| panic!("expected key `{key}`"))
        .fill
}

fn all_text<S: 'static>(rt: &Runtime<S>) -> String {
    rt.elements().into_iter().filter_map(|e| e.text).collect::<Vec<_>>().join(" | ")
}

fn click_key<S: 'static>(rt: &mut Runtime<S>, key: &str) {
    let (x, y) = rt.find(key).unwrap_or_else(|| panic!("expected clickable key `{key}`"));
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    rt.frame(0.016);
}

fn hover_key<S: 'static>(rt: &mut Runtime<S>, key: &str) {
    let r = rect_of(rt, key);
    rt.pointer_move(r[0] + r[2] * 0.5, r[1] + r[3] * 0.5);
    rt.frame(0.75);
}

#[test]
fn range_picker_show_time_hover_bands_out_of_view_and_preview() {
    let theme = ConfigProvider::new().resolve();

    struct Empty {
        store: WidgetStore,
    }
    fn view(s: &Empty, cx: &mut Cx<Empty>) -> El {
        let theme = ConfigProvider::new().resolve();
        configure_cx(cx, &theme);
        let ui_cx = UiCtx::new(
            theme,
            AntLocale::en_us(),
            s.store.clone(),
            Rc::new(antd_rune::HeadlessHost::new()),
        );
        let body = col().w(560.0).padding(24.0).child(
            RangePicker::new("rp-vis", None, None, CalendarDate::new(2026, 12, 1))
                .show_time(true)
                .build(&ui_cx),
        );
        AntApp::new(body).build(&ui_cx)
    }

    let mut rt = Runtime::new(Empty { store: WidgetStore::new() }, view, (960.0, 720.0), Env::new(true, 1.0));
    rt.frame(0.0);

    // 1. Before clicking OK on Start, hovering another cell must not draw any range band.
    click_key(&mut rt, "rp-vis/start");
    rt.frame(0.25);
    click_key(&mut rt, "rp-vis-l/d-7");
    hover_key(&mut rt, "rp-vis-l/d-next-8");
    for d in 8..=31 {
        assert_eq!(fill_of(&rt, &format!("rp-vis-l/d-{d}/band")), Color::TRANSPARENT);
    }
    for d in 1..=7 {
        assert_eq!(fill_of(&rt, &format!("rp-vis-l/d-next-{d}/band")), Color::TRANSPARENT);
        assert_eq!(fill_of(&rt, &format!("rp-vis-l/d-next-{d}/badge")), Color::TRANSPARENT);
    }

    // 2. Click OK -> End becomes active; hovering in-view d-24 draws seamless band 7..=24 + preview text.
    click_key(&mut rt, "rp-vis/ok");
    rt.frame(0.35);
    hover_key(&mut rt, "rp-vis-l/d-24");

    assert_eq!(fill_of(&rt, "rp-vis-l/d-7/badge"), theme.primary.base);
    assert_eq!(fill_of(&rt, "rp-vis-l/d-7/band"), theme.primary.bg);
    let b7 = rect_of(&rt, "rp-vis-l/d-7/band");
    let b8 = rect_of(&rt, "rp-vis-l/d-8/band");
    assert!((b7[0] + b7[2] - b8[0]).abs() <= 0.1, "gap between d-7 and d-8: {b7:?} vs {b8:?}");

    for d in 8..=23 {
        let br = rect_of(&rt, &format!("rp-vis-l/d-{d}/band"));
        assert_eq!(fill_of(&rt, &format!("rp-vis-l/d-{d}/band")), theme.primary.bg);
        assert!((br[2] - 36.0).abs() <= 0.1, "d-{d} band width must be 36.0: {br:?}");
        assert_eq!(fill_of(&rt, &format!("rp-vis-l/d-{d}/badge")), Color::TRANSPARENT);
    }

    assert_eq!(fill_of(&rt, "rp-vis-l/d-24/badge"), theme.primary.base);
    assert_eq!(fill_of(&rt, "rp-vis-l/d-24/band"), theme.primary.bg);
    let b23 = rect_of(&rt, "rp-vis-l/d-23/band");
    let b24 = rect_of(&rt, "rp-vis-l/d-24/band");
    assert!((b23[0] + b23[2] - b24[0]).abs() <= 0.1, "gap between d-23 and d-24: {b23:?} vs {b24:?}");
    assert!(all_text(&rt).contains("2026-12-24"), "End input must preview hovered date");

    // Moving straight to d-25 updates endpoint without stale-leave clearing.
    hover_key(&mut rt, "rp-vis-l/d-25");
    assert_eq!(fill_of(&rt, "rp-vis-l/d-24/badge"), Color::TRANSPARENT);
    assert_eq!(fill_of(&rt, "rp-vis-l/d-24/band"), theme.primary.bg);
    assert_eq!(fill_of(&rt, "rp-vis-l/d-25/badge"), theme.primary.base);
    assert!(all_text(&rt).contains("2026-12-25"));

    // Hovering earlier date d-3 reverses endpoints seamlessly (3..=7).
    hover_key(&mut rt, "rp-vis-l/d-3");
    assert_eq!(fill_of(&rt, "rp-vis-l/d-3/badge"), theme.primary.base);
    assert_eq!(fill_of(&rt, "rp-vis-l/d-7/badge"), theme.primary.base);
    let b3 = rect_of(&rt, "rp-vis-l/d-3/band");
    let b4 = rect_of(&rt, "rp-vis-l/d-4/band");
    let b6 = rect_of(&rt, "rp-vis-l/d-6/band");
    let b7_rev = rect_of(&rt, "rp-vis-l/d-7/band");
    assert!((b3[0] + b3[2] - b4[0]).abs() <= 0.1);
    assert!((b6[0] + b6[2] - b7_rev[0]).abs() <= 0.1);

    // 3. Hovering trailing out-of-view d-next-8 keeps ALL trailing !in_view cells transparent.
    hover_key(&mut rt, "rp-vis-l/d-next-8");
    let b7_tr = rect_of(&rt, "rp-vis-l/d-7/band");
    let b8_tr = rect_of(&rt, "rp-vis-l/d-8/band");
    assert!((b7_tr[0] + b7_tr[2] - b8_tr[0]).abs() <= 0.1);
    for d in 8..=31 {
        assert_eq!(fill_of(&rt, &format!("rp-vis-l/d-{d}/band")), theme.primary.bg);
    }
    for d in 1..=7 {
        assert_eq!(fill_of(&rt, &format!("rp-vis-l/d-next-{d}/band")), Color::TRANSPARENT);
        assert_eq!(fill_of(&rt, &format!("rp-vis-l/d-next-{d}/badge")), Color::TRANSPARENT);
    }
    assert_eq!(fill_of(&rt, "rp-vis-l/d-next-8/band"), Color::TRANSPARENT);
    assert_ne!(fill_of(&rt, "rp-vis-l/d-next-8/badge"), theme.primary.base);
}

#[test]
fn dual_month_out_of_view_isolation_and_bottom_viewport_arrow_flip() {
    let theme = ConfigProvider::new().resolve();

    struct Empty {
        store: WidgetStore,
    }
    fn view(s: &Empty, cx: &mut Cx<Empty>) -> El {
        let theme = ConfigProvider::new().resolve();
        configure_cx(cx, &theme);
        let ui_cx = UiCtx::new(
            theme,
            AntLocale::en_us(),
            s.store.clone(),
            Rc::new(antd_rune::HeadlessHost::new()),
        );
        let v = CalendarDate::new(2026, 12, 1);
        let body = col()
            .w(680.0)
            .padding(24.0)
            .child(RangePicker::new("rp-dual", None, None, v).build(&ui_cx))
            .child(col().pt(560.0).child(
                RangePicker::new("rp-bot", None, None, v)
                    .placement(Placement::BottomLeft)
                    .build(&ui_cx),
            ));
        AntApp::new(body).build(&ui_cx)
    }

    let mut rt = Runtime::new(Empty { store: WidgetStore::new() }, view, (960.0, 720.0), Env::new(true, 1.0));
    rt.frame(0.0);

    // 1. Dec 31 selected on left panel must NOT highlight prev-Dec 31 on right panel.
    click_key(&mut rt, "rp-dual/start");
    rt.frame(0.25);
    click_key(&mut rt, "rp-dual-l/d-31");
    rt.frame(0.75);
    assert_eq!(fill_of(&rt, "rp-dual-l/d-31/badge"), theme.primary.base);
    assert_eq!(fill_of(&rt, "rp-dual-r/d-prev-31/badge"), Color::TRANSPARENT);
    assert_eq!(fill_of(&rt, "rp-dual-r/d-prev-31/band"), Color::TRANSPARENT);
    rt.key(rune::KeyEvent::from(rune::Key::Escape));
    rt.frame(0.25);

    // 2. Opening a BottomLeft RangePicker near bottom of 720px viewport flips popup above trigger
    //    and flips range-arrow onto the bottom edge facing the trigger.
    click_key(&mut rt, "rp-bot/start");
    rt.frame(0.30);
    let tr = rect_of(&rt, "rp-bot/trigger");
    let pop = rect_of(&rt, "rp-bot/popup");
    let arr = rect_of(&rt, "rp-bot/range-arrow");
    assert!(pop[1] + pop[3] <= tr[1] + 2.0, "popup must flip above trigger: pop={pop:?}, tr={tr:?}");
    let arr_cy = arr[1] + arr[3] * 0.5;
    let dist_top = (arr_cy - pop[1]).abs();
    let dist_bot = (arr_cy - (pop[1] + pop[3])).abs();
    assert!(dist_bot < dist_top, "flipped arrow must sit on bottom edge of popup: arr={arr:?}, pop={pop:?}");
}
