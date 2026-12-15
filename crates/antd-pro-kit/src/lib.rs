//! `antd-pro-kit`: Enterprise composite patterns ([`SchemaForm`], [`ProToolbar`], [`CrudToolbar`])
//! and [`ProLocale`] built cleanly on `antd-tokens`, `antd-primitives`, `antd-widgets`, and
//! `antd-desktop`.
//!
//! # Quick Start
//!
//! ```rust
//! use antd_pro_kit::prelude::*;
//!
//! let cx = UiCtx::standalone(&AntTheme::light());
//!
//! let form = SchemaForm::new(
//!     "service-form",
//!     vec![
//!         SchemaField::text("name", "Service Name")
//!             .required(true)
//!             .hint("Lowercase service identifier"),
//!         SchemaField::select(
//!             "tier",
//!             "Priority Tier",
//!             vec![SelectOption::new("p0", "P0 Critical"), SelectOption::new("p1", "P1 Standard")],
//!         )
//!         .default_value("p1"),
//!         SchemaField::switch("canary", "Canary Enabled").default_value(true),
//!     ],
//! )
//! .columns(2)
//! .build(&cx);
//!
//! let toolbar = CrudToolbar::new("orders-toolbar")
//!     .title("Work Orders")
//!     .total_count(12)
//!     .view_options(vec![
//!         ProToolbarViewOption::new("table", "Table"),
//!         ProToolbarViewOption::new("cards", "Cards"),
//!     ])
//!     .build(&cx);
//!
//! let _page = rune::col().gap(16.0).child(toolbar).child(form);
//! ```

#![forbid(unsafe_code)]

pub mod locale;
pub mod prelude;
pub mod schema_form;
mod schema_form_fields;
mod schema_form_render;
pub mod toolbar;
pub mod toolbar_crud;
mod toolbar_render;

#[cfg(any(test, feature = "testing"))]
pub use antd_primitives::testing;
pub use locale::{CrudModalLocale, ProLocale, ProLocaleExt, ProToolbarLocale, SchemaFormLocale};
pub use schema_form::{
    SchemaField, SchemaFieldError, SchemaFieldKind, SchemaForm, SchemaFormValues,
    SchemaValidatorFn, SchemaValue,
};
pub use toolbar::{
    ProBulkAction, ProToolbar, ProToolbarSnapshot, ProToolbarTag, ProToolbarViewOption,
};
pub use toolbar_crud::CrudToolbar;
