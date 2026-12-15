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

pub fn render(meta: &ComponentMeta, s: &GalleryState, cx: &UiCtx) -> El {
    match meta.slug {
        "float-button" => general_docs::doc_float_button(meta, s, cx),
        "icon" => general_docs::doc_icon(meta, s, cx),
        "typography" => general_docs::doc_typography(meta, s, cx),
        "divider" => layout_docs_a::doc_divider(meta, s, cx),
        "flex" => layout_docs_a::doc_flex(meta, s, cx),
        "grid" => layout_docs_a::doc_grid(meta, s, cx),
        "layout" => layout_docs_a::doc_layout(meta, s, cx),
        "masonry" => layout_docs_b::doc_masonry(meta, s, cx),
        "space" => layout_docs_b::doc_space(meta, s, cx),
        _ => splitter_doc::doc_splitter(meta, s, cx),
    }
}
