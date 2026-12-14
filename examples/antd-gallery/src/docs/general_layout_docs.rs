//! Dispatcher for General (`float-button`, `icon`, `typography`) & Layout (`divider`, `flex`, `grid`, `layout`, `masonry`, `space`, `splitter`) doc pages.

#[path = "general_docs.rs"]
mod general_docs;
#[path = "layout_docs_a.rs"]
mod layout_docs_a;
#[path = "layout_docs_b.rs"]
mod layout_docs_b;
#[path = "splitter_doc.rs"]
mod splitter_doc;

use antd_rune::prelude::*;
use rune::El;

use crate::catalog::ComponentMeta;
use crate::state::GalleryState;

pub fn render(meta: &ComponentMeta, s: &GalleryState, theme: &AntTheme) -> El {
    match meta.slug {
        "float-button" => general_docs::doc_float_button(meta, s, theme),
        "icon" => general_docs::doc_icon(meta, s, theme),
        "typography" => general_docs::doc_typography(meta, s, theme),
        "divider" => layout_docs_a::doc_divider(meta, s, theme),
        "flex" => layout_docs_a::doc_flex(meta, s, theme),
        "grid" => layout_docs_a::doc_grid(meta, s, theme),
        "layout" => layout_docs_a::doc_layout(meta, s, theme),
        "masonry" => layout_docs_b::doc_masonry(meta, s, theme),
        "space" => layout_docs_b::doc_space(meta, s, theme),
        _ => splitter_doc::doc_splitter(meta, s, theme),
    }
}
