#![cfg(feature = "testing")]

use std::cell::RefCell;
use std::rc::Rc;

use antd_rune::data_display::table::{
    ColumnWidth, Table, TableCellSpan, TableColumn, TableExpandable, TableFixed, TablePart,
    TableRowSelection, TableSelectionItem, TableSelectionType, TableSortState, TableSummaryCell,
    TableSummaryFixed, TableSummaryRow,
};
use antd_rune::data_display::tree::{
    DirectoryTree, Tree, TreeDropInfo, TreeNode, TreePart, TreeScrollAlign,
};
use antd_rune::data_display::table_filter::{TableFilterMode, TableFilterOption};
use antd_rune::general::Button;
use antd_rune::prelude::*;
use antd_rune::testing::{MotionCurveSpec, RuneTestHarness};
use rune::{Key, col, el, text};

fn rect_of<S: 'static>(h: &RuneTestHarness<S>, key: &str) -> [f32; 4] {
    h.runtime()
        .elements()
        .into_iter()
        .find(|e| !e.exiting && e.key.as_deref() == Some(key))
        .unwrap_or_else(|| panic!("missing element `{key}`"))
        .rect
}

fn has_el<S: 'static>(h: &RuneTestHarness<S>, key: &str) -> bool {
    h.runtime()
        .elements()
        .into_iter()
        .any(|e| !e.exiting && e.key.as_deref() == Some(key))
}

#[test]
fn tree_dnd_reorder_escape_cancel_search_virtual_load_and_keyboard() {
    #[derive(Clone)]
    struct State {
        dnd_nodes: Vec<TreeNode>,
        drops: Vec<(String, String)>,
        dyn_nodes: Vec<TreeNode>,
        loads: Vec<String>,
        search_q: String,
        scroll_req: Option<(String, u64)>,
        virt_nodes: Vec<TreeNode>,
        selected: Option<String>,
        mounted: bool,
    }

    let virt_nodes: Vec<TreeNode> = (0..220)
        .map(|i| TreeNode::new(format!("v-{i}"), format!("Virtual Item {i}")))
        .collect();

    let init = State {
        dnd_nodes: vec![
            TreeNode::new("n0", "First Node").children(vec![
                TreeNode::new("n0a", "Nested A"),
                TreeNode::new("n0b", "Nested B"),
            ]),
            TreeNode::new("n1", "Second Node"),
            TreeNode::new("n2", "Third Node"),
        ],
        drops: Vec::new(),
        dyn_nodes: vec![TreeNode::new("d0", "Async Root").is_leaf(false)],
        loads: Vec::new(),
        search_q: String::new(),
        scroll_req: None,
        virt_nodes,
        selected: None,
        mounted: true,
    };

    let mut h = RuneTestHarness::new(
        init,
        |s, cx| {
            let body = if !s.mounted {
                el().key("unmounted").size(10.0, 10.0)
            } else {
                let mut t_virt = Tree::new("t-virt", s.virt_nodes.clone())
                    .virtual_scroll(156.0)
                    .item_height(26.0);
                if let Some((ref k, seq)) = s.scroll_req {
                    t_virt = t_virt.scroll_to_req(k.clone(), TreeScrollAlign::Top, seq);
                }

                let t_dnd = Tree::new("t-dnd", s.dnd_nodes.clone())
                    .draggable(true)
                    .expanded(vec!["n0".into()])
                    .on_drop(|st: &mut State, info: &TreeDropInfo| {
                        st.drops.push((info.drag_key.clone(), info.drop_key.clone()));
                        st.dnd_nodes = info.nodes.clone();
                    })
                    .on_select(|st: &mut State, k, _| st.selected = Some(k.to_owned()))
                    .part(TreePart::Root, |el, _| el)
                    .build(cx);

                let t_search = Tree::new(
                    "t-search",
                    vec![TreeNode::new("sr", "Workspace").children(vec![
                        TreeNode::new("sr-sub", "Folder").children(vec![
                            TreeNode::slot("sr-leaf", Slot::render(|c| text("SeedToken Item").font(c.theme().font_base()).color(c.theme().color_text)).with_search_text("SeedToken Item")),
                            TreeNode::new("sr-match", "SeedToken Match"),
                        ]),
                    ])],
                )
                .search_value(s.search_q.clone())
                .auto_expand_parent(true)
                .build(cx);

                let t_dyn = Tree::new("t-dyn", s.dyn_nodes.clone())
                    .on_load_data(|st: &mut State, k| st.loads.push(k.to_owned()))
                    .build(cx);

                let t_dir = DirectoryTree::new(
                    "t-dir",
                    vec![TreeNode::new("dr", "src").children(vec![TreeNode::new("df", "lib.rs")])],
                )
                .build(cx);

                col()
                    .w(560.0)
                    .gap(12.0)
                    .child(t_dnd)
                    .child(t_search)
                    .child(t_dyn)
                    .child(t_dir)
                    .child(t_virt.build(cx))
            };
            AntApp::new(body).build(cx)
        },
        (720.0, 900.0),
    );
    h.pump_frames(12, 0.016);
    h.assert_no_duplicate_keys();

    // 1. Tree DnD Escape cancel must leave node order untouched & no on_drop
    let before_y0 = rect_of(&h, "t-dnd/node-n0")[1];
    let before_y1 = rect_of(&h, "t-dnd/node-n1")[1];
    assert!(before_y0 < before_y1);
    h.drag_and_cancel_with_escape("t-dnd/node-n0", (0.0, 60.0), 8);
    h.pump_frames(4, 0.016);
    assert!(h.state().drops.is_empty(), "Escape cancel must abort drop");
    assert!(!has_el(&h, "t-dnd/drop-indicator"), "drop indicator cleared on Escape");
    assert!(rect_of(&h, "t-dnd/node-n0")[1] < rect_of(&h, "t-dnd/node-n1")[1]);

    // 2. Tree DnD active drop indicator mid-drag & reorder commit on release
    let p_start = rect_of(&h, "t-dnd/node-n0");
    let p_target = rect_of(&h, "t-dnd/node-n2");
    let sx = p_start[0] + p_start[2] * 0.5;
    let sy = p_start[1] + p_start[3] * 0.5;
    let ty_bottom = p_target[1] + p_target[3] * 0.88;
    h.runtime_mut().pointer_move(sx, sy);
    h.step(0.016);
    h.runtime_mut().pointer_down(sx, sy);
    h.step(0.016);
    h.runtime_mut().pointer_move(sx, ty_bottom);
    h.step(0.016);
    assert!(has_el(&h, "t-dnd/drop-indicator"), "Drop indicator must show mid-drag");
    h.runtime_mut().pointer_up(sx, ty_bottom);
    h.pump_frames(6, 0.016);
    assert_eq!(h.state().drops.len(), 1);
    assert!(rect_of(&h, "t-dnd/node-n2")[1] < rect_of(&h, "t-dnd/node-n0")[1]);

    // 3. Animated disclosure & keyboard navigation without sticky focus
    h.click_key("t-dnd/node-n1");
    h.step(0.016);
    h.assert_no_sticky_mouse_focus();
    assert_eq!(h.state().selected.as_deref(), Some("n1"));
    h.runtime_mut().key(rune::KeyEvent::from(Key::Down));
    h.step(0.016);

    // 4. Keyword search highlighting & ancestor auto-expand
    assert!(!has_el(&h, "t-search/node-sr-match"));
    h.state_mut().search_q = "SeedToken".into();
    h.pump_frames(6, 0.016);
    assert!(has_el(&h, "t-search/node-sr-match"), "Search must auto-expand ancestors");
    assert!(has_el(&h, "t-search/title-sr-leaf"));
    assert!(has_el(&h, "t-search/title-sr-match"));

    // 5. Async loadData trigger -> child populated -> 0 FPS idle
    h.click_key("t-dyn/exp-d0");
    h.pump_frames(3, 0.016);
    assert_eq!(h.state().loads, vec!["d0".to_owned()]);
    h.state_mut().dyn_nodes = vec![
        TreeNode::new("d0", "Async Root").children(vec![TreeNode::new("d0-0", "Loaded Child").is_leaf(true)]),
    ];
    h.pump_frames(2, 0.016);
    assert!(has_el(&h, "t-dyn/node-d0-0"));
    h.assert_motion_curve_and_zero_fps_idle("t-dyn", 0.016, 0.90);

    // 6. Virtual scroll bounded node budget & scroll_to
    let mounted_virtual: usize = h
        .runtime()
        .elements()
        .into_iter()
        .filter(|e| !e.exiting && e.key.as_deref().is_some_and(|k| k.starts_with("t-virt/node-v-")))
        .count();
    assert!(mounted_virtual > 0 && mounted_virtual < 45, "Expected bounded virtual tree nodes, got {mounted_virtual}");
    h.state_mut().scroll_req = Some(("v-160".into(), 1));
    h.pump_frames(6, 0.016);
    assert!(has_el(&h, "t-virt/node-v-160"), "scroll_to must mount virtual node v-160");

    // 7. Store GC clean on unmount
    let baseline = h.store().active_entry_count();
    assert!(baseline > 0);
    h.state_mut().mounted = false;
    h.pump_frames(8, 0.016);
    h.store().finish_frame();
    let after = h.store().active_entry_count();
    assert!(after < baseline, "Store entries did not reclaim on unmount: {baseline} -> {after}");
}

#[test]
fn table_multisort_filters_expand_tree_sticky_fixed_spans_and_parts() {
    #[derive(Clone)]
    struct Row {
        key: String,
        name: String,
        chi: u32,
        math: u32,
        tel: String,
        phone: String,
        children: Vec<Row>,
    }

    #[derive(Clone)]
    struct State {
        rows: Vec<Row>,
        tree_rows: Vec<Row>,
        sorts: Vec<TableSortState>,
        custom_filter_applied: Option<String>,
        drag_rows: Vec<Row>,
        drag_row_commits: Vec<Vec<String>>,
        col_order: Vec<String>,
        col_commits: Vec<Vec<String>>,
        virt_rows: Vec<Row>,
        virt_scroll: Option<(String, u64)>,
        sel_keys: Vec<String>,
    }

    let rows = vec![
        Row { key: "r1".into(), name: "Alice".into(), chi: 90, math: 60, tel: "0571-1".into(), phone: "188-1".into(), children: vec![] },
        Row { key: "r2".into(), name: "Bob".into(), chi: 90, math: 95, tel: "0571-2".into(), phone: "188-2".into(), children: vec![] },
        Row { key: "r3".into(), name: "Cara".into(), chi: 70, math: 80, tel: "0571-3".into(), phone: "188-3".into(), children: vec![] },
        Row { key: "r4".into(), name: "Dan".into(), chi: 85, math: 75, tel: "0571-4".into(), phone: "188-4".into(), children: vec![] },
    ];
    let tree_rows = vec![Row {
        key: "p1".into(),
        name: "Root Dept".into(),
        chi: 100,
        math: 100,
        tel: "1".into(),
        phone: "1".into(),
        children: vec![Row {
            key: "c1".into(),
            name: "Sub Team".into(),
            chi: 80,
            math: 85,
            tel: "2".into(),
            phone: "2".into(),
            children: vec![],
        }],
    }];
    let virt_rows: Vec<Row> = (0..220)
        .map(|i| Row {
            key: format!("vr-{i}"),
            name: format!("Row {i}"),
            chi: i as u32,
            math: i as u32,
            tel: String::new(),
            phone: String::new(),
            children: vec![],
        })
        .collect();

    let init = State {
        rows: rows.clone(),
        tree_rows,
        sorts: Vec::new(),
        custom_filter_applied: None,
        drag_rows: rows,
        drag_row_commits: Vec::new(),
        col_order: vec!["c1".into(), "c2".into(), "c3".into()],
        col_commits: Vec::new(),
        virt_rows,
        virt_scroll: None,
        sel_keys: Vec::new(),
    };

    let custom_cb_count = Rc::new(RefCell::new(0usize));
    let custom_cb_clone = custom_cb_count.clone();

    let mut h = RuneTestHarness::new(
        init,
        move |s, cx| {
            // 1. Multi-sort + tree/search filter + custom filterDropdown + selection + summary
            let t_ms = Table::new(
                "t-ms",
                vec![
                    TableColumn::text("name", "Name", ColumnWidth::Flex(1.0), |r: &Row| r.name.clone())
                        .filter_mode(TableFilterMode::Tree)
                        .filter_search(true)
                        .filters(vec![
                            TableFilterOption::new("Group", "grp").children(vec![
                                TableFilterOption::new("Alice", "Alice"),
                                TableFilterOption::new("Bob", "Bob"),
                            ]),
                        ])
                        .on_filter_match(|r, v| r.name == v),
                    TableColumn::text("chi", "Chinese", ColumnWidth::Fixed(100.0), |r: &Row| r.chi.to_string())
                        .sorter_multiple(3)
                        .comparator(|a, b| a.chi.cmp(&b.chi)),
                    TableColumn::text("math", "Math", ColumnWidth::Fixed(100.0), |r: &Row| r.math.to_string())
                        .sorter_multiple(2)
                        .comparator(|a, b| a.math.cmp(&b.math)),
                    TableColumn::text("custom", "Tag", ColumnWidth::Fixed(90.0), |r: &Row| r.tel.clone())
                        .filter_dropdown({
                            let cb_cnt = custom_cb_clone.clone();
                            move |fcx, fctx| {
                                let c1 = fctx.clone();
                                let cnt = cb_cnt.clone();
                                col()
                                    .gap(6.0)
                                    .padding(6.0)
                                    .child(text("Custom Filter").font(fcx.theme().font_sm()))
                                    .child(
                                        Button::new("Apply")
                                            .key("t-ms/custom-apply")
                                            .primary()
                                            .size(ComponentSize::Small)
                                            .on_press_handler(rune::TxHandler::from_erased(move |st, tx| {
                                                *cnt.borrow_mut() += 1;
                                                c1.confirm(st, tx);
                                            }))
                                            .build(fcx),
                                    )
                            }
                        }),
                ],
                &s.rows,
                |r| r.key.clone(),
            )
            .row_selection_config(
                TableRowSelection::new()
                    .selection_type(TableSelectionType::Checkbox)
                    .selected_row_keys(s.sel_keys.clone())
                    .selections(vec![
                        TableSelectionItem::select_all("All"),
                        TableSelectionItem::select_invert("Invert"),
                    ])
                    .on_change(|st: &mut State, k, _| st.sel_keys = k.to_vec()),
            )
            .summary_rows(vec![TableSummaryRow::new(vec![
                TableSummaryCell::new("Sum").col_span(2),
                TableSummaryCell::new("100"),
                TableSummaryCell::new("200"),
            ])
            .fixed(TableSummaryFixed::Bottom)])
            .part(TablePart::Root, |e, _| e)
            .build(cx);

            // 2. Expand + nested table + tree-data + spans + grouping
            let t_exp = Table::new(
                "t-exp",
                vec![TableColumn::text("name", "Name", ColumnWidth::Flex(1.0), |r: &Row| r.name.clone())],
                &s.rows[..2],
                |r| r.key.clone(),
            )
            .expandable(
                TableExpandable::new()
                    .show_expand_all(true)
                    .expanded_row_render(|r: &Row, _, sub_cx| {
                        Table::new(
                            format!("t-sub-{}", r.key),
                            vec![TableColumn::text("tel", "Tel", ColumnWidth::Flex(1.0), |sr: &Row| sr.tel.clone())],
                            std::slice::from_ref(r),
                            |sr| sr.key.clone(),
                        )
                        .build(sub_cx)
                    }),
            )
            .build(cx);

            let t_tree = Table::new(
                "t-tree",
                vec![TableColumn::text("name", "Name", ColumnWidth::Flex(1.0), |r: &Row| r.name.clone())],
                &s.tree_rows,
                |r| r.key.clone(),
            )
            .children_column(|r: &Row| r.children.as_slice())
            .indent_size(18.0)
            .build(cx);

            let t_span = Table::new(
                "t-span",
                vec![
                    TableColumn::text("name", "Name", ColumnWidth::Fixed(100.0), |r: &Row| r.name.clone())
                        .on_cell(|_, i| if i == 2 { TableCellSpan::new(3, 1) } else { TableCellSpan::default() }),
                    TableColumn::text("tel", "Home", ColumnWidth::Fixed(100.0), |r: &Row| r.tel.clone())
                        .header_col_span(2)
                        .on_cell(|_, i| match i {
                            0 => TableCellSpan::new(1, 2),
                            1 | 2 => TableCellSpan::hidden(),
                            _ => TableCellSpan::default(),
                        }),
                    TableColumn::text("phone", "Mobile", ColumnWidth::Fixed(100.0), |r: &Row| r.phone.clone())
                        .header_col_span(0)
                        .on_cell(|_, i| if i == 2 { TableCellSpan::hidden() } else { TableCellSpan::default() }),
                ],
                &s.rows[..3],
                |r| r.key.clone(),
            )
            .build(cx);

            // 3. Sticky + fixed left/right inside constrained viewport
            let t_fix = Table::new(
                "t-fix",
                vec![
                    TableColumn::text("name", "Name", ColumnWidth::Fixed(110.0), |r: &Row| r.name.clone()).fixed(TableFixed::Left),
                    TableColumn::text("tel", "Tel", ColumnWidth::Fixed(220.0), |r: &Row| r.tel.clone()),
                    TableColumn::text("phone", "Phone", ColumnWidth::Fixed(220.0), |r: &Row| r.phone.clone()),
                    TableColumn::text("chi", "Score", ColumnWidth::Fixed(90.0), |r: &Row| r.chi.to_string()).fixed(TableFixed::Right),
                ],
                &s.rows,
                |r| r.key.clone(),
            )
            .sticky(true)
            .scroll_x(640.0)
            .scroll_y(110.0)
            .build(cx);

            // 4. Row drag handle + column drag + virtual list
            let t_rd = Table::new(
                "t-rd",
                vec![
                    TableColumn::drag_handle_column("handle", "Drag"),
                    TableColumn::text("name", "Name", ColumnWidth::Flex(1.0), |r: &Row| r.name.clone()),
                ],
                &s.drag_rows,
                |r| r.key.clone(),
            )
            .draggable_rows(true)
            .on_row_reorder(|st: &mut State, ord, _| st.drag_row_commits.push(ord.to_vec()))
            .build(cx);

            let mut dcols = vec![
                TableColumn::text("c1", "Col 1", ColumnWidth::Fixed(120.0), |r: &Row| r.name.clone()),
                TableColumn::text("c2", "Col 2", ColumnWidth::Fixed(120.0), |r: &Row| r.chi.to_string()),
                TableColumn::text("c3", "Col 3", ColumnWidth::Fixed(120.0), |r: &Row| r.math.to_string()),
            ];
            dcols.sort_by_key(|c| s.col_order.iter().position(|k| k == &c.key).unwrap_or(usize::MAX));
            let t_cd = Table::new("t-cd", dcols, &s.rows[..2], |r| r.key.clone())
                .draggable_columns(true)
                .on_col_reorder(|st: &mut State, ord, _| {
                    st.col_commits.push(ord.to_vec());
                    st.col_order = ord.to_vec();
                })
                .build(cx);

            let mut t_vt = Table::new(
                "t-vt",
                vec![TableColumn::text("name", "Name", ColumnWidth::Flex(1.0), |r: &Row| r.name.clone())],
                &s.virt_rows,
                |r| r.key.clone(),
            )
            .virtual_scroll(144.0)
            .virtual_row_height(36.0);
            if let Some((ref rk, seq)) = s.virt_scroll {
                t_vt = t_vt.scroll_to(rk.clone(), seq);
            }

            let _ = &s.sorts;
            let _ = &s.custom_filter_applied;
            AntApp::new(
                col()
                    .w(420.0)
                    .gap(12.0)
                    .child(t_ms)
                    .child(t_exp)
                    .child(t_tree)
                    .child(t_span)
                    .child(t_fix)
                    .child(t_rd)
                    .child(t_cd)
                    .child(t_vt.build(cx)),
            )
            .build(cx)
        },
        (760.0, 1800.0),
    );
    h.pump_frames(10, 0.016);
    h.assert_no_duplicate_keys();

    // 1. Multi-column priority sorter
    h.click_key("t-ms/col-chi");
    h.pump_frames(3, 0.016);
    h.click_key("t-ms/col-math");
    h.pump_frames(3, 0.016);
    assert!(rect_of(&h, "t-ms/row-r3")[1] < rect_of(&h, "t-ms/row-r4")[1], "Chinese primary sort puts 70 before 85");
    assert!(rect_of(&h, "t-ms/row-r1")[1] < rect_of(&h, "t-ms/row-r2")[1], "Math secondary sort puts 60 before 95 for chi=90");

    // 2. Tree/search filter popup via cx.push_popup
    h.click_key("t-ms/filter-trig-name");
    h.pump_frames(4, 0.016);
    assert!(has_el(&h, "t-ms/filter-popup-name"));
    h.click_key("t-ms/filter-exp-name-grp");
    h.pump_frames(3, 0.016);
    assert!(has_el(&h, "t-ms/filter-opt-name-Alice"));
    h.click_key("t-ms/filter-search-name");
    h.step(0.016);
    h.type_text("Bob");
    h.step(0.016);
    assert!(has_el(&h, "t-ms/filter-opt-name-Bob"));
    assert!(!has_el(&h, "t-ms/filter-opt-name-Alice"));
    h.click_key("t-ms/filter-opt-name-Bob");
    h.step(0.016);
    h.click_key("t-ms/filter-confirm-name");
    h.pump_frames(4, 0.016);
    assert!(!has_el(&h, "t-ms/filter-popup-name"));
    assert!(has_el(&h, "t-ms/row-r2"));
    assert!(!has_el(&h, "t-ms/row-r1"));
    // Reset filter cleanly via popup reset+confirm
    h.click_key("t-ms/filter-trig-name");
    h.pump_frames(3, 0.016);
    h.click_key("t-ms/filter-reset-name");
    h.step(0.016);
    h.click_key("t-ms/filter-confirm-name");
    h.pump_frames(3, 0.016);
    assert!(has_el(&h, "t-ms/row-r1"));

    // Custom filterDropdown
    h.click_key("t-ms/filter-trig-custom");
    h.pump_frames(4, 0.016);
    assert!(has_el(&h, "t-ms/custom-apply"));
    h.click_key("t-ms/custom-apply");
    h.pump_frames(4, 0.016);
    assert_eq!(*custom_cb_count.borrow(), 1);
    assert!(!has_el(&h, "t-ms/filter-popup-custom"));

    // 3. Expandable nested table + expand all + hierarchical tree-data
    h.click_key("t-exp/exp-btn-r1");
    h.pump_frames(6, 0.016);
    assert!(has_el(&h, "t-exp/exp-row-r1"));
    assert!(has_el(&h, "t-sub-r1/hdr"));
    h.click_key("t-exp/exp-all");
    h.pump_frames(6, 0.016);
    assert!(has_el(&h, "t-exp/exp-row-r2"));

    assert!(!has_el(&h, "t-tree/row-c1"));
    h.click_key("t-tree/exp-btn-p1");
    h.pump_frames(4, 0.016);
    assert!(has_el(&h, "t-tree/row-c1"));

    // 4. colSpan / rowSpan cell sizes
    let r0_box = rect_of(&h, "t-span/row-r1");
    assert!(r0_box[3] >= 36.0);
    assert_eq!(h.runtime().elements().into_iter().filter(|e| !e.exiting && e.key.as_deref() == Some("t-span/hdr")).count(), 1);

    // 5. Sticky + fixed horizontal/vertical scroll check
    let fix_left_x0 = rect_of(&h, "t-fix/col-name")[0];
    let fix_hdr_y0 = rect_of(&h, "t-fix/hdr")[1];
    let fix_scr = rect_of(&h, "t-fix/scroll-x");
    h.runtime_mut().wheel_xy(fix_scr[0] + 150.0, fix_scr[1] + 50.0, -120.0, -40.0);
    h.pump_frames(8, 0.016);
    let fix_left_x1 = rect_of(&h, "t-fix/col-name")[0];
    let fix_hdr_y1 = rect_of(&h, "t-fix/hdr")[1];
    assert!((fix_left_x1 - fix_left_x0).abs() <= 1.0, "Left-fixed column drifted: {fix_left_x0} -> {fix_left_x1}");
    assert!((fix_hdr_y1 - fix_hdr_y0).abs() <= 1.0, "Sticky header drifted: {fix_hdr_y0} -> {fix_hdr_y1}");

    // 6. Row drag-sorting + Escape rollback
    let ry0 = rect_of(&h, "t-rd/row-r1")[1];
    let ry2 = rect_of(&h, "t-rd/row-r3")[1];
    assert!(ry0 < ry2);
    h.drag_and_cancel_with_escape("t-rd/drag-handle-r1", (0.0, 90.0), 8);
    h.pump_frames(4, 0.016);
    assert!(h.state().drag_row_commits.is_empty(), "Escape must cancel row drag");
    assert!(rect_of(&h, "t-rd/row-r1")[1] < rect_of(&h, "t-rd/row-r3")[1]);

    h.drag_key("t-rd/drag-handle-r1", (0.0, 96.0), 10);
    h.pump_frames(8, 0.016);
    assert_eq!(h.state().drag_row_commits.len(), 1);
    assert!(rect_of(&h, "t-rd/row-r3")[1] < rect_of(&h, "t-rd/row-r1")[1]);

    // 7. Column drag-sorting + Escape rollback
    assert!(rect_of(&h, "t-cd/col-c1")[0] < rect_of(&h, "t-cd/col-c2")[0]);
    h.drag_and_cancel_with_escape("t-cd/col-c1", (140.0, 0.0), 8);
    h.pump_frames(4, 0.016);
    assert!(h.state().col_commits.is_empty(), "Escape must cancel column drag");
    assert!(rect_of(&h, "t-cd/col-c1")[0] < rect_of(&h, "t-cd/col-c2")[0]);

    h.drag_key("t-cd/col-c1", (140.0, 0.0), 10);
    h.pump_frames(8, 0.016);
    assert_eq!(h.state().col_commits.len(), 1);
    assert!(rect_of(&h, "t-cd/col-c2")[0] < rect_of(&h, "t-cd/col-c1")[0]);

    // 8. Virtual table bounded nodes & scroll_to
    let mounted_rows: usize = h
        .runtime()
        .elements()
        .into_iter()
        .filter(|e| !e.exiting && e.key.as_deref().is_some_and(|k| k.starts_with("t-vt/row-vr-")))
        .count();
    assert!(mounted_rows > 0 && mounted_rows < 45, "Expected bounded virtual rows, got {mounted_rows}");
    h.state_mut().virt_scroll = Some(("vr-170".into(), 1));
    h.pump_frames(6, 0.016);
    assert!(has_el(&h, "t-vt/row-vr-170"), "scroll_to must jump to virtual row vr-170");

    // 9. Zero-FPS idle verification
    let _ = MotionCurveSpec::new("t-ms", 0.016, 0.25);
    h.assert_motion_curve_and_zero_fps_idle("t-ms", 0.016, 0.25);
    h.assert_no_sticky_mouse_focus();
}
