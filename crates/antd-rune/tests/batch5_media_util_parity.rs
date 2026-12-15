#![forbid(unsafe_code)]
//! Batch 5 comprehensive headless parity tests covering Tasks 5.1, 5.2, and 5.3.

use std::cell::Cell;
use std::rc::Rc;

use antd_rune::data_display::avatar_badge::{
    Avatar, AvatarGroup, AvatarShape, AvatarSize, Badge, BadgeRibbon, BadgeStatus, RibbonPlacement,
    parse_css_color,
};
use antd_rune::data_display::calendar::{Calendar, CalendarHeaderCtx, iso_week_number};
use antd_rune::data_display::card::{Card, CardGrid, CardMeta, CardTab};
use antd_rune::data_display::collapse_desc::{
    Countdown, DescriptionItem, DescriptionSpan, Descriptions, DescriptionsPart, Empty, Statistic,
};
use antd_rune::data_display::image::{
    AntImage, ImageCoverPlacement, ImagePart, ImagePlaceholder, ImagePreviewGroup,
    PreviewImageItem,
};
use antd_rune::data_display::qrcode::{
    QrCode, QrErrorLevel, QrStatus, QrType, encode_qr_matrix_with_level, qr_svg_markup,
};
use antd_rune::data_display::segmented_timeline::{
    Timeline, TimelineColor, TimelineItem, TimelineMode, TimelineOrientation, TimelineTitleSpan,
    TimelineVariant,
};
use antd_rune::data_display::tag::{
    CheckableTag, Tag, TagGroup, TagGroupItem, TagVariant,
};
use antd_rune::data_entry::picker::CalendarDate;
use antd_rune::general::{
    ActionPlacement, EditTrigger, FloatButton, FloatButtonGroup, FloatButtonPlacement,
    FloatButtonShape, FloatButtonType, FloatGroupTrigger, Link, Paragraph, Text, Title,
    TypographyEditable,
};
use antd_rune::layout::{
    Col, ColFlex, Content, Footer, Header, Layout, Masonry, Row, Sider, SiderTheme, Space,
    SpaceCompact, active_breakpoints,
};
use antd_rune::locale::AntLocale;
use antd_rune::other::{Affix, BorderBeam, BorderBeamItem, BorderBeamPart};
use antd_rune::prelude::*;
use antd_rune::testing::{RuneTestHarness, assertions, drivers};
use rune::{Color, Key, col, el, row, text};

fn find_rect<S: 'static>(h: &RuneTestHarness<S>, key: &str) -> [f32; 4] {
    h.runtime()
        .elements()
        .into_iter()
        .find(|e| !e.exiting && e.key.as_deref() == Some(key))
        .map(|e| e.rect)
        .unwrap_or_else(|| panic!("element with key `{key}` missing"))
}

fn has_live_key<S: 'static>(h: &RuneTestHarness<S>, key: &str) -> bool {
    h.runtime()
        .elements()
        .iter()
        .any(|e| !e.exiting && e.key.as_deref() == Some(key))
}

fn contains_key_prefix<S: 'static>(h: &RuneTestHarness<S>, prefix: &str) -> bool {
    h.runtime()
        .elements()
        .iter()
        .any(|e| !e.exiting && e.key.as_deref().is_some_and(|k| k.starts_with(prefix)))
}

#[test]
fn image_preview_group_transforms_wheel_pan_escape_and_controlled_focus_return() {
    #[derive(Clone, Default)] struct ImgState { ctrl_open: bool, close_events: usize, toolbar_calls: usize }
    let items = vec![
        PreviewImageItem::new("Mountain Sunrise").size(120.0, 80.0).gradient(hex(0x1677FF), hex(0x36CFC9)),
        PreviewImageItem::new("Alpine Ridge").size(120.0, 80.0).gradient(hex(0x722ED1), hex(0xEB2F96)),
        PreviewImageItem::new("Nordic Coast").size(120.0, 80.0).gradient(hex(0x13C2C2), hex(0x52C41A)),
    ];
    let mut h = RuneTestHarness::new(ImgState::default(), move |s: &ImgState, cx: &UiCtx| {
        let body = col().padding(24.0).gap(16.0)
            .child(ImagePreviewGroup::new("img-grp").items(items.clone()).scale_range(0.5, 3.0).scale_step(0.5).build(cx))
            .child(
                AntImage::new("img-ctrl", "Custom Render").size(140.0, 90.0).open(s.ctrl_open)
                    .placeholder(ImagePlaceholder::Custom(Slot::text("Loading photo")))
                    .cover("Custom Mask").cover_placement(ImageCoverPlacement::Bottom)
                    .on_open_change(|st: &mut ImgState, next, _| { if !next { st.close_events += 1; } st.ctrl_open = next; })
                    .toolbar_render(|info, cx| {
                        row().key("img-ctrl/toolbar").gap(8.0)
                            .child(Button::new("Zoom+").key("img-ctrl/custom-zin").on_press_handler(info.on_zoom_in.clone()).build(cx))
                            .child(Button::new("Record").key("img-ctrl/custom-rec").on_press(|st: &mut ImgState| st.toolbar_calls += 1).build(cx))
                    })
                    .map_part(ImagePart::Root, |el, _| el)
                    .build(cx),
            );
        AntApp::new(body).build(cx)
    }, (1100.0, 820.0));
    h.settle_all();
    assertions::assert_no_duplicate_keys(h.runtime());

    // 1. Open PreviewGroup by clicking first thumbnail (`img-grp/item/0`).
    h.click_key("img-grp/item/0");
    h.settle_all();
    assert!(has_live_key(&h, "img-grp/modal"), "PreviewGroup modal should open");
    assert!(has_live_key(&h, "img-grp/counter"), "Counter indicator must render");

    // 2. Step next -> zoom in -> rotate -> flip -> wheel zoom -> reset.
    let base_rect = find_rect(&h, "img-grp/canvas");
    h.click_key("img-grp/next");
    h.click_key("img-grp/zin");
    h.settle_all();
    let zoomed_rect = find_rect(&h, "img-grp/canvas");
    assert!(
        zoomed_rect[2] > base_rect[2] + 5.0,
        "zin should enlarge preview canvas: base={base_rect:?}, zoomed={zoomed_rect:?}"
    );

    h.click_key("img-grp/rotr");
    h.click_key("img-grp/rotl");
    h.click_key("img-grp/flipx");
    h.click_key("img-grp/flipy");
    h.click_key("img-grp/zout");
    h.settle_all();

    let (cx_c, cy_c) = drivers::key_center(h.runtime(), "img-grp/canvas");
    h.runtime_mut().wheel_event(rune::WheelEvent::new(0.0, 120.0).at(cx_c, cy_c));
    h.step(1.0 / 60.0);
    h.settle_all();
    let wheel_zoom_rect = find_rect(&h, "img-grp/canvas");
    assert!(
        wheel_zoom_rect[2] > base_rect[2] + 5.0,
        "positive Rune wheel dy (wheel up / browser negative deltaY) must zoom in canvas: {wheel_zoom_rect:?}"
    );

    h.click_key("img-grp/reset");
    h.settle_all();
    let reset_rect = find_rect(&h, "img-grp/canvas");
    assert!(
        (reset_rect[2] - base_rect[2]).abs() < 2.0,
        "reset must restore original scale: reset={reset_rect:?}, base={base_rect:?}"
    );

    // 3. Drag pan + Escape rollback vs committed drag pan.
    let before_pan = find_rect(&h, "img-grp/canvas");
    h.drag_and_cancel_with_escape("img-grp/canvas", (45.0, 30.0), 6);
    h.settle_all();
    let after_cancel_pan = find_rect(&h, "img-grp/canvas");
    assert!(
        (after_cancel_pan[0] - before_pan[0]).abs() < 2.0
            && (after_cancel_pan[1] - before_pan[1]).abs() < 2.0,
        "Escape during pan must roll back offset: before={before_pan:?}, after={after_cancel_pan:?}"
    );

    h.drag_key("img-grp/canvas", (52.0, -28.0), 6);
    h.settle_all();
    let after_commit_pan = find_rect(&h, "img-grp/canvas");
    assert!(
        (after_commit_pan[0] - before_pan[0] - 52.0).abs() < 4.0,
        "Committed drag must translate canvas 1:1: before={before_pan:?}, after={after_commit_pan:?}"
    );

    h.click_key("img-grp/close");
    h.settle_all();
    assert!(!has_live_key(&h, "img-grp/modal"));
    assertions::assert_no_sticky_mouse_focus(h.runtime());

    // 4. Controlled single Image preview opened via keyboard (Tab -> Enter) + custom toolbar + Escape focus_return.
    for _ in 0..8 {
        h.press_key(Key::Tab);
        if h.runtime().presented_focus_key() == Some("img-ctrl/thumb") {
            break;
        }
    }
    assert_eq!(h.runtime().presented_focus_key(), Some("img-ctrl/thumb"));
    h.press_key(Key::Enter);
    h.settle_all();
    assert!(h.state().ctrl_open);
    assert!(has_live_key(&h, "img-ctrl/custom-zin"));
    h.click_key("img-ctrl/custom-rec");
    assert_eq!(h.state().toolbar_calls, 1);

    h.press_key(Key::Escape);
    h.settle_all();
    assert!(!h.state().ctrl_open, "Escape must emit on_open_change(false) in controlled mode");
    assert_eq!(h.state().close_events, 1);
    assertions::assert_focus_returned(h.runtime(), "img-ctrl/thumb");
    assert!(h.runtime().next_wake().is_none(), "Idle Image scene must rest at 0 FPS");
}

#[test]
fn qrcode_encoder_levels_status_masks_custom_render_icon_and_svg() {
    for lvl in [QrErrorLevel::L, QrErrorLevel::M, QrErrorLevel::Q, QrErrorLevel::H] {
        let m = encode_qr_matrix_with_level("https://ant.design/components/qr-code", lvl);
        assert!(m.len() >= 21 && m.len() == m[0].len(), "square QR matrix >= 21");
        assert!(m[0][0] && m[0][6] && m[6][0] && m[6][6], "finder pattern top-left intact");
        let svg = qr_svg_markup("https://ant.design/", lvl, 160.0, hex(0x1677FF), hex(0xFFFFFF));
        assert!(svg.starts_with("<svg ") && svg.contains("<path d=\"") && svg.contains("#1677FF"));
    }

    #[derive(Clone)] struct QrState { status_exp: QrStatus, custom_refreshed: usize }
    impl Default for QrState { fn default() -> Self { Self { status_exp: QrStatus::Expired, custom_refreshed: 0 } } }
    let mut h = RuneTestHarness::new(QrState::default(), |s: &QrState, cx: &UiCtx| {
        let svg_code = QrCode::new("qr-svg", "https://ant.design")
            .render_type(QrType::Svg).error_level(QrErrorLevel::H).icon(&icons::ANT_DESIGN)
            .color(hex(0x1677FF)).bg_color(hex(0xF5F5F5));
        assert!(svg_code.to_svg_string(cx).contains("<svg"));
        let body = row().padding(24.0).gap(16.0).child(svg_code.build(cx))
            .child(QrCode::new("qr-exp", "https://ant.design").status(s.status_exp).on_refresh(|st: &mut QrState| st.status_exp = QrStatus::Active).build(cx))
            .child(QrCode::new("qr-load", "https://ant.design").status(QrStatus::Loading).build(cx))
            .child(QrCode::new("qr-scan", "https://ant.design").status(QrStatus::Scanned).build(cx))
            .child(
                QrCode::new("qr-csr", "https://ant.design").status(QrStatus::Expired)
                    .on_refresh(|st: &mut QrState| st.custom_refreshed += 1)
                    .status_render(|info, cx| Button::new(info.refresh_text.clone()).key("qr-csr-btn").on_press_handler(info.on_refresh.clone().unwrap()).build(cx))
                    .build(cx),
            );
        AntApp::new(body).build(cx)
    }, (1100.0, 520.0));
    h.settle_all();
    assertions::assert_no_duplicate_keys(h.runtime());
    assert!(has_live_key(&h, "qr-svg/icon"));
    assert!(has_live_key(&h, "qr-exp/refresh"));
    assert!(has_live_key(&h, "qr-load/cover"));
    assert!(has_live_key(&h, "qr-scan/cover"));

    h.click_key("qr-exp/refresh");
    h.settle_all();
    assert_eq!(h.state().status_exp, QrStatus::Active);
    assert!(!has_live_key(&h, "qr-exp/refresh"), "Active QR mask must clear");

    h.click_key("qr-csr-btn");
    h.settle_all();
    assert_eq!(h.state().custom_refreshed, 1);
    assertions::assert_no_sticky_mouse_focus(h.runtime());
}

#[test]
fn badge_rolling_digit_animation_motion_and_reduced_motion_idle() {
    #[derive(Clone)]
    struct BadgeState {
        count: u32,
        motion: bool,
    }
    impl Default for BadgeState {
        fn default() -> Self {
            Self { count: 9, motion: true }
        }
    }

    let make_view = |s: &BadgeState, cx: &UiCtx| {
        ConfigProvider::from_ctx(cx).motion(s.motion).render_ctx(cx, |scx| {
            let body = row()
                .padding(24.0)
                .gap(20.0)
                .child(
                    Badge::count(s.count, el().key("bdg-box").w(40.0).h(40.0).fill(hex(0xEEEEEE)))
                        .key("bdg-roll")
                        .overflow_count(99)
                        .offset(4.0, -2.0)
                        .build(scx),
                )
                .child(
                    Badge::standalone(125)
                        .key("bdg-over")
                        .overflow_count(99)
                        .color(parse_css_color("magenta").unwrap_or(hex(0xEB2F96)))
                        .build(scx),
                )
                .child(Badge::count(0, el().w(32.0).h(32.0)).key("bdg-zero").show_zero(true).build(scx))
                .child(Badge::status(BadgeStatus::Success, "Synced").build(scx))
                .child(
                    BadgeRibbon::new("VIP", el().w(120.0).h(60.0))
                        .placement(RibbonPlacement::Start)
                        .build(scx),
                );
            AntApp::new(body).build(scx)
        })
    };

    let mut h = RuneTestHarness::new(BadgeState::default(), make_view, (800.0, 320.0));
    h.settle_all();
    assert!(has_live_key(&h, "bdg-roll/d/0/9"));

    h.update_state(|st, _| st.count = 10);
    h.step(1.0 / 60.0);
    assert!(has_live_key(&h, "bdg-roll/d/1/1") && has_live_key(&h, "bdg-roll/d/0/0"));
    let frames = h.pump_until_idle(1.0 / 60.0, 120);
    assert!(frames < 120, "rolling digit transition must settle to 0 FPS: frames={frames}");
    assert!(h.runtime().next_wake().is_none(), "Badge must idle at 0 FPS after settling");

    h.update_state(|st, _| {
        st.motion = false;
        st.count = 11;
    });
    h.step(1.0 / 60.0);
    assert!(h.runtime().next_wake().is_none(), "Reduced-motion Badge change must idle immediately at 0 FPS");
    assertions::assert_no_duplicate_keys(h.runtime());
}

#[test]
fn tag_group_add_close_drag_reorder_escape_rollback_and_checkable() {
    #[derive(Clone)]
    struct TagState {
        order: Vec<String>,
        closed: Vec<String>,
        checked: bool,
    }
    impl Default for TagState {
        fn default() -> Self {
            Self {
                order: vec!["alpha".into(), "beta".into(), "gamma".into()],
                closed: Vec::new(),
                checked: false,
            }
        }
    }

    let mut h = RuneTestHarness::new(
        TagState::default(),
        |s: &TagState, cx: &UiCtx| {
            let items: Vec<TagGroupItem> = s
                .order
                .iter()
                .filter(|id| !s.closed.contains(id))
                .map(|id| TagGroupItem::new(id.clone(), format!("Tag-{id}")).closable(true))
                .collect();
            let body = col()
                .padding(24.0)
                .gap(16.0)
                .child(
                    TagGroup::new("tg-grp", items)
                        .gap(16.0)
                        .animated(true)
                        .draggable(true)
                        .on_reorder(|st: &mut TagState, ord, _| st.order = ord)
                        .on_close(|st: &mut TagState, id, _| st.closed.push(id.to_owned()))
                        .build(cx),
                )
                .child(
                    row()
                        .gap(12.0)
                        .child(Tag::new("Outlined").key("tg-single").variant(TagVariant::Outlined).color(TagColor::Custom(hex(0x1677FF))).closable(true).build(cx))
                        .child(CheckableTag::new("tg-chk", "Active", s.checked).on_change(|st: &mut TagState| st.checked = !st.checked).build(cx)),
                );
            AntApp::new(body).build(cx)
        },
        (800.0, 320.0),
    );
    h.settle_all();
    assertions::assert_no_duplicate_keys(h.runtime());

    h.click_key("tg-chk");
    h.settle_all();
    assert!(h.state().checked);

    let alpha_r = find_rect(&h, "tg-grp/item/alpha");
    let gamma_r = find_rect(&h, "tg-grp/item/gamma");
    let dx = (gamma_r[0] + gamma_r[2] * 0.5) - (alpha_r[0] + alpha_r[2] * 0.5);
    h.drag_and_cancel_with_escape("tg-grp/item/alpha", (dx, 0.0), 8);
    h.settle_all();
    assert_eq!(h.state().order, vec!["alpha", "beta", "gamma"], "Escape must roll back TagGroup reorder");

    h.drag_key("tg-grp/item/alpha", (dx + 8.0, 0.0), 8);
    h.settle_all();
    assert_ne!(h.state().order[0], "alpha", "Committed drag must reorder items: {:?}", h.state().order);

    h.click_key("tg-grp/item/beta-close");
    let frames = h.pump_until_idle(1.0 / 60.0, 120);
    assert!(frames < 120);
    assert_eq!(h.state().closed, vec!["beta"]);
    assert!(!has_live_key(&h, "tg-grp/item/beta"));
    assertions::assert_no_sticky_mouse_focus(h.runtime());
    assert!(h.runtime().next_wake().is_none());
}

#[test]
fn avatar_group_overflow_popover_shapes_and_sizes() {
    #[derive(Clone, Default)] struct AvState;
    let mut h = RuneTestHarness::new(AvState, |_: &AvState, cx: &UiCtx| {
        let body = col().padding(24.0).gap(16.0)
            .child(
                AvatarGroup::new(vec![
                    Avatar::text("A").bg(hex(0xF56A00)), Avatar::text("B").bg(hex(0x7265E6)),
                    Avatar::text("C").bg(hex(0x00A2AE)), Avatar::text("D").bg(hex(0x1677FF)), Avatar::text("E").bg(hex(0x52C41A)),
                ]).key("av-grp").max_count(3).shape(AvatarShape::Circle).size(AvatarSize::Large).build(cx),
            )
            .child(Avatar::icon(&icons::USER).key("av-resp").size(AvatarSize::Responsive { xs: 28.0, sm: 32.0, md: 40.0, lg: 48.0, xl: 56.0, xxl: 64.0 }).shape(AvatarShape::Square).build(cx));
        AntApp::new(body).build(cx)
    }, (900.0, 420.0));
    h.settle_all();
    assert!(has_live_key(&h, "av-grp/overflow"));
    let resp_r = find_rect(&h, "av-resp");
    assert!((resp_r[2] - 40.0).abs() < 1.0, "At 900px md AvatarSize::Responsive resolves to 40px: {resp_r:?}");

    let (ox, oy) = drivers::key_center(h.runtime(), "av-grp/overflow");
    h.runtime_mut().pointer_move(ox, oy);
    h.pump_frames(20, 1.0 / 60.0);
    assert!(contains_key_prefix(&h, "av-grp/pop"), "Hovering AvatarGroup +N must open overflow Popover");
    assertions::assert_no_duplicate_keys(h.runtime());
}

#[test]
fn typography_inline_edit_enter_escape_ellipsis_expand_and_shimmer_idle() {
    #[derive(Clone)]
    struct TypoState {
        title_txt: String,
        cancel_count: usize,
        expanded: bool,
        motion: bool,
    }
    impl Default for TypoState {
        fn default() -> Self {
            Self { title_txt: "Initial".into(), cancel_count: 0, expanded: false, motion: true }
        }
    }

    let mut h = RuneTestHarness::new(
        TypoState::default(),
        |s: &TypoState, cx: &UiCtx| {
            ConfigProvider::from_ctx(cx).motion(s.motion).render_ctx(cx, |scx| {
                let body = col()
                    .padding(24.0)
                    .gap(16.0)
                    .child(Title::new("Ant Design Typography", 3).build(scx))
                    .child(
                        Text::new(s.title_txt.clone())
                            .key("typo-edit")
                            .editable_cfg(
                                TypographyEditable::new()
                                    .trigger_type(EditTrigger::Both)
                                    .on_change(|st: &mut TypoState, next, _| st.title_txt = next)
                                    .on_cancel(|st: &mut TypoState, _| st.cancel_count += 1),
                            )
                            .build(scx),
                    )
                    .child(
                        Paragraph::new("Ant Design Rune brings deterministic layout, typography, inline edit, and GPU shaders.")
                            .key("typo-para")
                            .ellipsis_lines(2)
                            .expandable(true)
                            .expanded(s.expanded)
                            .expand_symbol("Expand")
                            .collapse_symbol("Fold")
                            .suffix("—end")
                            .copy_placement(ActionPlacement::Start)
                            .on_expand(|st: &mut TypoState| st.expanded = !st.expanded)
                            .build(scx),
                    )
                    .child(Text::new("Shimmer Headline").key("typo-shim").shimmer(true).build(scx))
                    .child(Link::new("Docs Link").key("typo-link").underline(true).build(scx));
                AntApp::new(body).build(scx)
            })
        },
        (760.0, 480.0),
    );
    h.settle_all();
    assertions::assert_no_duplicate_keys(h.runtime());

    h.click_key("typo-edit-edit-btn");
    h.settle_all();
    assert!(has_live_key(&h, "typo-edit-edit-box"), "Edit box must appear on click");
    h.type_text(" Next");
    h.press_key(Key::Enter);
    h.settle_all();
    assert_eq!(h.state().title_txt, "Initial Next");
    assert!(!has_live_key(&h, "typo-edit-edit-box"), "Enter commits and exits edit mode");

    h.click_key("typo-edit-edit-btn");
    h.settle_all();
    h.type_text(" Discard");
    h.press_key(Key::Escape);
    h.settle_all();
    assert_eq!(h.state().cancel_count, 1);
    assert_eq!(h.state().title_txt, "Initial Next");

    h.click_key("typo-para-expand");
    h.settle_all();
    assert!(h.state().expanded);

    h.update_state(|st, _| st.motion = false);
    h.step(1.0 / 60.0);
    h.settle_all();
    assert!(h.runtime().next_wake().is_none(), "Shimmer with motion=false must rest at 0 FPS idle");
}

#[test]
fn border_beam_shader_variants_hover_only_and_motion_idle() {
    #[derive(Clone)]
    struct BeamState {
        hover_only: bool,
        motion: bool,
    }
    impl Default for BeamState {
        fn default() -> Self {
            Self { hover_only: true, motion: true }
        }
    }

    let mut h = RuneTestHarness::new(
        BeamState::default(),
        |s: &BeamState, cx: &UiCtx| {
            ConfigProvider::from_ctx(cx).motion(s.motion).render_ctx(cx, |scx| {
                let card = el().w(280.0).h(120.0).radius(10.0).fill(Color::WHITE).child(text("Beam"));
                let beam = if s.hover_only {
                    BorderBeam::new(card).key("bb-main").hover_only(true)
                } else {
                    BorderBeam::new(card)
                        .key("bb-main")
                        .count(2)
                        .items(vec![
                            BorderBeamItem::new(hex(0x1677FF)).size(64.0),
                            BorderBeamItem::new(hex(0x52C41A)).size(80.0),
                        ])
                        .color_stops(vec![(0.0, hex(0x1677FF)), (1.0, hex(0x36CFC9))])
                        .line_width(2.0)
                        .duration(4.0)
                        .delay(0.5)
                        .reverse(true)
                        .outset(2.0)
                        .map_part(BorderBeamPart::Root, |el, _| el)
                };
                AntApp::new(col().padding(24.0).child(beam.build(scx))).build(scx)
            })
        },
        (520.0, 320.0),
    );
    h.settle_all();
    assert!(
        !h.runtime().animating() && h.runtime().next_wake().is_none(),
        "Unhovered hover_only BorderBeam must rest at 0-FPS idle"
    );

    h.update_state(|st, _| {
        st.hover_only = false;
        st.motion = false;
    });
    h.step(1.0 / 60.0);
    h.settle_all();
    assert!(h.runtime().next_wake().is_none(), "BorderBeam with motion=false must rest at 0 FPS idle");
    assertions::assert_no_duplicate_keys(h.runtime());
}

#[test]
fn float_button_drag_escape_rollback_progress_group_and_back_top() {
    #[derive(Clone)]
    struct FbState {
        scroll_y: f32,
        back_clicks: usize,
        group_open: bool,
    }
    impl Default for FbState {
        fn default() -> Self {
            Self { scroll_y: 40.0, back_clicks: 0, group_open: false }
        }
    }

    let mut h = RuneTestHarness::new(
        FbState::default(),
        |s: &FbState, cx: &UiCtx| {
            let body = el()
                .w_full()
                .h_full()
                .child(
                    FloatButton::new()
                        .key("fb-drag")
                        .button_type(FloatButtonType::Primary)
                        .shape(FloatButtonShape::Circle)
                        .draggable(true)
                        .pinned(140.0, 80.0)
                        .build(cx),
                )
                .child(FloatButton::new().key("fb-prog").progress(0.65).pinned(200.0, 80.0).build(cx))
                .child(
                    FloatButtonGroup::new("fb-grp")
                        .trigger(FloatGroupTrigger::Click)
                        .placement(FloatButtonPlacement::Top)
                        .open(s.group_open)
                        .on_toggle(|st: &mut FbState| st.group_open = !st.group_open)
                        .pinned(24.0, 80.0)
                        .item(FloatButton::new().key("fb-grp-a").build(cx))
                        .item(FloatButton::new().key("fb-grp-b").build(cx))
                        .build(cx),
                )
                .child(
                    FloatButton::back_top()
                        .key("fb-bt")
                        .visibility_height(100.0)
                        .scroll_offset(s.scroll_y)
                        .pinned(80.0, 80.0)
                        .on_press(|st: &mut FbState| st.back_clicks += 1)
                        .build(cx),
                );
            AntApp::new(body).build(cx)
        },
        (800.0, 500.0),
    );
    h.settle_all();
    assertions::assert_no_duplicate_keys(h.runtime());

    assert!(!has_live_key(&h, "fb-bt"), "BackTop hidden at scroll_y=40");
    h.update_state(|st, _| st.scroll_y = 200.0);
    h.step(1.0 / 60.0);
    h.settle_all();
    assert!(has_live_key(&h, "fb-bt"), "BackTop must appear at scroll_y=200");
    h.click_key("fb-bt");
    h.settle_all();
    assert_eq!(h.state().back_clicks, 1);

    h.click_key("fb-grp/trigger");
    h.settle_all();
    assert!(h.state().group_open && has_live_key(&h, "fb-grp/menu") && has_live_key(&h, "fb-grp/item/0"));
    h.click_key("fb-grp/trigger");
    h.settle_all();
    assert!(!h.state().group_open && !has_live_key(&h, "fb-grp/menu"));

    let start_r = find_rect(&h, "fb-drag");
    h.drag_and_cancel_with_escape("fb-drag", (-60.0, -40.0), 6);
    h.settle_all();
    let esc_r = find_rect(&h, "fb-drag");
    assert!(
        (esc_r[0] - start_r[0]).abs() < 1.5 && (esc_r[1] - start_r[1]).abs() < 1.5,
        "Escape during FloatButton drag must restore start position: start={start_r:?}, esc={esc_r:?}"
    );

    h.drag_key("fb-drag", (-60.0, -40.0), 8);
    h.settle_all();
    let end_r = find_rect(&h, "fb-drag");
    assert!(
        (end_r[0] - start_r[0] + 60.0).abs() < 2.0 && (end_r[1] - start_r[1] + 40.0).abs() < 2.0,
        "Draggable FloatButton must move 1:1 by (-60, -40): start={start_r:?}, end={end_r:?}"
    );
    assertions::assert_no_sticky_mouse_focus(h.runtime());
    assert!(h.runtime().next_wake().is_none(), "Idle FloatButtons must rest at 0 FPS");
}

#[test]
fn task53_components_interactive_and_layout_parity() {
    #[derive(Clone)]
    struct T53State {
        card_tab: String,
        selected_date: CalendarDate,
        collapsed: bool,
        breakpoints: Vec<bool>,
        affix_changes: Vec<bool>,
        scroll_y: f32,
        card_grid_clicks: usize,
    }
    impl Default for T53State {
        fn default() -> Self {
            Self {
                card_tab: "tab1".into(),
                selected_date: CalendarDate::new(2026, 12, 10),
                collapsed: false,
                breakpoints: Vec::new(),
                affix_changes: Vec::new(),
                scroll_y: 40.0,
                card_grid_clicks: 0,
            }
        }
    }

    let mut h = RuneTestHarness::new(
        T53State::default(),
        |s: &T53State, cx: &UiCtx| {
            let cfg = ConfigProvider::from_ctx(cx)
                .locale(AntLocale::zh_cn())
                .wave_disabled(true)
                .button_default_bg_disabled(hex(0xFAFAFA))
                .render_empty(|name, hcx| Empty::new().description(format!("Empty: {name}")).build(hcx));

            cfg.render_ctx(cx, |scx| {
                let theme = scx.theme();
                let header_rendered = Rc::new(Cell::new(false));
                let hr = Rc::clone(&header_rendered);
                let cal = Calendar::new("cal-53", s.selected_date).fullscreen(false).show_week(true)
                    .header_render(move |hctx: &CalendarHeaderCtx, hcx| {
                        let t = hcx.theme();
                        hr.set(true);
                        text(format!("{} / {}", hctx.value.year, hctx.value.month)).font(t.font_strong()).color(t.color_text)
                    })
                    .on_select(|st: &mut T53State, d, _| st.selected_date = d)
                    .build(scx);
                assert!(header_rendered.get(), "Calendar header_render must execute");
                assert_eq!(iso_week_number(CalendarDate::new(2026, 12, 16)), 51);

                let card = Card::new().key("card-53").title("Card Tabs & Grids")
                    .tab_list(vec![CardTab::new("tab1", "Tab 1"), CardTab::new("tab2", "Tab 2")])
                    .active_tab_key(s.card_tab.clone())
                    .on_tab_change(|st: &mut T53State, k, _| st.card_tab = k.to_owned())
                    .grids(vec![
                        CardGrid::new(Button::new("Grid A").key("cg-a-btn").on_press(|st: &mut T53State| st.card_grid_clicks += 1).build(scx)).key("cg-a"),
                        CardGrid::new(text("Grid B")).hoverable(false),
                    ])
                    .child(CardMeta::new("Meta").description("Subtext").build(scx))
                    .build(scx);

                let tl = Timeline::new(vec![
                    TimelineItem::new("Step 1").label("09:00").dashed_rail(true).color(TimelineColor::Green),
                    TimelineItem::new("Step 2").label("12:00"),
                ]).key("tl-53").orientation(TimelineOrientation::Horizontal).mode(TimelineMode::Alternate)
                .variant(TimelineVariant::Filled).title_span(TimelineTitleSpan::Px(80.0)).build(scx);

                let mut d_parts = PartModifiers::default();
                d_parts.push_part(DescriptionsPart::Root, |el, _| el);
                let desc = Descriptions::new(vec![
                    DescriptionItem::text("Name", "Antd Rune", theme),
                    DescriptionItem::text("Status", "Running", theme).span_filled(),
                ]).key("desc-53").bordered(true).size(ComponentSize::Small)
                .column_responsive(DescriptionSpan::Responsive { xs: Some(1), sm: Some(2), md: Some(3), lg: None, xl: None, xxl: None })
                .parts(d_parts).build(scx);

                let sp = Space::new().separator(text("|")).child(text("A")).child(text("B")).build(scx);
                let cmp = SpaceCompact::new().vertical(true).child(Button::new("Top").build(scx)).child(Button::new("Bot").build(scx)).build(scx);
                assert!(!active_breakpoints(theme).is_empty());
                let grid = Row::new().wrap(false).gutter_responsive([12.0, 16.0, 24.0, 24.0, 24.0, 24.0], 12.0)
                    .cols(vec![Col::new(8, text("One")).flex(ColFlex::Auto).order(2), Col::new(16, text("Two")).flex_grow(1.0).order(1)])
                    .build(scx);

                let lay = Layout::new().has_sider(true)
                    .child(
                        Sider::new("sider-53").collapsible(true).collapsed(s.collapsed).overlay(true).sider_theme(SiderTheme::Light)
                            .custom_trigger(text("T")).on_collapse(|st: &mut T53State| st.collapsed = !st.collapsed)
                            .on_breakpoint(|st: &mut T53State, broken, _| st.breakpoints.push(broken))
                            .child(text("Nav")).build(scx),
                    )
                    .child(Content::new().child(Header::new().height(40.0).child(text("Hdr")).build(scx)).child(Footer::new().child(text("Ftr")).build(scx)).build(scx))
                    .build(scx);

                let aff = Affix::new(text("Pinned Bar")).key("aff-53").offset_top(100.0).scroll_offset(s.scroll_y).build(scx);
                let btn_aff = Button::new("AffixDispatch")
                    .key("aff-dispatch-btn")
                    .on_press_handler(rune::TxHandler::from_erased(|mut s, tx| {
                        let ctx = UiCtx::standalone(&AntTheme::light());
                        let probe = Affix::new(text("P")).key("aff-p").offset_top(100.0)
                            .on_change(|s2: &mut T53State, v, _| s2.affix_changes.push(v));
                        probe.dispatch_if_changed(&ctx, s.reborrow(), true, tx);
                        probe.dispatch_if_changed(&ctx, s.reborrow(), true, tx);
                        probe.dispatch_if_changed(&ctx, s, false, tx);
                    }))
                    .build(scx);
                let misc = row().gap(12.0)
                    .child(Empty::for_component("Table").build(scx))
                    .child(AntIcon::two_tone(&icons::SMILE_TWO_TONE).size(20.0).build(scx))
                    .child(Statistic::new("Requests", "9,840").suffix_el(text("/s")).build(scx))
                    .child(Countdown::new("Deadline", 12_500).build(scx))
                    .child(Masonry::new(2).item_with_height(text("M1"), 40.0).item_with_height(text("M2"), 60.0).build(scx));

                let page = col().padding(16.0).gap(12.0)
                    .child(row().gap(12.0).child(el().w(520.0).child(card)).child(el().w(340.0).child(cal)))
                    .child(tl).child(desc).child(row().gap(12.0).child(sp).child(cmp).child(grid))
                    .child(el().w_full().h(120.0).child(lay)).child(row().gap(8.0).child(aff).child(btn_aff)).child(misc);
                AntApp::new(page).build(scx)
            })
        },
        (1200.0, 1100.0),
    );
    h.settle_all();
    assertions::assert_no_duplicate_keys(h.runtime());

    h.click_key("cal-53/d-15");
    h.settle_all();
    assert_eq!(h.state().selected_date, CalendarDate::new(2026, 12, 15));

    h.click_key("cg-a-btn");
    h.settle_all();
    assert_eq!(h.state().card_grid_clicks, 1);

    h.click_key("sider-53/trigger");
    h.settle_all();
    assert!(h.state().collapsed, "Clicking Sider trigger must toggle collapsed state");
    assert!(!h.state().breakpoints.is_empty(), "Sider trigger should fire on_breakpoint");

    let aff_low = h.runtime().elements().into_iter().find(|e| e.key.as_deref() == Some("aff-53")).unwrap();
    assert_eq!(aff_low.fill, Color::TRANSPARENT);
    h.update_state(|st, _| st.scroll_y = 140.0);
    h.step(1.0 / 60.0);
    h.settle_all();
    let aff_high = h.runtime().elements().into_iter().find(|e| e.key.as_deref() == Some("aff-53")).unwrap();
    assert_ne!(aff_high.fill, Color::TRANSPARENT, "Affix must elevate surface above offset_top");
    h.click_key("aff-dispatch-btn");
    h.settle_all();
    assert_eq!(h.state().affix_changes, vec![true, false]);

    assertions::assert_no_sticky_mouse_focus(h.runtime());
    assert!(h.runtime().next_wake().is_none(), "Idle Task 5.3 scene must rest at 0 FPS");
}
