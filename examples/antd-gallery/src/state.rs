//! Reactive state model and `--scene` presets for the 1:1 Ant Design v6 Documentation Site.

use antd_rune::prelude::*;
use rune::TextEdit;

/// Top-level site section (`设计` vs `组件`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TopNavMode {
    Design,
    #[default]
    Components,
}

/// Full reactive state owned by the Ant Design v6 Documentation & Component Overview site.
pub struct GalleryState {
    // Global ConfigProvider & Navbar controls
    pub dark: bool,
    pub compact: bool,
    pub preset: PresetColor,
    pub size: ComponentSize,
    pub border_radius: f32,
    pub version: String,
    pub version_open: bool,

    // Site navigation (`设计` / `组件`, active spec slug, active component slug)
    pub top_mode: TopNavMode,
    pub active_spec: String,
    pub active_doc: String,
    pub search: TextEdit,
    pub search_popup_open: bool,
    pub overview_search: TextEdit,
    pub active_anchor: String,
    pub expanded_code: Vec<String>,
    pub mobile_nav_open: bool,

    // Button doc page interactive demos
    pub btn_icon_pos: String,
    pub btn_size_demo: ComponentSize,
    pub button_loading: bool,
    pub btn_disabled_demo: bool,
    pub copied_count: usize,

    // General, Layout & Navigation demo states
    pub float_group_open: bool,
    pub float_shape_square: bool,
    pub split_ratio: f32,
    pub grid_gutter: f32,
    pub space_size: String,
    pub sider_collapsed: bool,
    pub menu_open_keys: Vec<String>,
    pub inline_menu_selected: String,
    pub horiz_menu_selected: String,
    pub dropdown_open: bool,
    pub dropdown_btn_open: bool,
    pub page: usize,
    pub page_simple: usize,
    pub step: usize,
    pub active_tab: String,
    pub card_tab: String,
    pub editable_tabs: Vec<(String, String)>,
    pub next_tab_idx: usize,

    // Data Entry demo states
    pub text_input: TextEdit,
    pub variant_input: TextEdit,
    pub password_input: TextEdit,
    pub password_visible: bool,
    pub search_input: TextEdit,
    pub search_query_count: usize,
    pub textarea: TextEdit,
    pub otp: TextEdit,
    pub number_val: f64,
    pub checked_list: Vec<String>,
    pub indeterminate: bool,
    pub single_checked: bool,
    pub radio_val: String,
    pub switch_on: bool,
    pub switch_small_on: bool,
    pub slider_val: f32,
    pub rate_val: f32,
    pub select_open: bool,
    pub select_search: TextEdit,
    pub select_val: Option<String>,
    pub multi_sel_open: bool,
    pub multi_sel_vals: Vec<String>,
    pub auto_edit: TextEdit,
    pub auto_open: bool,
    pub cascader_open: bool,
    pub cascader_path: Vec<String>,
    pub tree_sel_open: bool,
    pub tree_sel_val: Option<String>,
    pub tree_sel_expanded: Vec<String>,
    pub date_val: Option<CalendarDate>,
    pub date_view: CalendarDate,
    pub date_open: bool,
    pub range_start: Option<CalendarDate>,
    pub range_end: Option<CalendarDate>,
    pub range_view: CalendarDate,
    pub range_open: bool,
    pub time_val: Option<TimeValue>,
    pub time_open: bool,
    pub picked_color: rune::Color,
    pub color_open: bool,
    pub color_hex_edit: TextEdit,
    pub mentions_edit: TextEdit,
    pub transfer: TransferState,
    pub upload_files: Vec<UploadFile>,
    pub form_layout: FormLayout,
    pub form_name: TextEdit,
    pub form_desc: TextEdit,
    pub form_error: Option<String>,

    // Data Display demo states
    pub badge_count: u32,
    pub badge_dot_on: bool,
    pub tag_selected: Vec<String>,
    pub dynamic_tags: Vec<String>,
    pub card_loading: bool,
    pub collapse_keys: Vec<String>,
    pub segmented_val: String,
    pub table_sort: Option<(&'static str, SortOrder)>,
    pub table_selected: Vec<String>,
    pub table_page: usize,
    pub table_bordered: bool,
    pub tree_expanded: Vec<String>,
    pub tree_selected: Option<String>,
    pub tree_checked: Vec<String>,
    pub calendar_date: CalendarDate,
    pub carousel_idx: usize,
    pub image_preview: bool,
    pub image_zoom: f32,
    pub tooltip_open: bool,
    pub popover_open: bool,
    pub qr_status: QrStatus,
    pub tour_open: bool,
    pub tour_step: usize,

    // Feedback & Other demo states
    pub alert_visible: bool,
    pub modal_open: bool,
    pub confirm_modal_open: bool,
    pub drawer_open: bool,
    pub drawer_placement: DrawerPlacement,
    pub popconfirm_open: bool,
    pub messages: MessageState,
    pub notifications: NotificationState,
    pub progress_pct: f32,
    pub result_status: ResultStatus,
    pub spin_active: bool,
    pub skeleton_loading: bool,
    pub affixed: bool,
}

impl GalleryState {
    pub fn theme(&self) -> AntTheme {
        let mut algos = Vec::new();
        if self.dark {
            algos.push(ThemeAlgorithm::Dark);
        }
        if self.compact {
            algos.push(ThemeAlgorithm::Compact);
        }
        if algos.is_empty() {
            algos.push(ThemeAlgorithm::Default);
        }
        ConfigProvider::new()
            .primary(self.preset.seed())
            .algorithms(algos)
            .border_radius(self.border_radius)
            .component_size(self.size)
            .resolve()
    }

    pub fn open_doc(&mut self, slug: &str) {
        self.top_mode = TopNavMode::Components;
        self.active_doc = slug.to_owned();
        self.active_anchor = "when-to-use".into();
        self.search_popup_open = false;
        self.mobile_nav_open = false;
    }

    pub fn open_spec(&mut self, slug: &str) {
        self.top_mode = TopNavMode::Design;
        self.active_spec = slug.to_owned();
        self.search_popup_open = false;
        self.mobile_nav_open = false;
    }

    pub fn toggle_code(&mut self, id: &str) {
        if let Some(pos) = self.expanded_code.iter().position(|x| x == id) {
            self.expanded_code.remove(pos);
        } else {
            self.expanded_code.push(id.to_owned());
        }
    }
}

pub fn init_state() -> GalleryState {
    GalleryState {
        dark: false,
        compact: false,
        preset: PresetColor::Blue,
        size: ComponentSize::Middle,
        border_radius: 6.0,
        version: "6.7.0".into(),
        version_open: false,

        top_mode: TopNavMode::Components,
        active_spec: "introduce".into(),
        active_doc: "overview".into(),
        search: TextEdit::default(),
        search_popup_open: false,
        overview_search: TextEdit::default(),
        active_anchor: "when-to-use".into(),
        expanded_code: Vec::new(),
        mobile_nav_open: false,

        btn_icon_pos: "end".into(),
        btn_size_demo: ComponentSize::Large,
        button_loading: false,
        btn_disabled_demo: true,
        copied_count: 0,

        float_group_open: false,
        float_shape_square: false,
        split_ratio: 0.45,
        grid_gutter: 12.0,
        space_size: "Middle".into(),
        sider_collapsed: false,
        menu_open_keys: vec!["sub-nav".into()],
        inline_menu_selected: "mail".into(),
        horiz_menu_selected: "overview".into(),
        dropdown_open: false,
        dropdown_btn_open: false,
        page: 2,
        page_simple: 1,
        step: 1,
        active_tab: "tab-1".into(),
        card_tab: "tab-1".into(),
        editable_tabs: vec![
            ("et-1".into(), "Tab 1".into()),
            ("et-2".into(), "Tab 2".into()),
            ("et-3".into(), "Tab 3".into()),
        ],
        next_tab_idx: 4,

        text_input: TextEdit::new("Ant Design"),
        variant_input: TextEdit::new("Filled / Underlined"),
        password_input: TextEdit::new("rune-secret"),
        password_visible: false,
        search_input: TextEdit::default(),
        search_query_count: 0,
        textarea: TextEdit::new("Enterprise-class UI design language for native GPU interfaces."),
        otp: TextEdit::new("482910"),
        number_val: 42.0,
        checked_list: vec!["Apple".into(), "Orange".into()],
        indeterminate: true,
        single_checked: true,
        radio_val: "Hangzhou".into(),
        switch_on: true,
        switch_small_on: false,
        slider_val: 64.0,
        rate_val: 4.5,
        select_open: false,
        select_search: TextEdit::default(),
        select_val: Some("lucy".into()),
        multi_sel_open: false,
        multi_sel_vals: vec!["tokens".into(), "a11y".into()],
        auto_edit: TextEdit::default(),
        auto_open: false,
        cascader_open: false,
        cascader_path: vec!["zhejiang".into(), "hangzhou".into(), "xihu".into()],
        tree_sel_open: false,
        tree_sel_val: Some("leaf-tokens".into()),
        tree_sel_expanded: vec!["root".into()],
        date_val: Some(CalendarDate::new(2026, 12, 12)),
        date_view: CalendarDate::new(2026, 12, 1),
        date_open: false,
        range_start: Some(CalendarDate::new(2026, 12, 10)),
        range_end: Some(CalendarDate::new(2026, 12, 18)),
        range_view: CalendarDate::new(2026, 12, 1),
        range_open: false,
        time_val: Some(TimeValue::new(14, 30, 0)),
        time_open: false,
        picked_color: PresetColor::Blue.seed(),
        color_open: false,
        color_hex_edit: TextEdit::new("#1677FF"),
        mentions_edit: TextEdit::new("Hello @afc163 "),
        transfer: TransferState {
            target_keys: vec!["k3".into()],
            left_checked: vec!["k1".into()],
            right_checked: Vec::new(),
        },
        upload_files: vec![
            UploadFile {
                uid: "f1".into(),
                name: "design-tokens-v6.json".into(),
                status: UploadStatus::Done,
            },
            UploadFile {
                uid: "f2".into(),
                name: "gpu-pipeline.svg".into(),
                status: UploadStatus::Uploading(72),
            },
        ],
        form_layout: FormLayout::Horizontal,
        form_name: TextEdit::new("antd-rune-gateway"),
        form_desc: TextEdit::new("Production GPU UI cluster"),
        form_error: None,

        badge_count: 5,
        badge_dot_on: true,
        tag_selected: vec!["Movies".into(), "Books".into()],
        dynamic_tags: vec!["Tag 1".into(), "Tag 2".into(), "Closable".into()],
        card_loading: false,
        collapse_keys: vec!["1".into()],
        segmented_val: "Daily".into(),
        table_sort: Some(("age", SortOrder::Ascend)),
        table_selected: vec!["row-1".into()],
        table_page: 1,
        table_bordered: false,
        tree_expanded: vec!["0-0".into(), "0-0-0".into()],
        tree_selected: Some("0-0-0-0".into()),
        tree_checked: vec!["0-0-0-0".into()],
        calendar_date: CalendarDate::new(2026, 12, 12),
        carousel_idx: 0,
        image_preview: false,
        image_zoom: 1.0,
        tooltip_open: false,
        popover_open: false,
        qr_status: QrStatus::Active,
        tour_open: false,
        tour_step: 0,

        alert_visible: true,
        modal_open: false,
        confirm_modal_open: false,
        drawer_open: false,
        drawer_placement: DrawerPlacement::Right,
        popconfirm_open: false,
        messages: MessageState::default(),
        notifications: NotificationState::default(),
        progress_pct: 70.0,
        result_status: ResultStatus::Success,
        spin_active: true,
        skeleton_loading: true,
        affixed: false,
    }
}

pub static SCENES: &[(&str, fn(&mut GalleryState))] = &[
    ("overview", |s| {
        s.top_mode = TopNavMode::Components;
        s.active_doc = "overview".into();
    }),
    ("spec", |s| {
        s.top_mode = TopNavMode::Design;
        s.active_spec = "introduce".into();
    }),
    ("button", |s| s.open_doc("button")),
    ("table", |s| s.open_doc("table")),
    ("form", |s| s.open_doc("form")),
    ("select", |s| s.open_doc("select")),
    ("modal", |s| s.open_doc("modal")),
    ("navigation", |s| s.open_doc("menu")),
    ("feedback", |s| s.open_doc("alert")),
    ("dark", |s| {
        s.dark = true;
        s.top_mode = TopNavMode::Components;
        s.active_doc = "overview".into();
    }),
    ("button-dark", |s| {
        s.dark = true;
        s.open_doc("button");
    }),
    ("compact", |s| {
        s.compact = true;
        s.open_doc("form");
    }),
    ("float-button", |s| s.open_doc("float-button")),
    ("icon", |s| s.open_doc("icon")),
    ("divider", |s| s.open_doc("divider")),
    ("masonry", |s| s.open_doc("masonry")),
    ("splitter", |s| s.open_doc("splitter")),
    ("tabs", |s| {
        s.open_doc("tabs");
        s.active_tab = "tab-2".into();
    }),
    ("popconfirm-open", |s| {
        s.open_doc("popconfirm");
        s.popconfirm_open = true;
    }),
    ("result-404", |s| {
        s.open_doc("result");
        s.result_status = ResultStatus::NotFound404;
    }),
    ("spin", |s| s.open_doc("spin")),
    ("color-picker-open", |s| {
        s.open_doc("color-picker");
        s.color_open = true;
    }),
    ("select-open", |s| {
        s.open_doc("select");
        s.select_open = true;
    }),
    ("date-picker-open", |s| {
        s.open_doc("date-picker");
        s.date_open = true;
    }),
];
