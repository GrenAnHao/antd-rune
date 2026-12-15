//! Reactive state owned by the 6 Desktop Suite documentation pages and integrated workbench.

use std::collections::HashMap;
use std::path::PathBuf;

use antd_rune::desktop::{
    CaptionStyle, DockTabState, GridPin, GridSortState, PlatformTarget, SplitAxis, WorkspaceNode,
};
use rune::TextEdit;

/// Telemetry row used by the `VirtualDataGrid` showcase (100k-row demo & interactive cell demo).
#[derive(Clone, Debug)]
pub struct GridServiceRow {
    pub id: String,
    pub index: usize,
    pub service: &'static str,
    pub region: &'static str,
    pub tier: &'static str,
    pub status: &'static str,
    pub latency_ms: u32,
    pub qps: u32,
    pub disabled: bool,
}

const SERVICES: [&str; 6] = [
    "gpu-compositor",
    "rune-text-shaper",
    "layout-solver",
    "dx12-swapchain",
    "shortcut-router",
    "dock-serializer",
];
const REGIONS: [&str; 4] = ["hz-1", "sh-2", "us-west", "eu-central"];
const TIERS: [&str; 3] = ["Standard", "Priority", "Dedicated"];
const STATUSES: [&str; 3] = ["Healthy", "Degraded", "Maintenance"];

impl GridServiceRow {
    pub fn synth(index: usize) -> Self {
        Self {
            id: format!("svc-{:06}", index + 1),
            index,
            service: SERVICES[index % SERVICES.len()],
            region: REGIONS[(index / 3) % REGIONS.len()],
            tier: TIERS[(index / 7) % TIERS.len()],
            status: STATUSES[(index / 11) % STATUSES.len()],
            latency_ms: ((index * 17 + 12) % 180) as u32 + 4,
            qps: ((index * 97 + 420) % 9800) as u32,
            disabled: index % 19 == 18,
        }
    }
}

/// Default nested split/dock workspace layout shared by the showcase & workbench.
pub fn default_dock_layout() -> WorkspaceNode {
    WorkspaceNode::split(
        "root",
        SplitAxis::Horizontal,
        vec![
            WorkspaceNode::dock(
                "explorer",
                vec![
                    DockTabState::new("files", "Project").closable(false),
                    DockTabState::new("outline", "Outline").closable(true),
                ],
            ),
            WorkspaceNode::split(
                "right-col",
                SplitAxis::Vertical,
                vec![
                    WorkspaceNode::dock(
                        "editor",
                        vec![
                            DockTabState::new("main-rs", "main.rs").closable(true),
                            DockTabState::new("layout-json", "layout.json").closable(true),
                        ],
                    ),
                    WorkspaceNode::dock(
                        "console",
                        vec![
                            DockTabState::new("terminal", "Output").closable(true),
                            DockTabState::new("problems", "Problems").closable(true),
                        ],
                    ),
                ],
            )
            .with_ratios(vec![0.68, 0.32])
            .with_min_sizes(vec![120.0, 96.0])
            .with_collapsible(vec![false, true]),
        ],
    )
    .with_ratios(vec![0.28, 0.72])
    .with_min_sizes(vec![140.0, 260.0])
    .with_collapsible(vec![true, false])
}

/// Interactive state for all 6 Desktop Suite pages and the integrated Desktop Workbench overview.
#[derive(Clone, Debug)]
pub struct DesktopShowcaseState {
    // 1. TitleBar / WindowFrame
    pub caption_style: CaptionStyle,
    pub window_focused: bool,
    pub window_maximized: bool,
    pub mac_window_focused: bool,
    pub active_win_tab: String,
    pub window_action_log: Vec<String>,

    // 2. ContextMenu
    pub cm_show_ruler: bool,
    pub cm_word_wrap: bool,
    pub cm_density_choice: String,
    pub cm_last_action: String,
    pub cm_action_log: Vec<String>,

    // 3. CommandPalette & Shortcuts
    pub palette_open: bool,
    pub palette_last_cmd: String,
    pub palette_platform: PlatformTarget,
    pub shortcut_scope_mode: String,
    pub shortcut_last_trigger: String,
    pub wb_palette_open: bool,

    // 4. FilePicker / DirectoryPicker / PathInput / FileDropZone
    pub picked_files: Vec<PathBuf>,
    pub picked_dir: Option<PathBuf>,
    pub path_edit: TextEdit,
    pub path_error: Option<String>,
    pub dropped_files: Vec<PathBuf>,
    pub drop_error: Option<String>,

    // 5. VirtualDataGrid
    pub grid_row_count: usize,
    pub grid_selected: Vec<usize>,
    pub grid_sort: Option<GridSortState>,
    pub grid_widths: HashMap<String, f32>,
    pub grid_pins: HashMap<String, GridPin>,
    pub grid_filters: HashMap<String, Vec<String>>,
    pub grid_last_tsv: String,
    pub grid_tier_overrides: HashMap<usize, String>,
    pub wb_grid_selected: Vec<usize>,
    pub wb_grid_sort: Option<GridSortState>,

    // 6. SplitWorkspace / DockPanel
    pub dock_layout: WorkspaceNode,
    pub dock_saved_json: String,
    pub dock_panel_active: String,
    pub dock_panel_maximized: bool,
    pub dock_panel_collapsed: bool,
    pub dock_last_event: String,
    pub wb_layout: WorkspaceNode,
}

impl Default for DesktopShowcaseState {
    fn default() -> Self {
        let layout = default_dock_layout();
        let saved = layout.to_json().unwrap_or_default();
        let mut pins = HashMap::new();
        pins.insert("id".to_owned(), GridPin::Left);
        pins.insert("status".to_owned(), GridPin::Right);

        Self {
            caption_style: CaptionStyle::Auto,
            window_focused: true,
            window_maximized: false,
            mac_window_focused: false,
            active_win_tab: "workspace".to_owned(),
            window_action_log: vec!["Init".to_owned()],

            cm_show_ruler: true,
            cm_word_wrap: false,
            cm_density_choice: "standard".to_owned(),
            cm_last_action: "none".to_owned(),
            cm_action_log: Vec::new(),

            palette_open: false,
            palette_last_cmd: "none".to_owned(),
            palette_platform: PlatformTarget::Windows,
            shortcut_scope_mode: "editor".to_owned(),
            shortcut_last_trigger: "ready".to_owned(),
            wb_palette_open: false,

            picked_files: vec![PathBuf::from("C:/workspace/antd-rune/Cargo.toml")],
            picked_dir: Some(PathBuf::from("C:/workspace/antd-rune")),
            path_edit: TextEdit::new("C:/workspace/antd-rune/theme.json"),
            path_error: None,
            dropped_files: vec![PathBuf::from("assets/logo.svg")],
            drop_error: None,

            grid_row_count: 100_000,
            grid_selected: vec![0, 2],
            grid_sort: None,
            grid_widths: HashMap::new(),
            grid_pins: pins,
            grid_filters: HashMap::new(),
            grid_last_tsv: String::new(),
            grid_tier_overrides: HashMap::new(),
            wb_grid_selected: vec![0],
            wb_grid_sort: None,

            dock_layout: layout.clone(),
            dock_saved_json: saved,
            dock_panel_active: "logs".to_owned(),
            dock_panel_maximized: false,
            dock_panel_collapsed: false,
            dock_last_event: "ready".to_owned(),
            wb_layout: layout,
        }
    }
}

impl DesktopShowcaseState {
    pub fn push_window_log(&mut self, entry: impl Into<String>) {
        self.window_action_log.insert(0, entry.into());
        self.window_action_log.truncate(6);
    }

    pub fn push_cm_log(&mut self, entry: impl Into<String>) {
        let s = entry.into();
        self.cm_last_action = s.clone();
        self.cm_action_log.insert(0, s);
        self.cm_action_log.truncate(6);
    }
}
