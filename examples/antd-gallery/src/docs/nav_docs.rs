//! Dispatcher for all 7 Navigation component documentation pages (`anchor`, `breadcrumb`, `dropdown`, `menu`, `pagination`, `steps`, `tabs`).

#[path = "dropdown_doc.rs"]
mod dropdown_doc;
#[path = "menu_doc.rs"]
mod menu_doc;
#[path = "nav_docs_a.rs"]
mod nav_docs_a;
#[path = "nav_docs_b.rs"]
mod nav_docs_b;
#[path = "pagination_doc.rs"]
mod pagination_doc;
#[path = "steps_doc.rs"]
mod steps_doc;

use antd_rune::prelude::*;
use rune::El;

use crate::catalog::ComponentMeta;
use crate::state::GalleryState;

pub fn render(
    meta: &ComponentMeta,
    s: &GalleryState,
    cx: &UiCtx,
) -> El {
    match meta.slug {
        "anchor" => nav_docs_a::doc_anchor(meta, s, cx),
        "breadcrumb" => nav_docs_a::doc_breadcrumb(meta, s, cx),
        "dropdown" => dropdown_doc::doc_dropdown(meta, s, cx),
        "menu" => menu_doc::doc_menu(meta, s, cx),
        "pagination" => pagination_doc::doc_pagination(meta, s, cx),
        "steps" => steps_doc::doc_steps(meta, s, cx),
        _ => nav_docs_b::doc_tabs(meta, s, cx),
    }
}
