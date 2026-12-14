//! Dispatcher for all 7 Navigation component documentation pages (`anchor`, `breadcrumb`, `dropdown`, `menu`, `pagination`, `steps`, `tabs`).

#[path = "dropdown_doc.rs"]
mod dropdown_doc;
#[path = "menu_doc.rs"]
mod menu_doc;
#[path = "nav_docs_a.rs"]
mod nav_docs_a;
#[path = "nav_docs_b.rs"]
mod nav_docs_b;

use antd_rune::prelude::*;
use rune::El;

use crate::catalog::ComponentMeta;
use crate::state::GalleryState;

pub fn render(
    meta: &ComponentMeta,
    s: &GalleryState,
    theme: &AntTheme,
    layer: &mut OverlayLayer,
) -> El {
    match meta.slug {
        "anchor" => nav_docs_a::doc_anchor(meta, s, theme),
        "breadcrumb" => nav_docs_a::doc_breadcrumb(meta, s, theme, layer),
        "dropdown" => dropdown_doc::doc_dropdown(meta, s, theme, layer),
        "menu" => menu_doc::doc_menu(meta, s, theme, layer),
        "pagination" => nav_docs_b::doc_pagination(meta, s, theme),
        "steps" => nav_docs_b::doc_steps(meta, s, theme),
        _ => nav_docs_b::doc_tabs(meta, s, theme),
    }
}
