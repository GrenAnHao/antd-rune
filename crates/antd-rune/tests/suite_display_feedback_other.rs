#![forbid(unsafe_code)]

//! Gate 2 (Part 3/3) — Headless Interaction Suite for All 21 Data Display, 11 Feedback, and 3 Other Components.

use std::rc::Rc;

use antd_rune::icons;
use antd_rune::prelude::*;
use antd_rune::{compute_node_check_state, toggle_tree_node_checked};
use rune::{App, AppSpec, Cx, El, Env, Key, KeyEvent, col, el, row, text};

#[derive(Clone)]
struct OrderRow {
    id: &'static str,
    name: &'static str,
}

static TABLE_ROWS: [OrderRow; 2] = [
    OrderRow { id: "r1", name: "Edge Gateway" },
    OrderRow { id: "r2", name: "Auth Service" },
];

struct DisplayFeedbackState {
    cal_date: CalendarDate,
    carousel_idx: usize,
    collapse_keys: Vec<String>,
    img_open: bool,
    img_zoom: f32,
    popover_open: bool,
    qr_refreshes: usize,
    seg_val: String,
    tbl_sort: Option<(&'static str, SortOrder)>,
    tbl_sel: Vec<String>,
    tbl_page: usize,
    tag_open: bool,
    chk_tag: bool,
    tree_exp: Vec<String>,
    tree_sel: Option<String>,
    tree_chk: Vec<String>,
    tour_open: bool,
    tour_step: usize,
    alert_open: bool,
    modal_open: bool,
    drawer_open: bool,
    popconfirm_open: bool,
    popconfirmed: usize,
    skeleton_loading: bool,
    messages: MessageState,
    notifications: NotificationState,
    store: WidgetStore,
}

fn tree_data() -> Vec<TreeNode> {
    vec![TreeNode::new("root", "Workspace").children(vec![
        TreeNode::new("a", "crates"),
        TreeNode::new("b", "examples"),
    ])]
}

fn init_df() -> DisplayFeedbackState {
    let mut messages = MessageState::default();
    messages.success("Saved");
    let mut notifications = NotificationState::default();
    notifications.open(NoticeKind::Info, "Release v6.7", "All 71 components online.");
    DisplayFeedbackState {
        cal_date: CalendarDate::new(2026, 12, 12),
        carousel_idx: 0,
        collapse_keys: vec!["p1".into()],
        img_open: false,
        img_zoom: 1.0,
        popover_open: false,
        qr_refreshes: 0,
        seg_val: "kanban".into(),
        tbl_sort: None,
        tbl_sel: Vec::new(),
        tbl_page: 1,
        tag_open: true,
        chk_tag: false,
        tree_exp: Vec::new(),
        tree_sel: None,
        tree_chk: Vec::new(),
        tour_open: false,
        tour_step: 0,
        alert_open: true,
        modal_open: false,
        drawer_open: false,
        popconfirm_open: false,
        popconfirmed: 0,
        skeleton_loading: true,
        messages,
        notifications,
        store: WidgetStore::new(),
    }
}

fn view_df(s: &DisplayFeedbackState, _cx: &mut Cx<DisplayFeedbackState>) -> El {
    let theme = ConfigProvider::new().primary(hex(0x1677FF)).resolve();
    let ui_cx = UiCtx::new(
        theme.clone(),
        AntLocale::en_us(),
        s.store.clone(),
        Rc::new(antd_rune::HeadlessHost::new()),
    );

    s.messages.render(&ui_cx, |st: &mut DisplayFeedbackState, id| st.messages.dismiss(id));
    s.notifications.render(&ui_cx, |st: &mut DisplayFeedbackState, id| {
        st.notifications.dismiss(id);
    });

    // 1. Data Display: Avatar/Group, Badge/Ribbon, Tag/CheckableTag, Statistic/Countdown, Segmented, QrCode
    let badges_tags = row()
        .gap(12.0)
        .center_y()
        .child(
            AvatarGroup::new(vec![Avatar::text("RX"), Avatar::icon(&icons::USER), Avatar::text("AG")])
                .key("d-av-grp")
                .max_count(2)
                .build(&ui_cx),
        )
        .child(Badge::count(108, Avatar::text("N").build(&ui_cx)).key("d-badge-cnt").build(&ui_cx))
        .child(Badge::dot(el().w(16.0).h(16.0)).key("d-badge-dot").build(&ui_cx))
        .child(Badge::status(BadgeStatus::Processing, "Live").key("d-badge-st").build(&ui_cx))
        .children(s.tag_open.then(|| {
            Tag::new("Closable")
                .key("d-tag")
                .preset(PresetColor::Blue)
                .on_close(|st: &mut DisplayFeedbackState, _| st.tag_open = false)
                .build(&ui_cx)
        }))
        .child(
            CheckableTag::new("d-chk-tag", "Starred", s.chk_tag)
                .on_change(|st: &mut DisplayFeedbackState| st.chk_tag = !st.chk_tag)
                .build(&ui_cx),
        )
        .child(
            Segmented::new(
                "d-seg",
                vec![SegmentedOption::new("list", "List"), SegmentedOption::new("kanban", "Kanban")],
                s.seg_val.clone(),
            )
            .on_change(|st: &mut DisplayFeedbackState, v, _| st.seg_val = v.to_owned())
            .build(&ui_cx),
        );

    let stats_qr = row()
        .gap(16.0)
        .center_y()
        .child(Statistic::new("QPS", "42,810").key("d-stat").prefix(&icons::THUNDERBOLT).suffix("/s").build(&ui_cx))
        .child(Countdown::new("SLA Window", 3665).build(&ui_cx))
        .child(
            QrCode::new("d-qr-exp", "https://ant.design")
                .size(100.0)
                .status(QrStatus::Expired)
                .on_refresh(|st: &mut DisplayFeedbackState| st.qr_refreshes += 1)
                .build(&ui_cx),
        )
        .child(QrCode::new("d-qr-ok", "https://ant.design").size(80.0).status(QrStatus::Scanned).build(&ui_cx));

    // Card, BadgeRibbon, Collapse, Descriptions, Empty, List, Listy, Timeline, Calendar, Carousel
    let card_section = BadgeRibbon::new(
        "v6.7.0",
        Card::new()
            .key("d-card")
            .title("Service Card")
            .hoverable(true)
            .child(CardMeta::new("antd-rune").description("GPU UI").avatar(Avatar::text("A").build(&ui_cx)).build(&ui_cx))
            .child(
                Descriptions::new(vec![
                    DescriptionItem::text("Region", "ap-east-1", &theme),
                    DescriptionItem::text("State", "Healthy", &theme),
                ])
                .bordered(true)
                .column(2)
                .build(&ui_cx),
            )
            .build(&ui_cx),
    )
    .build(&ui_cx);

    let collapse_and_lists = row()
        .w_full()
        .gap(12.0)
        .items_start()
        .child(
            Collapse::new(
                "d-col",
                s.collapse_keys.clone(),
                vec![
                    CollapsePanel::new("p1", "Panel 1", text("Body 1")),
                    CollapsePanel::new("p2", "Panel 2", text("Body 2")),
                ],
            )
            .on_toggle(|st: &mut DisplayFeedbackState, k, _| {
                if let Some(p) = st.collapse_keys.iter().position(|x| x == k) {
                    st.collapse_keys.remove(p);
                } else {
                    st.collapse_keys.push(k.to_owned());
                }
            })
            .build(&ui_cx)
            .grow(1.0),
        )
        .child(
            List::new(vec![ListItem::new("Deploy #1").description("Green")])
                .key("d-list")
                .bordered(true)
                .build(&ui_cx)
                .grow(1.0),
        )
        .child(
            Listy::new(
                "d-listy",
                50,
                28.0,
                90.0,
                |_st: &DisplayFeedbackState, i| std::borrow::Cow::Owned(format!("vr-{i}")),
                |_st: &DisplayFeedbackState, i| text(format!("Virtual row {i}")),
            )
            .build(&ui_cx)
            .grow(1.0),
        );

    let cal_carousel = row()
        .w_full()
        .gap(12.0)
        .items_start()
        .child(
            Calendar::new("d-cal", s.cal_date)
                .fullscreen(false)
                .on_select(|st: &mut DisplayFeedbackState, d, _| st.cal_date = d)
                .on_month_step(|st: &mut DisplayFeedbackState, d, _| st.cal_date = d)
                .build(&ui_cx)
                .w(280.0),
        )
        .child(
            Carousel::new("d-car", s.carousel_idx, vec![text("Slide 1"), text("Slide 2"), text("Slide 3")])
                .height(90.0)
                .on_change(|st: &mut DisplayFeedbackState, idx, _| st.carousel_idx = idx)
                .build(&ui_cx)
                .w(240.0),
        )
        .child(
            Timeline::new(vec![
                TimelineItem::new("Created").color(TimelineColor::Green),
                TimelineItem::new("Verified").color(TimelineColor::Blue),
            ])
            .pending("Deploying...")
            .build(&ui_cx)
            .grow(1.0),
        )
        .child(Empty::new().key("d-empty").simple(true).build(&ui_cx).w(120.0));

    // Table (sort cycle Ascend -> Descend -> None, sel-all, row sel, pager) + Tree (tri-state cascade)
    let table = Table::new(
        "d-tbl",
        vec![
            TableColumn::text("id", "ID", ColumnWidth::Fixed(80.0), |r: &OrderRow| r.id.into()),
            TableColumn::text("name", "Service", ColumnWidth::Flex(1.0), |r: &OrderRow| r.name.into()).sortable(true),
        ],
        &TABLE_ROWS,
        |r| r.id.into(),
    )
    .row_selection(&s.tbl_sel)
    .sort_opt(s.tbl_sort)
    .pagination(s.tbl_page, 10, 95)
    .on_sort(|st: &mut DisplayFeedbackState, col_k, _| {
        let k = if col_k == "name" { "name" } else { "id" };
        st.tbl_sort = match st.tbl_sort {
            None => Some((k, SortOrder::Ascend)),
            Some((_, SortOrder::Ascend)) => Some((k, SortOrder::Descend)),
            Some((_, SortOrder::Descend)) => None,
        };
    })
    .on_toggle_all(|st: &mut DisplayFeedbackState, _| {
        if st.tbl_sel.len() == TABLE_ROWS.len() {
            st.tbl_sel.clear();
        } else {
            st.tbl_sel = TABLE_ROWS.iter().map(|r| r.id.to_owned()).collect();
        }
    })
    .on_toggle_row(|st: &mut DisplayFeedbackState, rk, _| {
        if let Some(p) = st.tbl_sel.iter().position(|x| x == rk) {
            st.tbl_sel.remove(p);
        } else {
            st.tbl_sel.push(rk.to_owned());
        }
    })
    .on_page_change(|st: &mut DisplayFeedbackState, p, _| st.tbl_page = p)
    .build(&ui_cx);

    let tree = Tree::new("d-tree", tree_data())
        .checkable(true)
        .directory(true)
        .expanded(s.tree_exp.clone())
        .checked(s.tree_chk.clone())
        .on_expand(|st: &mut DisplayFeedbackState, k, _| {
            if let Some(p) = st.tree_exp.iter().position(|x| x == k) {
                st.tree_exp.remove(p);
            } else {
                st.tree_exp.push(k.to_owned());
            }
        })
        .on_select(|st: &mut DisplayFeedbackState, k, _| st.tree_sel = Some(k.to_owned()))
        .on_check(|st: &mut DisplayFeedbackState, k, _| {
            toggle_tree_node_checked(&tree_data(), k, &mut st.tree_chk);
        })
        .build(&ui_cx);

    // AntImage, Tooltip, Popover, Tour + Feedback (Alert, Modal, Drawer, Popconfirm, Progress, ResultView, Skeleton, Spin, Watermark) + Other (Affix, BorderBeam)
    let popups_row = row()
        .gap(12.0)
        .center_y()
        .child(
            AntImage::new("d-img", "Architecture")
                .size(90.0, 54.0)
                .preview_open(s.img_open, s.img_zoom)
                .on_open(|st: &mut DisplayFeedbackState| st.img_open = true)
                .on_close(|st: &mut DisplayFeedbackState, _| st.img_open = false)
                .on_zoom(|st: &mut DisplayFeedbackState, z, _| st.img_zoom = z)
                .build(&ui_cx),
        )
        .child(Tooltip::new("d-tip", "GPU rendered", Button::new("Hover").build(&ui_cx)).open(true).build(&ui_cx))
        .child(
            Popover::new(
                "d-pop",
                Button::new("Popover").key("d-pop-btn").on_press(|st: &mut DisplayFeedbackState| st.popover_open = !st.popover_open).build(&ui_cx),
                text("Popover details"),
            )
            .title("Details")
            .open(s.popover_open)
            .on_close(|st: &mut DisplayFeedbackState, _| st.popover_open = false)
            .build(&ui_cx),
        )
        .child(
            Popconfirm::new(
                "f-pc",
                s.popconfirm_open,
                "Delete cluster?",
                Button::new("Delete").key("f-pc-btn").danger(true).on_press(|st: &mut DisplayFeedbackState| st.popconfirm_open = true).build(&ui_cx),
            )
            .description("Irreversible action")
            .on_cancel(|st: &mut DisplayFeedbackState, _| st.popconfirm_open = false)
            .on_confirm(|st: &mut DisplayFeedbackState, _| {
                st.popconfirmed += 1;
                st.popconfirm_open = false;
            })
            .build(&ui_cx),
        )
        .child(Button::new("Open Modal").key("f-modal-btn").primary().on_press(|st: &mut DisplayFeedbackState| st.modal_open = true).build(&ui_cx))
        .child(Button::new("Open Drawer").key("f-drawer-btn").on_press(|st: &mut DisplayFeedbackState| st.drawer_open = true).build(&ui_cx))
        .child(
            Button::new("Start Tour")
                .key("d-tour-btn")
                .on_press(|st: &mut DisplayFeedbackState| {
                    st.tour_open = true;
                    st.tour_step = 0;
                })
                .build(&ui_cx),
        );

    let feedback_widgets = col()
        .w_full()
        .gap(8.0)
        .children(s.alert_open.then(|| {
            Alert::new("Cluster healthy")
                .key("f-alert")
                .success()
                .show_icon(true)
                .on_close(|st: &mut DisplayFeedbackState, _| st.alert_open = false)
                .build(&ui_cx)
        }))
        .child(
            row()
                .gap(16.0)
                .center_y()
                .child(Progress::new(100.0).key("f-prog-ok").build(&ui_cx).w(160.0))
                .child(Progress::new(45.0).progress_type(ProgressType::Circle).size(64.0).status(ProgressStatus::Exception).build(&ui_cx))
                .child(Progress::new(75.0).progress_type(ProgressType::Dashboard).size(64.0).build(&ui_cx))
                .child(Spin::new().key("f-spin").tip("Loading").build(&ui_cx)),
        )
        .child(Skeleton::new().key("f-skel").loading(s.skeleton_loading).avatar(true).rows(2).child(text("Loaded body")).build(&ui_cx))
        .child(
            Watermark::new(
                "Ant Design",
                BorderBeam::new(Affix::new(ResultView::new(ResultStatus::Forbidden403, "403").build(&ui_cx)).affixed(true).build(&ui_cx))
                    .key("o-beam")
                    .build(&ui_cx),
            )
            .key("f-wm")
            .build(&ui_cx),
        );

    let _ = Modal::new("f-modal", s.modal_open, "Confirm Release", text("Ship v6.7.0?"))
        .focus_return("f-modal-btn")
        .on_cancel(|st: &mut DisplayFeedbackState, _| st.modal_open = false)
        .on_ok(|st: &mut DisplayFeedbackState, _| st.modal_open = false)
        .build(&ui_cx);

    let _ = Drawer::new("f-drawer", s.drawer_open, "Inspector", text("Drawer payload"))
        .on_close(|st: &mut DisplayFeedbackState, _| st.drawer_open = false)
        .build(&ui_cx);

    let _ = Tour::new(
        "d-tour",
        s.tour_open,
        s.tour_step,
        vec![
            TourStep::new("Step 1", "Metrics").target("d-stat"),
            TourStep::new("Step 2", "Table").target("d-tbl"),
        ],
    )
    .on_step(|st: &mut DisplayFeedbackState, idx, _| st.tour_step = idx)
    .on_close(|st: &mut DisplayFeedbackState, _| st.tour_open = false)
    .build(&ui_cx);

    let page = col()
        .w(1100.0)
        .padding(12.0)
        .gap(8.0)
        .child(badges_tags)
        .child(stats_qr)
        .child(card_section)
        .child(collapse_and_lists)
        .child(cal_carousel)
        .child(table)
        .child(tree)
        .child(popups_row)
        .child(feedback_widgets);

    AntApp::new(page).build(&ui_cx)
}

#[test]
fn gate2_all_data_display_feedback_and_other_components_headless_interactions() {
    let app = App::new(AppSpec::new("gate2-df", (1280.0, 2200.0), init_df, view_df));
    let mut rt = app.headless_runtime((1280.0, 2200.0), Env::new(false, 1.0));
    rt.frame(0.0);
    assert!(rt.duplicate_keys().is_empty(), "dups: {:?}", rt.duplicate_keys());

    // 1. Tag close, CheckableTag toggle, Segmented, QrCode refresh, Collapse, Calendar, Carousel
    rt.click("d-tag-close");
    rt.click("d-chk-tag");
    rt.click("d-seg/list");
    rt.click("d-qr-exp/refresh");
    rt.click("d-col/hdr-p2");
    rt.click("d-cal/d-20");
    rt.click("d-car/next");
    rt.frame(0.016);
    assert!(!rt.state.tag_open);
    assert!(rt.state.chk_tag);
    assert_eq!(rt.state.seg_val, "list");
    assert_eq!(rt.state.qr_refreshes, 1);
    assert!(rt.state.collapse_keys.contains(&"p2".to_owned()));
    assert_eq!(rt.state.cal_date, CalendarDate::new(2026, 12, 20));
    assert_eq!(rt.state.carousel_idx, 1);

    // 2. Table: sort cycle Ascend -> Descend -> None, sel-all toggle, row checkbox, pagination
    rt.click("d-tbl/col-name");
    rt.frame(0.016);
    assert_eq!(rt.state.tbl_sort, Some(("name", SortOrder::Ascend)));
    rt.click("d-tbl/col-name");
    rt.frame(0.016);
    assert_eq!(rt.state.tbl_sort, Some(("name", SortOrder::Descend)));
    rt.click("d-tbl/col-name");
    rt.frame(0.016);
    assert!(rt.state.tbl_sort.is_none());

    rt.click("d-tbl/sel-all");
    rt.frame(0.016);
    assert_eq!(rt.state.tbl_sel.len(), 2);
    rt.click("d-tbl/sel-r1");
    rt.frame(0.016);
    assert_eq!(rt.state.tbl_sel, vec!["r2".to_owned()]);
    rt.click("d-tbl/sel-all");
    rt.frame(0.016);
    assert_eq!(rt.state.tbl_sel.len(), 2);
    rt.click("d-tbl/sel-all");
    rt.frame(0.016);
    assert!(rt.state.tbl_sel.is_empty());

    rt.click("d-tbl/pager/jump-next");
    rt.frame(0.016);
    assert_eq!(rt.state.tbl_page, 6);

    // 3. Tree: expand -> leaf check -> parent indeterminate -> parent cascade check all -> uncheck all
    rt.click("d-tree/exp-root");
    rt.frame(0.016);
    assert!(rt.state.tree_exp.contains(&"root".to_owned()));
    rt.click("d-tree/chk-a");
    rt.frame(0.016);
    assert_eq!(compute_node_check_state(&tree_data()[0], &rt.state.tree_chk), (false, true));
    rt.click("d-tree/chk-root");
    rt.frame(0.016);
    assert_eq!(compute_node_check_state(&tree_data()[0], &rt.state.tree_chk), (true, false));
    rt.click("d-tree/chk-root");
    rt.frame(0.016);
    assert!(rt.state.tree_chk.is_empty());

    // 4. AntImage lightbox zoom + close, Popover scrim dismiss, Popconfirm No/Yes, Tour Next->Prev->Next->Finish
    rt.click("d-img/thumb");
    rt.frame(0.016);
    assert!(rt.state.img_open);
    rt.click("d-img/zin");
    rt.frame(0.016);
    assert!((rt.state.img_zoom - 1.25).abs() < 0.01);
    rt.key(KeyEvent::from(Key::Escape));
    rt.frame(0.016);
    assert!(!rt.state.img_open);

    rt.click("d-pop-btn");
    rt.frame(0.016);
    assert!(rt.state.popover_open);
    rt.click("d-pop/scrim");
    rt.frame(0.016);
    assert!(!rt.state.popover_open);

    rt.click("f-pc-btn");
    rt.frame(0.016);
    assert!(rt.state.popconfirm_open);
    rt.click("f-pc/no");
    rt.frame(0.016);
    assert!(!rt.state.popconfirm_open && rt.state.popconfirmed == 0);
    rt.click("f-pc-btn");
    rt.frame(0.016);
    rt.click("f-pc/yes");
    rt.frame(0.016);
    assert!(!rt.state.popconfirm_open && rt.state.popconfirmed == 1);

    rt.click("d-tour-btn");
    rt.frame(0.016);
    assert!(rt.state.tour_open && rt.state.tour_step == 0);
    rt.click("d-tour/next");
    rt.frame(0.016);
    assert_eq!(rt.state.tour_step, 1);
    rt.click("d-tour/prev");
    rt.frame(0.016);
    assert_eq!(rt.state.tour_step, 0);
    rt.click("d-tour/next");
    rt.frame(0.016);
    rt.click("d-tour/next"); // Finish on last step
    rt.frame(0.016);
    assert!(!rt.state.tour_open);

    // 5. Alert close, MessageState & NotificationState dismiss, Modal (Escape + scrim + focus_return), Drawer (Escape + scrim)
    rt.click("f-alert-close");
    rt.click("antd-msg-1");
    rt.click("antd-notif-close-1");
    rt.frame(0.016);
    assert!(!rt.state.alert_open);
    assert!(rt.state.messages.items.is_empty());
    assert!(rt.state.notifications.items.is_empty());

    rt.click("f-modal-btn");
    rt.frame(0.35);
    assert!(rt.state.modal_open);
    rt.key(KeyEvent::from(Key::Tab));
    rt.frame(0.016);
    rt.key(KeyEvent::from(Key::Escape));
    rt.frame(0.35);
    assert!(!rt.state.modal_open);
    // Verify focus_return restored focus to "f-modal-btn": pressing Enter triggers "f-modal-btn" again!
    rt.key(KeyEvent::from(Key::Enter));
    rt.frame(0.016);
    assert!(rt.state.modal_open, "Modal must restore focus to trigger via focus_return");
    rt.pointer_down(8.0, 8.0);
    rt.pointer_up(8.0, 8.0);
    rt.frame(0.016);
    assert!(!rt.state.modal_open, "Modal mask click must dismiss");

    rt.click("f-drawer-btn");
    rt.frame(0.016);
    assert!(rt.state.drawer_open);
    rt.key(KeyEvent::from(Key::Escape));
    rt.frame(0.016);
    assert!(!rt.state.drawer_open);

    rt.click("f-drawer-btn");
    rt.frame(0.016);
    rt.pointer_down(8.0, 8.0);
    rt.pointer_up(8.0, 8.0);
    rt.frame(0.016);
    assert!(!rt.state.drawer_open, "Drawer scrim click must dismiss");
    assert!(rt.duplicate_keys().is_empty());
}
