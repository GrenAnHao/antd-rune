//! Convenience prelude for `antd-pro-kit`, re-exporting `antd-widgets`, `antd-desktop`,
//! and all enterprise composite types.

pub use antd_desktop::*;
pub use antd_widgets::prelude::*;

pub use crate::{
    CrudModalLocale, CrudToolbar, ProBulkAction, ProLocale, ProLocaleExt, ProToolbar,
    ProToolbarLocale, ProToolbarSnapshot, ProToolbarTag, ProToolbarViewOption, SchemaField,
    SchemaFieldError, SchemaFieldKind, SchemaForm, SchemaFormLocale, SchemaFormValues,
    SchemaValidatorFn, SchemaValue,
};
