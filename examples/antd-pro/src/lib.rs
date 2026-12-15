//! Ant Design Pro Enterprise Admin Console (`antd-pro`).

#![forbid(unsafe_code)]

pub mod crud_table;
pub mod dashboard;
pub mod wizard;

use std::rc::Rc;

use antd_rune::icons;
use antd_rune::prelude::*;
use rune::{AppSpec, Color, Cursor, Cx, El, ScrollSpec, TextEdit, col, el, row, text};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProRoute {
    Dashboard,
    WorkOrders,
    ReleaseWizard,
}

#[derive(Clone, Debug)]
pub struct WorkOrder {
    pub id: String,
    pub title: String,
    pub service: String,
    pub priority: String,
    pub status: BadgeStatus,
    pub status_label: String,
    pub owner: String,
    pub sla_pct: f32,
    pub created_at: String,
}

pub struct ProState {
    pub route: ProRoute,
    pub sider_collapsed: bool,
    pub dark: bool,
    pub compact: bool,
    pub density: DensityProfile,
    pub locale: AntLocale,
    pub store: WidgetStore,
    pub host: Rc<dyn DesktopHost>,
    pub user_menu_open: bool,
    pub messages: MessageState,
    pub notifications: NotificationState,

    // Dashboard
    pub selected_day: CalendarDate,
    pub timeframe: String,
    pub split_ratio: f32,

    // CRUD Table
    pub orders: Vec<WorkOrder>,
    pub next_order_num: usize,
    pub search: TextEdit,
    pub status_filter: String,
    pub priority_filter: Option<String>,
    pub priority_open: bool,
    pub sort: Option<(&'static str, SortOrder)>,
    pub selected_rows: Vec<String>,
    pub page: usize,
    pub modal_open: bool,
    pub new_title: TextEdit,
    pub new_service: Option<String>,
    pub new_service_open: bool,
    pub new_priority: String,
    pub title_error: Option<String>,
    pub drawer_order_id: Option<String>,
    pub delete_confirm_id: Option<String>,

    // Wizard
    pub wizard_step: usize,
    pub release_tag: TextEdit,
    pub region_path: Vec<String>,
    pub region_open: bool,
    pub topology_val: Option<String>,
    pub topology_open: bool,
    pub topology_expanded: Vec<String>,
    pub win_start: Option<CalendarDate>,
    pub win_end: Option<CalendarDate>,
    pub win_view: CalendarDate,
    pub win_open: bool,
    pub canary_transfer: TransferState,
    pub rollout_pct: f32,
    pub auto_rollback: bool,
    pub manifest_files: Vec<UploadFile>,
}

impl ProState {
    pub fn theme(&self) -> AntTheme {
        let density = if self.compact && !self.density.is_compact() {
            DensityProfile::Compact
        } else {
            self.density
        };
        ConfigProvider::new()
            .primary(PresetColor::Blue.seed())
            .dark(self.dark)
            .density(density)
            .resolve()
    }
}

pub fn init_state() -> ProState {
    ProState {
        route: ProRoute::Dashboard,
        sider_collapsed: false,
        dark: false,
        compact: false,
        density: DensityProfile::Standard,
        locale: AntLocale::en_us(),
        store: WidgetStore::new(),
        host: Rc::new(antd_rune::NoopHost),
        user_menu_open: false,
        messages: MessageState::default(),
        notifications: NotificationState::default(),

        selected_day: CalendarDate::new(2026, 12, 12),
        timeframe: "24h".into(),
        split_ratio: 0.44,

        orders: vec![
            WorkOrder {
                id: "WO-1042".into(),
                title: "Scale GPU Render Worker Pool".into(),
                service: "gpu-scheduler".into(),
                priority: "P0".into(),
                status: BadgeStatus::Processing,
                status_label: "Running".into(),
                owner: "Alice".into(),
                sla_pct: 99.8,
                created_at: "10:15 UTC".into(),
            },
            WorkOrder {
                id: "WO-1041".into(),
                title: "Rotate Edge Ingress mTLS Certificates".into(),
                service: "api-gateway".into(),
                priority: "P1".into(),
                status: BadgeStatus::Success,
                status_label: "Resolved".into(),
                owner: "Bob".into(),
                sla_pct: 100.0,
                created_at: "08:30 UTC".into(),
            },
            WorkOrder {
                id: "WO-1040".into(),
                title: "Audit Session Token Signing Key".into(),
                service: "auth-core".into(),
                priority: "P1".into(),
                status: BadgeStatus::Warning,
                status_label: "Pending".into(),
                owner: "Carol".into(),
                sla_pct: 97.4,
                created_at: "Yesterday".into(),
            },
            WorkOrder {
                id: "WO-1039".into(),
                title: "Warm Read-Replica Index Snapshots".into(),
                service: "api-gateway".into(),
                priority: "P2".into(),
                status: BadgeStatus::Success,
                status_label: "Resolved".into(),
                owner: "Dave".into(),
                sla_pct: 99.5,
                created_at: "2d ago".into(),
            },
        ],
        next_order_num: 1043,
        search: TextEdit::default(),
        status_filter: "All".into(),
        priority_filter: None,
        priority_open: false,
        sort: None,
        selected_rows: Vec::new(),
        page: 1,
        modal_open: false,
        new_title: TextEdit::default(),
        new_service: Some("api-gateway".into()),
        new_service_open: false,
        new_priority: "P1".into(),
        title_error: None,
        drawer_order_id: None,
        delete_confirm_id: None,

        wizard_step: 0,
        release_tag: TextEdit::new("v6.13.0-canary"),
        region_path: vec!["cn".into(), "hz".into(), "prod-a".into()],
        region_open: false,
        topology_val: Some("gateway".into()),
        topology_open: false,
        topology_expanded: vec!["mesh".into()],
        win_start: Some(CalendarDate::new(2026, 12, 12)),
        win_end: Some(CalendarDate::new(2026, 12, 14)),
        win_view: CalendarDate::new(2026, 12, 1),
        win_open: false,
        canary_transfer: TransferState {
            target_keys: vec!["node-01".into(), "node-02".into()],
            left_checked: Vec::new(),
            right_checked: Vec::new(),
        },
        rollout_pct: 25.0,
        auto_rollback: true,
        manifest_files: vec![UploadFile {
            uid: "m1".into(),
            name: "release-manifest-v6.13.yaml".into(),
            status: UploadStatus::Done,
        }],
    }
}

pub fn view(s: &ProState, cx: &mut Cx<ProState>) -> El {
    let theme = s.theme().with_viewport(cx.window_size().0);
    let scr = theme.screens();
    let collapsed = s.sider_collapsed || !scr.lg;
    configure_cx(cx, &theme);
    let ui_ctx = UiCtx::new(
        theme,
        s.locale.clone(),
        s.store.clone(),
        Rc::clone(&s.host),
    );
    let ui = &ui_ctx;
    let theme = ui.theme();

    s.messages.render(ui, |st: &mut ProState, id| st.messages.dismiss(id));
    s.notifications
        .render(ui, |st: &mut ProState, id| st.notifications.dismiss(id));

    let route_key = match s.route {
        ProRoute::Dashboard => "dashboard",
        ProRoute::WorkOrders => "orders",
        ProRoute::ReleaseWizard => "wizard",
    };
    let route_label = match s.route {
        ProRoute::Dashboard => "Operations Overview",
        ProRoute::WorkOrders => "Work Orders",
        ProRoute::ReleaseWizard => "Release Wizard",
    };

    let logo = row()
        .w_full()
        .h(58.0)
        .px(if collapsed { 12.0 } else { 18.0 })
        .gap(10.0)
        .center_y()
        .child(
            el().w(28.0)
                .h(28.0)
                .radius(6.0)
                .fill(theme.primary.base)
                .center()
                .child(text("P").font(theme.font_lg_strong()).color(Color::WHITE)),
        )
        .children((!collapsed).then(|| {
            text("Ant Design Pro")
                .font(theme.font_lg_strong())
                .color(theme.color_text_light_solid)
        }));

    let sider = Sider::new("pro-sider")
        .width(220.0)
        .collapsed_width(68.0)
        .collapsed(collapsed)
        .collapsible(scr.lg)
        .sider_theme(SiderTheme::Dark)
        .on_collapse(|st: &mut ProState| st.sider_collapsed = !st.sider_collapsed)
        .child(logo)
        .child(
            Menu::new(
                "pro-nav-menu",
                vec![
                    MenuItem::new("dashboard", "Dashboard").icon(&icons::DASHBOARD),
                    MenuItem::new("orders", "Work Orders").icon(&icons::TABLE_ICON).badge(format!("{}", s.orders.len())),
                    MenuItem::new("wizard", "Release Wizard").icon(&icons::SETTING),
                ],
            )
            .menu_theme(MenuTheme::Dark)
            .inline_collapsed(collapsed)
            .selected(route_key)
            .on_select(|st: &mut ProState, k, _| {
                st.route = match k {
                    "orders" => ProRoute::WorkOrders,
                    "wizard" => ProRoute::ReleaseWizard,
                    _ => ProRoute::Dashboard,
                };
            })
            .build(ui),
        )
        .build(ui);

    let header = Header::new()
        .key("pro-header")
        .height(56.0)
        .child(
            row()
                .w_full()
                .justify_between()
                .center_y()
                .child(
                    Breadcrumb::new()
                        .item(BreadcrumbItem::new("Console").icon(&icons::HOME))
                        .item(BreadcrumbItem::new(route_label))
                        .build(ui),
                )
                .child(
                    row()
                        .gap(14.0)
                        .center_y()
                        .child(
                            Button::new(if antd_rune::locale::is_zh_cn_tag(s.locale.lang_tag()) {
                                "中文"
                            } else {
                                "EN"
                            })
                            .key("pro-locale-btn")
                            .size(ComponentSize::Small)
                            .on_press(|st: &mut ProState| {
                                if antd_rune::locale::is_zh_cn_tag(st.locale.lang_tag()) {
                                    st.locale = AntLocale::en_us();
                                } else {
                                    st.locale = AntLocale::zh_cn();
                                }
                            })
                            .build(ui),
                        )
                        .child(
                            row()
                                .gap(6.0)
                                .center_y()
                                .child(text("Dark").font(theme.font_sm()).color(theme.color_text_secondary))
                                .child(
                                    Switch::new("pro-dark-sw", s.dark)
                                        .small(true)
                                        .label("Dark Mode")
                                        .on_change(|st: &mut ProState| st.dark = !st.dark)
                                        .build(ui),
                                ),
                        )
                        .child(
                            row()
                                .gap(6.0)
                                .center_y()
                                .child(text("Compact").font(theme.font_sm()).color(theme.color_text_secondary))
                                .child(
                                    Switch::new("pro-compact-sw", s.compact)
                                        .small(true)
                                        .label("Compact Mode")
                                        .on_change(|st: &mut ProState| {
                                            st.compact = !st.compact;
                                            st.density = if st.compact {
                                                DensityProfile::Compact
                                            } else {
                                                DensityProfile::Standard
                                            };
                                        })
                                        .build(ui),
                                ),
                        )
                        .child(
                            Badge::count(
                                (s.notifications.items.len() as u32).max(2),
                                Button::icon_only(&icons::BELL)
                                    .key("pro-bell-btn")
                                    .text_btn()
                                    .on_press(|st: &mut ProState| {
                                        st.notifications.open(
                                            NoticeKind::Info,
                                            "Cluster Telemetry Digest",
                                            "All 3 production zones are operating within target latency.",
                                        );
                                    })
                                    .build(ui),
                            )
                            .build(ui),
                        )
                        .child(
                            Dropdown::new(
                                "pro-user-dd",
                                row()
                                    .key("pro-user-trig")
                                    .role("button")
                                    .gap(8.0)
                                    .center_y()
                                    .cursor(Cursor::Pointer)
                                    .on_press(|st: &mut ProState| st.user_menu_open = !st.user_menu_open)
                                    .child(Avatar::text("AZ").size(AvatarSize::Small).bg(theme.primary.base).build(ui))
                                    .children(scr.md.then(|| text("Alice Zhang").font(theme.font_base()).color(theme.color_text))),
                                vec![
                                    DropdownItem::new("profile", "Operator Profile").icon(&icons::USER),
                                    DropdownItem::new("audit", "Audit Log").icon(&icons::FILE_TEXT),
                                    DropdownItem::new("logout", "Sign Out").danger(true).divider_before(),
                                ],
                            )
                            .open(s.user_menu_open)
                            .trigger(DropdownTrigger::Click)
                            .on_close(|st: &mut ProState, _| st.user_menu_open = false)
                            .on_select(|st: &mut ProState, k, _| st.messages.info(format!("Account action: {k}")))
                            .build(ui),
                        ),
                ),
        )
        .build(ui);

    let route_body = match s.route {
        ProRoute::Dashboard => dashboard::view(s, ui),
        ProRoute::WorkOrders => crud_table::view(s, ui),
        ProRoute::ReleaseWizard => wizard::view(s, ui),
    };

    let scroll_area = col()
        .key("pro-scroll")
        .w_full()
        .min_w(0.0)
        .grow(1.0)
        .min_h(0.0)
        .padding(if scr.is_mobile() { 12.0 } else { 20.0 })
        .scroll(ScrollSpec { stick_bottom: false })
        .child(route_body);

    let main_shell = Layout::new()
        .key("pro-shell")
        .has_sider(true)
        .child(sider)
        .child(
            Layout::new()
                .child(header)
                .child(Content::new().padding(0.0).child(scroll_area).build(ui))
                .build(ui),
        )
        .build(ui);

    AntApp::new(main_shell).build(ui)
}

pub static SCENES: &[(&str, fn(&mut ProState))] = &[
    ("dashboard", |s| s.route = ProRoute::Dashboard),
    ("table", |s| s.route = ProRoute::WorkOrders),
    ("modal", |s| {
        s.route = ProRoute::WorkOrders;
        s.modal_open = true;
    }),
    ("drawer", |s| {
        s.route = ProRoute::WorkOrders;
        s.drawer_order_id = Some("WO-1042".into());
    }),
    ("wizard", |s| s.route = ProRoute::ReleaseWizard),
];

pub fn build_app() -> rune::App<ProState> {
    rune::text::set_language(Some("zh-CN"));
    rune::App::new(AppSpec {
        scenes: SCENES,
        families: default_font_families(),
        poll: Some(|st, now, tx| st.messages.tick(now, tx) | st.notifications.tick(now, tx)),
        ..AppSpec::new("Ant Design Pro — Enterprise Console", (1280.0, 820.0), init_state, view)
    })
    .font_smoothing(default_font_smoothing())
    .script_fallback(*b"Hani", "Microsoft YaHei, PingFang SC, Noto Sans CJK SC")
}
