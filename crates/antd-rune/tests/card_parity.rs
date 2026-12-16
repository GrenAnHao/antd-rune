//! Headless parity tests for `Card`, `CardGrid`, `CardTab` ink bar & keyboard roving,
//! `CardType::Inner`, loading `Skeleton`, and empty-body omission.
#![forbid(unsafe_code)]

use antd_rune::data_display::card::{Card, CardGrid, CardMeta, CardPart, CardTab, CardType};
use antd_rune::prelude::*;
use antd_rune::testing::RuneTestHarness;
use antd_rune::testing::assertions::{assert_no_duplicate_keys, assert_no_sticky_mouse_focus};
use antd_rune::testing::drivers::{click_key, key_center};
use rune::{Color, El, ElementInfo, Key, KeyEvent, Mods, Runtime, col, el, row, text};

fn find_el<S: 'static>(rt: &Runtime<S>, key: &str) -> ElementInfo {
    rt.elements()
        .into_iter()
        .find(|e| !e.exiting && e.key.as_deref() == Some(key))
        .unwrap_or_else(|| panic!("missing live element `{key}`"))
}

fn has_key<S: 'static>(rt: &Runtime<S>, key: &str) -> bool {
    rt.elements().into_iter().any(|e| !e.exiting && e.key.as_deref() == Some(key))
}

fn send_key<S: 'static>(rt: &mut Runtime<S>, key: Key) {
    let ev = KeyEvent { key, mods: Mods::default() };
    rt.key(ev.clone());
    let _ = rt.key_up(ev);
    let _ = rt.frame(1.0 / 60.0);
}

#[test]
fn card_hoverable_and_grid_elevation_alignment_and_idle() {
    let view = |_: &(), cx: &UiCtx| {
        let hov = Card::new()
            .key("c-hov")
            .hoverable(true)
            .title("Hoverable")
            .child(text("Body"))
            .build(cx);
        let grid = Card::new()
            .key("c-grid")
            .title("Grid")
            .body_padding(0.0)
            .grids((1..=7).map(|i| {
                let mut g = CardGrid::new(text(format!("C{i}"))).key(format!("cg-{i}"));
                if i == 2 { g = g.hoverable(false); }
                g
            }))
            .build(cx);
        col().w(480.0).padding(20.0).gap(16.0).child(hov).child(grid)
    };
    let mut h = RuneTestHarness::new((), view, (640.0, 560.0));
    h.pump_until_idle(1.0 / 60.0, 60);
    assert!(!h.runtime().animating());
    assert_no_duplicate_keys(h.runtime());

    let theme = h.theme();
    assert_eq!(find_el(h.runtime(), "c-hov").border_color, Some(theme.color_border_secondary));
    let (hx, hy) = key_center(h.runtime(), "c-hov");
    h.runtime_mut().pointer_move(hx, hy);
    let _ = h.step(0.016);
    assert_eq!(find_el(h.runtime(), "c-hov").border_color, Some(Color::TRANSPARENT));

    let g1 = find_el(h.runtime(), "cg-1");
    let g2 = find_el(h.runtime(), "cg-2");
    let g5 = find_el(h.runtime(), "cg-5");
    let g6 = find_el(h.runtime(), "cg-6");
    assert!((g1.rect[0] - g5.rect[0]).abs() < 0.5);
    assert!((g1.rect[2] - g5.rect[2]).abs() < 0.5);
    assert!((g2.rect[0] - g6.rect[0]).abs() < 0.5);
    assert!((g2.rect[2] - g6.rect[2]).abs() < 0.5);

    let (g1x, g1y) = key_center(h.runtime(), "cg-1");
    h.runtime_mut().pointer_move(g1x, g1y);
    let _ = h.step(0.016);
    let g1_hov = find_el(h.runtime(), "cg-1");
    assert!(g1_hov.raised);
    assert_ne!(g1_hov.border_color, Some(theme.primary.border_hover));

    let (g2x, g2y) = key_center(h.runtime(), "cg-2");
    h.runtime_mut().pointer_move(g2x, g2y);
    let _ = h.step(0.016);
    assert!(!find_el(h.runtime(), "cg-1").raised);
    assert!(!find_el(h.runtime(), "cg-2").raised);
    h.runtime_mut().pointer_move(2.0, 2.0);
    h.pump_until_idle(1.0 / 60.0, 60);
    assert!(!h.runtime().animating());
}

#[test]
fn card_loading_skeleton_inner_header_and_empty_body() {
    struct St { loading: bool }
    let view = |st: &St, cx: &UiCtx| {
        let load = Card::new()
            .key("c-load")
            .loading(st.loading)
            .child(CardMeta::new("Loaded Title").key_less_meta_desc(cx))
            .build(cx);
        let inner = Card::new()
            .key("c-inner")
            .card_type(CardType::Inner)
            .title("Inner Header")
            .map_header(|el, _| el.key("c-inner/hdr"))
            .child(text("Inner Body"))
            .build(cx);
        let sm = Card::new()
            .key("c-sm")
            .size(ComponentSize::Small)
            .title("Small Header")
            .map_header(|el, _| el.key("c-sm/hdr"))
            .child(text("Small Body"))
            .build(cx);
        let title_only = Card::new()
            .key("c-empty-body")
            .title("Title Only")
            .map_body(|el, _| el.key("c-empty-body/body"))
            .build(cx);
        row().w(680.0).gap(12.0)
            .child(el().w(240.0).child(load))
            .child(col().grow(1.0).gap(10.0).child(inner).child(sm).child(title_only))
    };

    let mut h = RuneTestHarness::new(St { loading: true }, view, (720.0, 420.0));
    h.pump_until_idle(1.0 / 60.0, 10);
    let body_text: Vec<_> = h.elements().into_iter().filter_map(|e| e.text).collect();
    assert!(!body_text.iter().any(|t| t == "Loaded Title"));

    h.state_mut().loading = false;
    let _ = h.step(0.016);
    assert!(h.elements().into_iter().any(|e| e.text.as_deref() == Some("Loaded Title")));

    assert!((find_el(h.runtime(), "c-inner/hdr").rect[3] - 56.0).abs() < 0.5);
    assert!((find_el(h.runtime(), "c-sm/hdr").rect[3] - 38.0).abs() < 0.5);
    assert!(!has_key(h.runtime(), "c-empty-body/body"));
}

trait MetaExt {
    fn key_less_meta_desc(self, cx: &UiCtx) -> El;
}
impl MetaExt for CardMeta {
    fn key_less_meta_desc(self, cx: &UiCtx) -> El {
        self.description("Loaded description").build(cx)
    }
}

trait CardPartExt {
    fn map_header(self, f: impl Fn(El, &AntTheme) -> El + 'static) -> Self;
    fn map_body(self, f: impl Fn(El, &AntTheme) -> El + 'static) -> Self;
}
impl CardPartExt for Card {
    fn map_header(self, f: impl Fn(El, &AntTheme) -> El + 'static) -> Self {
        let mut p = PartModifiers::default();
        p.push_part(CardPart::Header, f);
        self.parts(p)
    }
    fn map_body(self, f: impl Fn(El, &AntTheme) -> El + 'static) -> Self {
        let mut p = PartModifiers::default();
        p.push_part(CardPart::Body, f);
        self.parts(p)
    }
}

#[test]
fn card_tabs_sliding_ink_bar_keyboard_roving_and_zero_sticky_focus() {
    let view = |_: &(), cx: &UiCtx| {
        Card::new()
            .key("c-tabs")
            .title("Tabbed Card")
            .tab_list(vec![
                CardTab::new("t1", "Tab One"),
                CardTab::new("t2", "Disabled").disabled(true),
                CardTab::new("t3", "Tab Three"),
            ])
            .child(text("Pane Body"))
            .build(cx)
    };
    let mut h = RuneTestHarness::new((), view, (600.0, 280.0));
    h.pump_until_idle(1.0 / 60.0, 60);
    let ink1_x = find_el(h.runtime(), "c-tabs/ink/t1").rect[0];

    click_key(h.runtime_mut(), "c-tabs/tab-t3");
    assert_no_sticky_mouse_focus(h.runtime());
    let mut xs = Vec::new();
    for _ in 0..30 {
        let _ = h.step(1.0 / 60.0);
        if has_key(h.runtime(), "c-tabs/ink/t3") {
            xs.push(find_el(h.runtime(), "c-tabs/ink/t3").rect[0]);
        }
    }
    assert!(xs.len() >= 2);
    let end_x = *xs.last().unwrap();
    assert!(end_x > ink1_x + 20.0);
    for w in xs.windows(2) {
        assert!(w[1] >= w[0] - 0.25 && w[1] <= end_x + 0.25);
    }
    h.pump_until_idle(1.0 / 60.0, 60);
    assert!(!h.runtime().animating());

    h.update_state(|_, tx| tx.focus("c-tabs/tab-t3", true));
    let _ = h.step(0.016);
    send_key(h.runtime_mut(), Key::Home);
    h.pump_until_idle(1.0 / 60.0, 60);
    assert!(has_key(h.runtime(), "c-tabs/ink/t1"));
    send_key(h.runtime_mut(), Key::Right);
    h.pump_until_idle(1.0 / 60.0, 60);
    assert!(has_key(h.runtime(), "c-tabs/ink/t3"));
    send_key(h.runtime_mut(), Key::Left);
    h.pump_until_idle(1.0 / 60.0, 60);
    assert!(has_key(h.runtime(), "c-tabs/ink/t1"));
}
