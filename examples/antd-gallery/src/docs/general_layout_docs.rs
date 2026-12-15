//! Dispatcher for remaining inline Layout (`divider`, `flex`, `splitter`) doc pages.
//! All other General & Layout pages live in dedicated standalone `*_doc.rs` files.

#[path = "layout_docs_a.rs"]
mod layout_docs_a;
#[path = "splitter_doc.rs"]
mod splitter_doc;

use antd_rune::prelude::*;
use rune::El;

use crate::catalog::ComponentMeta;
use crate::state::GalleryState;

pub fn render(meta: &ComponentMeta, s: &GalleryState, cx: &UiCtx) -> El {
    match meta.slug {
        "divider" => layout_docs_a::doc_divider(meta, s, cx),
        "flex" => layout_docs_a::doc_flex(meta, s, cx),
        _ => splitter_doc::doc_splitter(meta, s, cx),
    }
}
