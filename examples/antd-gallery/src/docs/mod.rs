//! Mode C — Dispatcher for all 71 dedicated Ant Design v6 component documentation pages (plus BorderBeam).

pub mod affix_doc;
pub mod app_doc;
pub mod auto_complete_doc;
pub mod avatar_doc;
pub mod badge_doc;
pub mod border_beam_doc;
pub mod button_doc;
pub mod calendar_doc;
pub mod card_doc;
pub mod carousel_doc;
pub mod cascader_doc;
pub mod collapse_doc;
pub mod color_picker_doc;
pub mod config_provider_doc;
pub mod date_picker_doc;
pub mod descriptions_doc;
pub mod empty_doc;
pub mod entry_a_docs;
pub mod entry_b_docs;
pub mod feedback_other_docs;
pub mod float_button_doc;
pub mod form_doc;
pub mod general_layout_docs;
pub mod grid_doc;
pub mod icon_doc;
pub mod image_doc;
pub mod input_doc;
pub mod input_number_doc;
pub mod layout_doc;
pub mod list_doc;
pub mod listy_doc;
pub mod masonry_doc;
pub mod mentions_doc;
pub mod nav_docs;
pub mod popover_doc;
pub mod qrcode_doc;
pub mod radio_doc;
pub mod rate_doc;
pub mod segmented_doc;
pub mod select_doc;
pub mod slider_doc;
pub mod space_doc;
pub mod statistic_doc;
pub mod table_doc;
pub mod table_doc_extra;
pub mod table_doc_more;
pub mod tag_doc;
pub mod time_picker_doc;
pub mod timeline_doc;
pub mod tooltip_doc;
pub mod tour_doc;
pub mod transfer_doc;
pub mod tree_doc;
pub mod tree_select_doc;
pub mod typography_doc;
pub mod upload_doc;

use antd_rune::prelude::*;
use rune::El;

use crate::catalog::{ALL_COMPONENTS, find_component};
use crate::state::GalleryState;

/// Reads (or initializes with `Default`) scoped per-doc demo state inside `cx.store()`.
pub(super) fn read_doc<T: Clone + Default + 'static>(cx: &UiCtx, key: &str) -> T {
    cx.store().get_or_insert_with(cx.scope(), key, T::default)
}

/// Mutates scoped per-doc demo state inside `GalleryState::store` under `"doc/{slug}"`.
pub(super) fn mutate_doc<T: Clone + Default + 'static>(
    st: &GalleryState,
    slug: &str,
    key: &str,
    f: impl FnOnce(&mut T),
) {
    st.store.update(&format!("doc/{slug}"), key, T::default, f);
}

/// Renders the dedicated official Ant Design v6 documentation page for `slug` (any of the 71 components,
/// or Tier-2 Desktop Suite routes).
pub fn render_component_doc(slug: &str, s: &GalleryState, cx: &UiCtx) -> El {
    if crate::desktop_docs::is_desktop_slug(slug) {
        return crate::desktop_docs::render_desktop_doc(slug, s, cx);
    }
    let meta = find_component(slug).unwrap_or(&ALL_COMPONENTS[0]);

    match meta.slug {
        // General (4)
        "button" => button_doc::render(meta, s, cx),
        "float-button" => float_button_doc::render(meta, s, cx),
        "icon" => icon_doc::render(meta, s, cx),
        "typography" => typography_doc::render(meta, s, cx),
        // Layout (7)
        "grid" => grid_doc::render(meta, s, cx),
        "layout" => layout_doc::render(meta, s, cx),
        "masonry" => masonry_doc::render(meta, s, cx),
        "space" => space_doc::render(meta, s, cx),
        "divider" | "flex" | "splitter" => {
            general_layout_docs::render(meta, s, cx)
        }
        // Navigation (7)
        "anchor" | "breadcrumb" | "dropdown" | "menu" | "pagination" | "steps" | "tabs" => {
            nav_docs::render(meta, s, cx)
        }
        // Data Entry Part A (9)
        "auto-complete" => auto_complete_doc::render(meta, s, cx),
        "cascader" => cascader_doc::doc_cascader(meta, s, cx),
        "color-picker" => color_picker_doc::render(meta, s, cx),
        "date-picker" => date_picker_doc::render(meta, s, cx),
        "form" => form_doc::doc_form(meta, s, cx),
        "input" => input_doc::render(meta, s, cx),
        "input-number" => input_number_doc::render(meta, s, cx),
        "mentions" => mentions_doc::doc_mentions(meta, s, cx),
        "checkbox" => entry_a_docs::render(meta, s, cx),
        // Data Entry Part B (9)
        "radio" => radio_doc::render(meta, s, cx),
        "rate" => rate_doc::render(meta, s, cx),
        "select" => select_doc::doc_select(meta, s, cx),
        "slider" => slider_doc::render(meta, s, cx),
        "time-picker" => time_picker_doc::render(meta, s, cx),
        "transfer" => transfer_doc::doc_transfer(meta, s, cx),
        "tree-select" => tree_select_doc::doc_tree_select(meta, s, cx),
        "upload" => upload_doc::doc_upload(meta, s, cx),
        "switch" => entry_b_docs::render(meta, s, cx),
        // Data Display Part A (11)
        "avatar" => avatar_doc::render(meta, s, cx),
        "badge" => badge_doc::render(meta, s, cx),
        "calendar" => calendar_doc::render(meta, s, cx),
        "card" => card_doc::render(meta, s, cx),
        "carousel" => carousel_doc::render(meta, s, cx),
        "collapse" => collapse_doc::render(meta, s, cx),
        "descriptions" => descriptions_doc::render(meta, s, cx),
        "empty" => empty_doc::render(meta, s, cx),
        "image" => image_doc::render(meta, s, cx),
        "list" => list_doc::doc_list(meta, s, cx),
        "listy" => listy_doc::doc_listy(meta, s, cx),
        // Data Display Part B (10)
        "popover" => popover_doc::render(meta, s, cx),
        "qrcode" => qrcode_doc::render(meta, s, cx),
        "segmented" => segmented_doc::render(meta, s, cx),
        "statistic" => statistic_doc::render(meta, s, cx),
        "table" => table_doc::render(meta, s, cx),
        "tag" => tag_doc::render(meta, s, cx),
        "timeline" => timeline_doc::render(meta, s, cx),
        "tooltip" => tooltip_doc::render(meta, s, cx),
        "tour" => tour_doc::render(meta, s, cx),
        "tree" => tree_doc::render(meta, s, cx),
        // Other (standalone) + Feedback (11)
        "affix" => affix_doc::render(meta, s, cx),
        "app" => app_doc::render(meta, s, cx),
        "border-beam" => border_beam_doc::render(meta, s, cx),
        "config-provider" => config_provider_doc::render(meta, s, cx),
        _ => feedback_other_docs::render(meta, s, cx),
    }
}
