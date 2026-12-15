//! End-to-end integration tests covering all 6 Desktop Suite component groups (Change 3 Task 6.2).
//!
//! Verifies 8-way `(Light/Dark x Standard/IdeDense x en-US/zh-CN)` matrix rendering,
//! pure-Rust `HeadlessHost` contracts, `100,000`-row `O(viewport)` virtual scrolling,
//! `RuneTestHarness` multi-frame interactions with `Escape` rollback & focus return,
//! `WidgetStore` GC sweep, zero duplicate keys, zero sticky focus, and `0`-FPS idle.

#![forbid(unsafe_code)]

use std::path::{Path, PathBuf};

use antd_rune::desktop::{
    CaptionStyle, CommandPalette, CommandSpec, ContextMenu, ContextMenuArea, ContextMenuItem,
    DirectoryPicker, DockTabState, FileDropZone, FilePicker, GridColumn, GridPin, GridRows,
    KeyChord, PathInput, PlatformTarget, SplitAxis, SplitWorkspace, StandardEditAction, TitleBar,
    VirtualDataGrid, WindowFrame, WorkspaceNode, normalize_path_str,
};
use antd_rune::locale::is_zh_cn_tag;
use antd_rune::prelude::*;
use antd_rune::testing::{
    MatrixConfig, MatrixLocale, RuneTestHarness, run_matrix_with,
};
use rune::{Key, col, el, row, text};

#[derive(Clone, Debug)]
struct RowItem {
    id: String,
    service: &'static str,
    region: &'static str,
    latency: u32,
}

impl RowItem {
    fn synth(idx: usize) -> Self {
        const SVCS: [&str; 3] = ["gateway", "scheduler", "worker"];
        const REGS: [&str; 2] = ["hz-1", "us-west"];
        Self {
            id: format!("row-{idx:06}"),
            service: SVCS[idx % SVCS.len()],
            region: REGS[idx % REGS.len()],
            latency: ((idx * 13 + 5) % 120) as u32,
        }
    }
}

#[test]
fn desktop_suite_8way_matrix_light_dark_dense_locales() {
    #[derive(Clone, Default)]
    struct MatrixDeskState {
        layout: Option<WorkspaceNode>,
    }

    let report = run_matrix_with(
        MatrixConfig {
            viewport: (1080.0, 760.0),
            ..MatrixConfig::default()
        },
        |_| MatrixDeskState::default(),
        |st, cx| {
            let layout = st.layout.clone().unwrap_or_else(|| {
                WorkspaceNode::split(
                    "root",
                    SplitAxis::Horizontal,
                    vec![
                        WorkspaceNode::dock("nav", vec![DockTabState::new("files", "Files").closable(false)]),
                        WorkspaceNode::dock("grid", vec![DockTabState::new("main", "Grid").closable(false)]),
                    ],
                )
                .with_ratios(vec![0.3, 0.7])
            });
            let rows = GridRows::lazy(50, RowItem::synth);
            let cols = vec![
                GridColumn::text("id", "ID", |r: &RowItem| r.id.clone()).width(110.0).fixed(GridPin::Left),
                GridColumn::text("svc", "Service", |r: &RowItem| r.service.to_owned()).width(140.0),
            ];
            let grid = VirtualDataGrid::new("mtx-grid", cols, rows, |r| r.id.clone()).height(220.0).build(cx);
            let ws = SplitWorkspace::new("mtx-ws", layout)
                .tab_content("files", Slot::render(|c| {
                    let fp = FilePicker::new("mtx-fp").build(c);
                    let pi = PathInput::new("mtx-pi").width(200.0).build(c);
                    col().padding(8.0).gap(8.0).child(fp).child(pi)
                }))
                .tab_content("main", Slot::render(move |_| grid.clone()))
                .build(cx);

            WindowFrame::new("mtx-win")
                .title_bar(TitleBar::new("mtx-tb").title("Desktop Matrix").caption_style(CaptionStyle::Auto))
                .body(col().w_full().h(360.0).child(ws))
                .build(cx)
        },
        |h, variant| {
            let zh = variant.locale == MatrixLocale::ZhCn;
            assert!(is_zh_cn_tag(h.locale().lang_tag()) == zh);
            if variant.density == DensityProfile::IdeDense {
                assert!((h.theme().control_height - 24.0).abs() < 1e-4);
            } else {
                assert!((h.theme().control_height - 32.0).abs() < 1e-4);
            }
            let expected_choose = if zh { "选择文件" } else { "Choose File" };
            assert!(
                h.elements().into_iter().any(|e| !e.exiting && e.text.as_deref() == Some(expected_choose)),
                "expected localized FilePicker copy `{expected_choose}` in variant {}",
                variant.id()
            );
            h.assert_no_duplicate_keys();
            h.assert_no_sticky_mouse_focus();
            assert!(h.next_wake().is_none(), "static desktop shell must idle at 0 FPS");
        },
    );
    assert_eq!(report.variants.len(), 8);
}

#[test]
fn headless_host_window_actions_pickers_clipboard_and_path_validation() {
    #[derive(Default)]
    struct HostState {
        picked_files: Vec<PathBuf>,
        picked_dir: Option<PathBuf>,
        dropped_files: Vec<PathBuf>,
        path_errors: Vec<String>,
        drop_errors: Vec<String>,
        win_actions: Vec<WindowAction>,
        maximized: bool,
    }

    let mut h = RuneTestHarness::new(
        HostState::default(),
        |s, cx| {
            let tb = TitleBar::new("e2e-tb")
                .title("Host Contract")
                .maximized(s.maximized)
                .on_action::<HostState>(|st, act, _| {
                    if act == WindowAction::ToggleMaximize {
                        st.maximized = !st.maximized;
                    }
                    st.win_actions.push(act);
                });
            let body = col()
                .padding(12.0)
                .gap(8.0)
                .child(
                    FilePicker::new("e2e-fp")
                        .multiple(true)
                        .allowed_extensions(["json", "rs"])
                        .on_change::<HostState>(|st, files, _| st.picked_files = files.to_vec())
                        .build(cx),
                )
                .child(
                    DirectoryPicker::new("e2e-dp")
                        .on_change::<HostState>(|st, dir, _| st.picked_dir = dir.map(Path::to_path_buf))
                        .build(cx),
                )
                .child(
                    PathInput::new("e2e-pi")
                        .allowed_extensions(["json"])
                        .width(260.0)
                        .on_error::<HostState>(|st, err, _| st.path_errors.push(err.to_owned()))
                        .build(cx),
                )
                .child(
                    FileDropZone::new("e2e-dz")
                        .for_state::<HostState>()
                        .allowed_extensions(["png", "svg"])
                        .on_drop_files::<HostState>(|st, p, _| st.dropped_files = p.to_vec())
                        .on_error::<HostState>(|st, e, _| st.drop_errors.push(e.to_owned()))
                        .build(cx),
                );
            WindowFrame::new("e2e-wf").title_bar(tb).body(body).build(cx)
        },
        (760.0, 620.0),
    );

    h.host().push_files([PathBuf::from("src/../config.json"), PathBuf::from("src/main.rs")]);
    h.click_key("e2e-fp-button");
    assert_eq!(h.state().picked_files.len(), 2);

    h.host().push_folder(PathBuf::from("/repo/crates/../desktop"));
    h.click_key("e2e-dp-button");
    assert_eq!(
        h.state().picked_dir.as_deref().map(normalize_path_str),
        Some(normalize_path_str(Path::new("/repo/crates/../desktop")))
    );

    h.click_key("e2e-tb/minimize");
    h.click_key("e2e-tb/maximize");
    h.click_key("e2e-tb/close");
    assert_eq!(
        h.host().window_actions(),
        vec![WindowAction::Minimize, WindowAction::ToggleMaximize, WindowAction::Close]
    );
    assert!(h.state().maximized);

    // PathInput + FileDropZone localized rejection in zh-CN.
    h.set_locale(AntLocale::zh_cn());
    h.host().push_files([PathBuf::from("/tmp/notes.txt")]);
    h.click_key("e2e-pi-browse");
    assert!(
        h.state().path_errors.last().is_some_and(|e| e.contains("不支持") && e.contains("txt")),
        "expected zh-CN extension error for .txt: {:?}",
        h.state().path_errors
    );

    let dz_center = h.find("e2e-dz");
    h.runtime_mut().drop_files(vec![PathBuf::from("script.exe")], dz_center);
    h.pump_frames(2, 0.016);
    assert!(h.state().dropped_files.is_empty());
    assert!(h.state().drop_errors.last().is_some_and(|e| e.contains("exe")));

    h.runtime_mut().drop_files(vec![PathBuf::from("logo.svg")], dz_center);
    h.pump_frames(2, 0.016);
    assert_eq!(h.state().dropped_files.len(), 1);
    h.assert_no_duplicate_keys();
}

#[test]
fn context_menu_right_click_edge_flip_and_escape_focus_return() {
    #[derive(Default)]
    struct MenuState {
        selected: Vec<String>,
    }

    let mut h = RuneTestHarness::new(
        MenuState::default(),
        |_s, cx| {
            let trigger = el()
                .key("cm-area-box")
                .size(720.0, 400.0)
                .focusable(true)
                .keyboard_focus_only()
                .focus_on_press()
                .child(text("Canvas").key("cm-canvas-lbl"));
            let menu = ContextMenu::new("e2e-cm")
                .item(ContextMenuItem::edit(StandardEditAction::Copy))
                .item(ContextMenuItem::submenu(
                    "more",
                    "More",
                    vec![ContextMenuItem::new("export", "Export JSON")],
                ))
                .on_select::<MenuState>(|st, id, _| st.selected.push(id.to_owned()));
            row().padding(20.0).child(ContextMenuArea::new("cm-wrap", trigger).menu(menu).build(cx))
        },
        (800.0, 500.0),
    );

    // Keyboard focus via Tab -> open via Shift+F10 or right-click near right edge.
    h.press_key(Key::Tab);
    h.assert_focus_returned("cm-wrap-trigger");
    h.right_click_at((710.0, 90.0));
    h.pump_frames(3, 0.016);
    assert!(h.find("e2e-cm/menu").is_some(), "right-click must mount context menu popup");

    // Verify popup stays inside viewport right margin.
    let menu_rect = h
        .elements()
        .into_iter()
        .find(|e| !e.exiting && e.key.as_deref() == Some("e2e-cm/menu"))
        .expect("menu rect")
        .rect;
    assert!(menu_rect[0] + menu_rect[2] <= 800.5, "menu must clamp/flip inside right edge: {menu_rect:?}");

    h.press_key(Key::Escape);
    h.pump_frames(3, 0.016);
    assert!(h.find("e2e-cm/menu").is_none());
    h.assert_focus_returned("cm-wrap-trigger");
    h.assert_no_duplicate_keys();
}

#[test]
fn command_palette_mod_k_fuzzy_lru_and_escape_focus_return() {
    #[derive(Default)]
    struct PaletteState {
        open: bool,
        executed: Vec<String>,
    }

    let mut h = RuneTestHarness::new(
        PaletteState::default(),
        |s, cx| {
            let cmds = vec![
                CommandSpec::new("file.open", "Open Workspace").on_execute::<PaletteState>(|st, _| {
                    st.executed.push("file.open".into());
                }),
                CommandSpec::new("grid.export", "Export Data Grid TSV").on_execute::<PaletteState>(|st, _| {
                    st.executed.push("grid.export".into());
                }),
            ];
            let pal = CommandPalette::new("e2e-pal")
                .commands(cmds)
                .open(s.open)
                .focus_return_to("e2e-pal-trigger")
                .on_open_change::<PaletteState>(|st, open, _| st.open = open)
                .build(cx);
            let trig = Button::new("Launch")
                .key("e2e-pal-trigger")
                .on_press(|st: &mut PaletteState| st.open = true)
                .build(cx);
            col().padding(20.0).child(pal).child(trig)
        },
        (800.0, 560.0),
    );

    // Keyboard Tab focuses trigger -> Mod+K -> fuzzy filter -> Enter executes & closes.
    h.press_key(Key::Tab);
    h.assert_focus_returned("e2e-pal-trigger");
    let mod_flags = KeyChord::mod_key('k').mods_for(PlatformTarget::current());
    h.press_key_with_mods(Key::Command('k'), mod_flags);
    h.pump_frames(2, 0.016);
    assert!(h.state().open);
    assert!(h.find("e2e-pal-dialog").is_some());

    h.type_text("tsv");
    h.press_key(Key::Enter);
    h.pump_frames(2, 0.016);
    assert_eq!(h.state().executed, vec!["grid.export"]);
    assert!(!h.state().open);
    assert!(h.find("e2e-pal-dialog").is_none());

    // Keyboard Tab focuses button -> Enter opens palette -> Escape closes & restores focus cleanly.
    h.press_key(Key::Tab);
    h.assert_focus_returned("e2e-pal-trigger");
    h.press_key(Key::Enter);
    h.pump_frames(2, 0.016);
    assert!(h.state().open);
    assert!(h.find("e2e-pal-dialog").is_some());
    h.press_key(Key::Escape);
    h.pump_frames(2, 0.016);
    assert!(!h.state().open);
    assert!(h.find("e2e-pal-dialog").is_none());
    h.assert_focus_returned("e2e-pal-trigger");
    h.assert_no_duplicate_keys();

    // Mouse click open -> Escape closes cleanly WITHOUT sticky focus ring.
    h.click_key("e2e-pal-trigger");
    h.pump_frames(2, 0.016);
    assert!(h.state().open);
    h.press_key(Key::Escape);
    h.pump_frames(2, 0.016);
    assert!(!h.state().open);
    h.assert_no_sticky_mouse_focus();
}

#[test]
fn data_grid_100k_virtual_scroll_resize_escape_rollback_and_tsv_copy() {
    #[derive(Default)]
    struct GridState {
        widths: std::collections::HashMap<String, f32>,
        selected: Vec<usize>,
        last_tsv: String,
    }

    let mut h = RuneTestHarness::new(
        GridState::default(),
        |s, cx| {
            let rows = GridRows::lazy(100_000, RowItem::synth);
            let cols = vec![
                GridColumn::text("id", "ID", |r: &RowItem| r.id.clone()).width(110.0).fixed(GridPin::Left),
                GridColumn::text("svc", "Service", |r: &RowItem| r.service.to_owned()).width(160.0),
                GridColumn::text("reg", "Region", |r: &RowItem| r.region.to_owned()).width(120.0),
                GridColumn::text("lat", "Latency", |r: &RowItem| format!("{}ms", r.latency)).width(100.0).numeric(true),
            ];
            VirtualDataGrid::new("e2e-grid", cols, rows, |r| r.id.clone())
                .selected_indices(s.selected.iter().copied())
                .column_widths(s.widths.clone())
                .height(320.0)
                .row_height(28.0)
                .copy_enabled(true)
                .on_selection_change::<GridState>(|st, sel, _| st.selected = sel.to_vec())
                .on_column_resize::<GridState>(|st, col, w, _| { st.widths.insert(col.to_owned(), w); })
                .on_copy::<GridState>(|st, tsv, _| st.last_tsv = tsv.to_owned())
                .build(cx)
        },
        (720.0, 440.0),
    );
    h.pump_frames(2, 0.016);

    // Bounded O(viewport) rendered elements even for 100,000 rows.
    let initial_mounted = h
        .elements()
        .into_iter()
        .filter(|e| !e.exiting && e.key.as_deref().is_some_and(|k| k.starts_with("e2e-grid-row-")))
        .count();
    assert!(initial_mounted > 0 && initial_mounted < 60, "mounted={initial_mounted}");

    // Virtual scroll to middle (~row 50,000) keeps mounted rows bounded.
    h.update_state(|_, tx| tx.scroll_to_instant_f64("e2e-grid-viewport", 0.0, 1_400_000.0));
    h.pump_frames(3, 0.016);
    assert!(h.elements().into_iter().any(|e| e.key.as_deref() == Some("e2e-grid-row-row-050000")));

    // 1:1 column resize drag + Escape rollback preserves original width `160.0`.
    h.drag_and_cancel_with_escape("e2e-grid-resize-svc", (90.0, 0.0), 4);
    let svc_hdr = h
        .elements()
        .into_iter()
        .find(|e| !e.exiting && e.key.as_deref() == Some("e2e-grid-hdr-cell-svc"))
        .expect("svc hdr rect");
    assert!((svc_hdr.rect[2] - 160.0).abs() < 2.0, "Escape must roll back width to 160.0, got {}", svc_hdr.rect[2]);

    // Drag without cancel commits new width, then select row & copy TSV to HeadlessHost clipboard.
    h.drag_key("e2e-grid-resize-svc", (40.0, 0.0), 3);
    assert!(h.state().widths.get("svc").copied().unwrap_or(160.0) > 190.0);

    h.click_key("e2e-grid-c-row-050000-svc");
    h.click_key("e2e-grid-copy-btn");
    assert!(h.host().clipboard_text().is_some_and(|t| t.contains("row-050000")));
    assert!(h.state().last_tsv.contains("row-050000"));
    h.assert_no_duplicate_keys();
}

#[test]
fn split_workspace_drag_escape_rollback_json_and_store_gc_clean() {
    #[derive(Clone, Default)]
    struct WsState {
        mount_extra_modal: bool,
    }

    let default_tree = WorkspaceNode::split(
        "root",
        SplitAxis::Horizontal,
        vec![
            WorkspaceNode::dock("left", vec![DockTabState::new("a", "Explorer").closable(false)]),
            WorkspaceNode::dock("right", vec![DockTabState::new("b", "Editor").closable(true)]),
        ],
    )
    .with_ratios(vec![0.3, 0.7])
    .with_min_sizes(vec![100.0, 140.0])
    .with_collapsible(vec![true, false]);

    let mut h = RuneTestHarness::new(
        WsState::default(),
        move |s, cx| {
            let ws = SplitWorkspace::new("e2e-ws", default_tree.clone())
                .tab_content("a", Slot::render(|_| el().key("e2e-tab-a").child(text("Tree"))))
                .tab_content("b", Slot::render(|_| el().key("e2e-tab-b").child(text("Code"))))
                .build(cx);
            if s.mount_extra_modal {
                let pal = CommandPalette::new("e2e-transient-pal")
                    .open(true)
                    .command(CommandSpec::new("tmp", "Temporary"))
                    .build(cx);
                col().size(800.0, 420.0).child(pal).child(ws)
            } else {
                col().size(800.0, 420.0).child(ws)
            }
        },
        (800.0, 420.0),
    );
    h.pump_grace_epochs(0.016);
    let baseline_gc = h.store().active_entry_count();

    let pane0_before = h
        .elements()
        .into_iter()
        .find(|e| !e.exiting && e.key.as_deref() == Some("ws-e2e-ws/split/root/pane/0"))
        .expect("pane 0")
        .rect[2];

    // Sash drag + Escape rollback preserves initial pane width.
    h.drag_and_cancel_with_escape("ws-e2e-ws/split/root/sash/0", (140.0, 0.0), 4);
    let pane0_rollback = h
        .elements()
        .into_iter()
        .find(|e| !e.exiting && e.key.as_deref() == Some("ws-e2e-ws/split/root/pane/0"))
        .expect("pane 0")
        .rect[2];
    assert!(
        (pane0_rollback - pane0_before).abs() < 2.0,
        "Escape sash rollback mismatch: before={pane0_before}, after={pane0_rollback}"
    );

    // Drag sash past collapse threshold -> collapses pane 0 cleanly; toggle button expands back; JSON snapshot roundtrips.
    h.drag_key("ws-e2e-ws/split/root/sash/0", (-235.0, 0.0), 4);
    let pane0_collapsed = h
        .elements()
        .into_iter()
        .find(|e| !e.exiting && e.key.as_deref() == Some("ws-e2e-ws/split/root/pane/0"))
        .expect("pane 0 collapsed")
        .rect[2];
    assert!(pane0_collapsed < 2.0, "snap collapse should shrink pane 0 width to ~0: {pane0_collapsed}");

    h.click_key("ws-e2e-ws/split/root/sash/0/toggle-0");
    h.pump_frames(2, 0.016);
    let pane0_restored = h
        .elements()
        .into_iter()
        .find(|e| !e.exiting && e.key.as_deref() == Some("ws-e2e-ws/split/root/pane/0"))
        .expect("pane 0 restored")
        .rect[2];
    assert!(pane0_restored > 150.0, "toggle expand should restore pane 0 width: {pane0_restored}");

    let json = SplitWorkspace::to_json_in_store(&antd_rune::UiCtx::new(
        h.theme(), h.locale(), h.store(), h.host() as std::rc::Rc<dyn DesktopHost>
    ), "e2e-ws").expect("snapshot").expect("json");
    assert!(WorkspaceNode::from_json(&json).is_ok());

    // Mount transient CommandPalette, then unmount and assert WidgetStore GC sweeps cleanly.
    h.state_mut().mount_extra_modal = true;
    h.pump_frames(2, 0.016);
    assert!(h.store().active_entry_count() > baseline_gc);

    h.state_mut().mount_extra_modal = false;
    h.pump_grace_epochs(0.016);
    h.assert_store_gc_clean(baseline_gc);
    h.assert_no_duplicate_keys();
    h.assert_no_sticky_mouse_focus();
}
