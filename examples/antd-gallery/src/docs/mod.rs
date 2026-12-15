//! Mode C — Dispatcher for all 71 dedicated Ant Design v6 component documentation pages.

pub mod auto_complete_doc;
pub mod button_doc;
pub mod date_picker_doc;
pub mod display_a_docs;
pub mod display_b_docs;
pub mod entry_a_docs;
pub mod entry_b_docs;
pub mod feedback_other_docs;
pub mod general_layout_docs;
pub mod input_doc;
pub mod nav_docs;

use antd_rune::prelude::*;
use rune::El;

use crate::catalog::{ALL_COMPONENTS, find_component};
use crate::state::GalleryState;

/// Renders the dedicated official Ant Design v6 documentation page for `slug` (any of the 71 components).
pub fn render_component_doc(
    slug: &str,
    s: &GalleryState,
    theme: &AntTheme,
    layer: &mut OverlayLayer,
) -> El {
    let meta = find_component(slug).unwrap_or(&ALL_COMPONENTS[0]);

    match meta.slug {
        // General (4)
        "button" => button_doc::render(meta, s, theme),
        "float-button" | "icon" | "typography" => {
            general_layout_docs::render(meta, s, theme)
        }
        // Layout (7)
        "divider" | "flex" | "grid" | "layout" | "masonry" | "space" | "splitter" => {
            general_layout_docs::render(meta, s, theme)
        }
        // Navigation (7)
        "anchor" | "breadcrumb" | "dropdown" | "menu" | "pagination" | "steps" | "tabs" => {
            nav_docs::render(meta, s, theme, layer)
        }
        "auto-complete" => auto_complete_doc::render(meta, s, theme, layer),
        "date-picker" => date_picker_doc::render(meta, s, theme, layer),
        "input" => input_doc::render(meta, s, theme, layer),
        "cascader" | "checkbox" | "color-picker" | "form"
        | "input-number" | "mentions" => entry_a_docs::render(meta, s, theme, layer),
        // Data Entry Part B (9)
        "radio" | "rate" | "select" | "slider" | "switch" | "time-picker" | "transfer"
        | "tree-select" | "upload" => entry_b_docs::render(meta, s, theme, layer),
        // Data Display Part A (11)
        "avatar" | "badge" | "calendar" | "card" | "carousel" | "collapse" | "descriptions"
        | "empty" | "image" | "list" | "listy" => display_a_docs::render(meta, s, theme, layer),
        // Data Display Part B (10)
        "popover" | "qrcode" | "segmented" | "statistic" | "table" | "tag" | "timeline"
        | "tooltip" | "tour" | "tree" => display_b_docs::render(meta, s, theme, layer),
        // Feedback (11) + Other (3)
        _ => feedback_other_docs::render(meta, s, theme, layer),
    }
}
