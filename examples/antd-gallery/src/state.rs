//! Reactive state model and `--scene` presets for the 1:1 Ant Design v6 Documentation Site.

use std::rc::Rc;

use antd_rune::locale::is_zh_cn_tag;
use antd_rune::prelude::*;
use rune::{Color, TextEdit};

/// Custom design tokens derived dynamically from Light/Dark, seed primary, and `DensityProfile`.
#[derive(Clone, Debug, PartialEq)]
pub struct GalleryChromeTokens {
    pub hero_bg: Color,
    pub density_badge_bg: Color,
    pub density_badge_fg: Color,
    pub density_label: &'static str,
    pub control_height: f32,
}

impl CustomToken for GalleryChromeTokens {
    fn derive(theme: &AntTheme) -> Self {
        let density_label = match theme.density {
            DensityProfile::Standard => "Standard (32px)",
            DensityProfile::Compact => "Compact (28px)",
            DensityProfile::DesktopCompact => "DesktopCompact (26px)",
            DensityProfile::IdeDense => "IdeDense (24px)",
        };
        Self {
            hero_bg: if theme.dark {
                theme.color_bg_elevated
            } else {
                theme.primary.bg
            },
            density_badge_bg: theme.primary.bg,
            density_badge_fg: theme.primary.base,
            density_label,
            control_height: theme.control_height,
        }
    }
}

/// Extensible shell localization pack for `antd-gallery` (`zh-CN` / `en-US`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GalleryShellLocale {
    pub nav_design: &'static str,
    pub nav_components: &'static str,
    pub brand_home_label: &'static str,
    pub search_placeholder: &'static str,
    pub drawer_search_placeholder: &'static str,
    pub overview_title: &'static str,
    pub overview_search_placeholder: &'static str,
    pub changelog_title: &'static str,
    pub current_version_suffix: &'static str,
    pub view_changelog: &'static str,
    pub mobile_nav_title: &'static str,
    pub when_to_use: &'static str,
    pub code_demos: &'static str,
    pub theme_tokens: &'static str,
}

impl CustomLocale for GalleryShellLocale {
    fn for_locale(lang_tag: &str) -> Self {
        if is_zh_cn_tag(lang_tag) {
            Self {
                nav_design: "设计",
                nav_components: "组件",
                brand_home_label: "Ant Design Rune 首页",
                search_placeholder: "输入关键字搜索...",
                drawer_search_placeholder: "搜索组件并回车跳转...",
                overview_title: "组件总览",
                overview_search_placeholder: "搜索组件",
                changelog_title: "更新日志",
                current_version_suffix: "(当前版本)",
                view_changelog: "查看更新日志",
                mobile_nav_title: "Ant Design Rune 导航",
                when_to_use: "何时使用",
                code_demos: "代码演示",
                theme_tokens: "主题变量 (Design Token)",
            }
        } else {
            Self {
                nav_design: "Design",
                nav_components: "Components",
                brand_home_label: "Ant Design Rune Home",
                search_placeholder: "Search components...",
                drawer_search_placeholder: "Search & press Enter...",
                overview_title: "Component Overview",
                overview_search_placeholder: "Search in components",
                changelog_title: "Changelog",
                current_version_suffix: "(Current)",
                view_changelog: "View Changelog",
                mobile_nav_title: "Ant Design Rune Navigation",
                when_to_use: "When To Use",
                code_demos: "Examples",
                theme_tokens: "Design Token",
            }
        }
    }
}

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
    pub density: DensityProfile,
    pub locale: AntLocale,
    pub store: WidgetStore,
    pub host: Rc<dyn DesktopHost>,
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
    pub isolate_demo: Option<String>,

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
    pub inp_compact_sel: Option<String>,
    pub inp_compact_sel_open: bool,
    pub inp_autosize_edit: TextEdit,
    pub inp_tooltip_edit: TextEdit,
    pub inp_tooltip_focused: bool,
    pub inp_pwd_visible: bool,
    pub inp_focus_edit: TextEdit,
    pub inp_focus_is_input: bool,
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
    pub feedback: AppFeedback,
    pub progress_pct: f32,
    pub result_status: ResultStatus,
    pub spin_active: bool,
    pub skeleton_loading: bool,
    pub affixed: bool,
    pub fps: FpsMeter,
    pub knobs: crate::dev_knobs::DevKnobs,
}

/// Real-time display-paced FPS & frame-time meter for the gallery navbar.
#[derive(Clone, Debug)]
pub struct FpsMeter {
    pub continuous: bool,
    pub fps: f32,
    pub frame_ms: f32,
    pub has_sample: bool,
    pub live_text: rune::LiveText,
    pub live_text_short: rune::LiveText,
    last_t: Option<f64>,
    win_start: Option<f64>,
    win_frames: u32,
}

impl FpsMeter {
    pub fn new() -> Self {
        Self {
            continuous: false,
            fps: 0.0,
            frame_ms: 0.0,
            has_sample: false,
            live_text: rune::LiveText::new("0 FPS · 按需"),
            live_text_short: rune::LiveText::new("0 FPS"),
            last_t: None,
            win_start: None,
            win_frames: 0,
        }
    }

    pub fn color_tier(&self) -> u8 {
        if !self.continuous {
            0
        } else if !self.has_sample {
            1
        } else if self.fps >= 55.0 {
            2
        } else if self.fps >= 30.0 {
            3
        } else {
            4
        }
    }

    pub fn set_readout(&self, full: &str, short: &str) {
        self.live_text.set_instant(full);
        self.live_text_short.set_instant(short);
    }

    pub fn reset_idle_readout(&self) {
        if !self.continuous {
            self.set_readout("0 FPS · 按需", "0 FPS");
        }
    }

    pub fn reset_idle_readout_for(&self, locale: &AntLocale) {
        if !self.continuous {
            if is_zh_cn_tag(locale.lang_tag()) {
                self.set_readout("0 FPS · 按需", "0 FPS");
            } else {
                self.set_readout("0 FPS · Idle", "0 FPS");
            }
        }
    }

    pub fn toggle_continuous(&mut self) {
        self.continuous = !self.continuous;
        self.fps = 0.0;
        self.frame_ms = 0.0;
        self.has_sample = false;
        self.last_t = None;
        self.win_start = None;
        self.win_frames = 0;
        if self.continuous {
            self.set_readout("-- FPS · --ms", "-- FPS");
        } else {
            self.set_readout("0 FPS · 按需", "0 FPS");
        }
    }

    /// Samples frame cadence across 0.25s windows only in explicit continuous benchmark mode.
    /// Returns `true` only when the navbar pill's color tier changed so continuous frames never
    /// force periodic full-tree `view()` rebuilds.
    pub fn tick(&mut self, now: f64, is_isolate: bool, tx: &mut rune::Tx) -> bool {
        if is_isolate || !self.continuous {
            return false;
        }
        if let Some(prev) = self.last_t {
            if now <= prev + 1e-6 {
                return false;
            }
            if now - prev > 1.0 {
                self.last_t = Some(now);
                self.win_start = Some(now);
                self.win_frames = 0;
                tx.wake_after(std::time::Duration::ZERO);
                return false;
            }
        }
        self.last_t = Some(now);
        tx.wake_after(std::time::Duration::ZERO);
        let Some(start) = self.win_start else {
            self.win_start = Some(now);
            self.win_frames = 0;
            return false;
        };
        self.win_frames = self.win_frames.saturating_add(1);
        let win_dt = now - start;
        if win_dt >= 0.25 {
            let prev_tier = self.color_tier();
            let frames = self.win_frames as f64;
            self.fps = (frames / win_dt) as f32;
            self.frame_ms = ((win_dt / frames) * 1000.0) as f32;
            self.has_sample = true;
            self.win_start = Some(now);
            self.win_frames = 0;
            let full = format!("{:.0} FPS · {:.1}ms", self.fps, self.frame_ms);
            let short = format!("{:.0} FPS", self.fps);
            self.set_readout(&full, &short);
            return self.color_tier() != prev_tier;
        }
        false
    }
}

impl GalleryState {
    pub fn theme(&self) -> AntTheme {
        let effective_density = if self.compact && !self.density.is_compact() {
            DensityProfile::Compact
        } else {
            self.density
        };
        let cp = ConfigProvider::new()
            .primary(self.preset.seed())
            .dark(self.dark)
            .density(effective_density)
            .border_radius(self.border_radius)
            .component_size(self.size)
            .register_token::<GalleryChromeTokens>();
        self.knobs.apply_theme(cp).resolve()
    }

    pub fn toggle_locale(&mut self) {
        if is_zh_cn_tag(self.locale.lang_tag()) {
            self.locale = AntLocale::en_us();
            rune::text::set_language(Some("en-US"));
        } else {
            self.locale = AntLocale::zh_cn();
            rune::text::set_language(Some("zh-CN"));
        }
        self.fps.reset_idle_readout_for(&self.locale);
    }

    pub fn cycle_density(&mut self) {
        self.density = match self.density {
            DensityProfile::Standard => DensityProfile::Compact,
            DensityProfile::Compact => DensityProfile::DesktopCompact,
            DensityProfile::DesktopCompact => DensityProfile::IdeDense,
            DensityProfile::IdeDense => DensityProfile::Standard,
        };
        self.compact = self.density.is_compact();
    }

    pub fn open_doc(&mut self, slug: &str) {
        self.top_mode = TopNavMode::Components;
        self.active_doc = if slug == "qr-code" { "qrcode" } else { slug }.to_owned();
        self.active_anchor = "when-to-use".into();
        self.search_popup_open = false;
        self.mobile_nav_open = false;
        self.fps.reset_idle_readout_for(&self.locale);
    }

    pub fn open_spec(&mut self, slug: &str) {
        self.top_mode = TopNavMode::Design;
        self.active_spec = slug.to_owned();
        self.search_popup_open = false;
        self.mobile_nav_open = false;
        self.fps.reset_idle_readout_for(&self.locale);
    }

    pub fn toggle_code(&mut self, id: &str) {
        if let Some(pos) = self.expanded_code.iter().position(|x| x == id) {
            self.expanded_code.remove(pos);
        } else {
            self.expanded_code.push(id.to_owned());
        }
    }
}

pub fn base_state() -> GalleryState {
    GalleryState {
        dark: false,
        compact: false,
        density: DensityProfile::Standard,
        locale: AntLocale::zh_cn(),
        store: WidgetStore::new(),
        host: Rc::new(antd_rune::NoopHost),
        preset: PresetColor::Blue,
        size: ComponentSize::Middle,
        border_radius: 6.0,
        version: crate::APP_VERSION.into(),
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
        isolate_demo: None,

        btn_icon_pos: "end".into(),
        btn_size_demo: ComponentSize::Large,
        button_loading: false,
        btn_disabled_demo: true,
        copied_count: 0,

        float_group_open: false,
        float_shape_square: false,
        split_ratio: 0.5,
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
        inp_compact_sel: Some("zhejiang".into()),
        inp_compact_sel_open: false,
        inp_autosize_edit: TextEdit::default(),
        inp_tooltip_edit: TextEdit::default(),
        inp_tooltip_focused: false,
        inp_pwd_visible: false,
        inp_focus_edit: TextEdit::new("Ant Design love you!"),
        inp_focus_is_input: true,
        number_val: 42.0,
        checked_list: vec!["Apple".into(), "Orange".into()],
        indeterminate: true,
        single_checked: true,
        radio_val: "Hangzhou".into(),
        switch_on: true,
        switch_small_on: true,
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
        date_val: None,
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
        feedback: AppFeedback::new(),
        progress_pct: 70.0,
        result_status: ResultStatus::Success,
        spin_active: false,
        skeleton_loading: true,
        affixed: false,
        fps: FpsMeter::new(),
        knobs: crate::dev_knobs::DevKnobs::new(false),
    }
}

pub fn init_state() -> GalleryState {
    let mut s = base_state();
    let args = rune::tooling::extra_args();
    let mut i = 0;
    let mut demo_arg: Option<String> = None;
    let mut comp_arg: Option<String> = None;
    let mut knobs_open = false;
    while i < args.len() {
        match args[i].as_str() {
            "--demo" => {
                if let Some(val) = args.get(i + 1) {
                    demo_arg = Some(val.clone());
                    i += 1;
                }
            }
            arg if arg.starts_with("--demo=") => {
                demo_arg = Some(arg.trim_start_matches("--demo=").to_owned());
            }
            "--component" => {
                if let Some(val) = args.get(i + 1) {
                    comp_arg = Some(val.clone());
                    i += 1;
                }
            }
            arg if arg.starts_with("--component=") => {
                comp_arg = Some(arg.trim_start_matches("--component=").to_owned());
            }
            "--knobs" => knobs_open = true,
            "--dark" => s.dark = true,
            "--compact" => {
                s.compact = true;
                s.density = DensityProfile::Compact;
            }
            "--ide-dense" => {
                s.compact = true;
                s.density = DensityProfile::IdeDense;
            }
            _ => {}
        }
        i += 1;
    }

    if let Some(comp) = comp_arg {
        s.open_doc(&comp);
    }
    if knobs_open {
        s.knobs.open_panel();
    }

    if let Some(raw) = demo_arg {
        if let Some((slug, id)) = raw.split_once('/') {
            s.open_doc(slug);
            s.isolate_demo = Some(id.to_owned());
        } else {
            let demos = crate::collect_all_demos();
            if let Some((slug, id, _)) = demos.into_iter().find(|(_, id, _)| id == &raw) {
                s.open_doc(&slug);
                s.isolate_demo = Some(id);
            } else {
                s.isolate_demo = Some(raw);
            }
        }
    }
    s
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
    ("input", |s| s.open_doc("input")),
    ("compact", |s| {
        s.compact = true;
        s.open_doc("form");
    }),
    ("float-button", |s| s.open_doc("float-button")),
    ("icon", |s| s.open_doc("icon")),
    ("divider", |s| s.open_doc("divider")),
    ("masonry", |s| s.open_doc("masonry")),
    ("splitter", |s| s.open_doc("splitter")),
    ("anchor", |s| s.open_doc("anchor")),
    ("pagination", |s| s.open_doc("pagination")),
    ("steps", |s| s.open_doc("steps")),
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
    ("date-picker", |s| s.open_doc("date-picker")),
    ("date-picker-open", |s| {
        s.open_doc("date-picker");
        s.date_open = true;
    }),
    ("isolate", |_| {}),
];
