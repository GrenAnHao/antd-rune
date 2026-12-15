//! Smooth `scrollToFirstError` and `Form::scroll_to_field` viewport tracking
//! using `WidgetStore`-isolated registries and `Tx::scroll_to_glide` (`Data Entry`).

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use rune::{El, Live, ScrollGlide, ScrollPos, ScrollSource, Spring, Tx};

use super::form_validation::FormModel;
use crate::locale::AntLocale;
use crate::store::WidgetStore;

/// Smooth critically-damped glide spring (~450ms visual settle, matching `Anchor` & official `scrollTo`).
const FORM_SCROLL_SPRING: Spring = Spring::new(0.36, 0.0);

/// Options controlling `Form::scroll_to_field` / `scrollToFirstError` behavior.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FormScrollOptions {
    /// Offset from viewport top in logical points (default `16.0`).
    pub block_offset: f32,
    /// Automatically focuses the field's control element after scrolling (default `true`).
    pub focus: bool,
    /// Jumps immediately without smooth spring glide when `true` (default `false`).
    pub instant: bool,
}

impl Default for FormScrollOptions {
    fn default() -> Self {
        Self {
            block_offset: 16.0,
            focus: true,
            instant: false,
        }
    }
}

impl FormScrollOptions {
    pub fn block_offset(mut self, offset: f32) -> Self {
        self.block_offset = offset.max(0.0);
        self
    }
    pub fn focus(mut self, focus: bool) -> Self {
        self.focus = focus;
        self
    }
    pub fn instant(mut self, instant: bool) -> Self {
        self.instant = instant;
        self
    }
}

struct FormScrollState {
    has_viewport: bool,
    vp_rect: Live<[f32; 4]>,
    scroll_y: f32,
    scroll_max: f32,
    item_content_y: HashMap<String, f32>,
    field_to_item_key: HashMap<String, String>,
    field_to_control_key: HashMap<String, String>,
}

impl Default for FormScrollState {
    fn default() -> Self {
        Self {
            has_viewport: false,
            vp_rect: Live::new([0.0; 4]),
            scroll_y: 0.0,
            scroll_max: 0.0,
            item_content_y: HashMap::new(),
            field_to_item_key: HashMap::new(),
            field_to_control_key: HashMap::new(),
        }
    }
}

#[derive(Clone, Default)]
struct FormScrollHandle(Rc<RefCell<FormScrollState>>);

fn ensure_scroll_reg(store: &WidgetStore, scope: &str, form_key: &str) -> FormScrollHandle {
    store.get_or_insert_with(scope, &format!("__form_scroll/{form_key}"), FormScrollHandle::default)
}

pub(crate) fn bind_form_viewport(
    store: &WidgetStore,
    scope: &str,
    form_key: &str,
    el: El,
) -> El {
    let handle = ensure_scroll_reg(store, scope, form_key);
    let vp_rect = {
        let mut st = handle.0.borrow_mut();
        st.has_viewport = true;
        st.vp_rect.clone()
    };
    let st_ref = handle.clone();
    el.drawn_rect_into(&vp_rect)
        .chain_scroll_offset(move |pos: ScrollPos| {
            let mut st = st_ref.0.borrow_mut();
            st.scroll_y = pos.offset[1];
            st.scroll_max = pos.max[1];
        })
}

pub(crate) fn register_form_item_target(
    store: &WidgetStore,
    scope: &str,
    form_key: &str,
    field_name: &str,
    item_key: &str,
    control_key: Option<&str>,
    el: El,
) -> El {
    let handle = ensure_scroll_reg(store, scope, form_key);
    {
        let mut st = handle.0.borrow_mut();
        st.field_to_item_key
            .insert(field_name.to_owned(), item_key.to_owned());
        if let Some(ck) = control_key {
            st.field_to_control_key
                .insert(field_name.to_owned(), ck.to_owned());
        }
    }
    let fk = field_name.to_owned();
    el.on_layout_any(move |rect, tx| {
        let mut st = handle.0.borrow_mut();
        let vp_top = if st.has_viewport {
            let vp = st.vp_rect.get();
            if vp[2] <= 0.0 || vp[3] <= 0.0 {
                return;
            }
            vp[1]
        } else {
            0.0
        };
        let content_y = (rect[1] - vp_top) + st.scroll_y;
        st.item_content_y.insert(fk.clone(), content_y);
        let _ = ScrollSource::Programmatic;
        tx.live_only();
    })
}

/// Smoothly scrolls the enclosing `Form` viewport to `field_name` (via `Tx::scroll_to_glide` when
/// measured, falling back to `Tx::scroll_key_to`) and optionally focuses its control.
pub fn scroll_form_to_field(
    store: &WidgetStore,
    scope: &str,
    form_key: &str,
    field_name: &str,
    opts: FormScrollOptions,
    tx: &mut Tx,
) {
    let Some(handle) = store.get::<FormScrollHandle>(scope, &format!("__form_scroll/{form_key}"))
    else {
        return;
    };
    let st = handle.0.borrow();
    let item_key = st
        .field_to_item_key
        .get(field_name)
        .map_or(field_name, String::as_str);
    let dest_y = st
        .item_content_y
        .get(field_name)
        .copied()
        .map(|cy| (cy - opts.block_offset).max(0.0));
    if opts.instant {
        if let Some(y) = dest_y {
            tx.scroll_to_y(item_key, y);
        } else {
            tx.scroll_key_to(item_key, opts.block_offset);
        }
    } else if let Some(y) = dest_y {
        let glide = ScrollGlide::new().spring(FORM_SCROLL_SPRING).pre_jump(false);
        tx.scroll_to_glide(item_key, 0.0, y, glide);
    } else {
        tx.scroll_key_to(item_key, opts.block_offset);
    }
    if opts.focus
        && let Some(ctrl_key) = st.field_to_control_key.get(field_name)
    {
        tx.focus(ctrl_key, true);
    }
}

/// Validates `model`, and on failure scrolls smoothly to the first invalid field and focuses it.
pub fn submit_form_and_scroll(
    model: &mut FormModel,
    store: &WidgetStore,
    scope: &str,
    form_key: &str,
    locale: &AntLocale,
    opts: FormScrollOptions,
    tx: &mut Tx,
) -> Result<(), Vec<(String, String)>> {
    let res = model.validate_all(locale);
    if let Err(ref errs) = res
        && let Some((first_field, _)) = errs.first()
    {
        scroll_form_to_field(store, scope, form_key, first_field, opts, tx);
    }
    res
}
