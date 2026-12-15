//! Black-box external custom widget contract test.
//!
//! Strictly depends ONLY on `antd_tokens`, `antd_primitives`, and `rune` — zero imports from
//! `antd_widgets`, `antd_desktop`, or `antd_rune`. Proves an external crate can implement a
//! localized, theme-adaptive, accessible, zero-leak custom control (`ScopedPicker`) and verify
//! it end-to-end with `antd_primitives::testing::RuneTestHarness`.

#![forbid(unsafe_code)]

use std::fs;
use std::rc::Rc;
use std::sync::Arc;

use antd_primitives::icons::{AntIcon, CHECK, CLOSE_CIRCLE_FILLED, DOWN, FILTER, PLUS};
use antd_primitives::locale::is_zh_cn_tag;
use antd_primitives::{mix, prelude::*};
use antd_primitives::testing::{
    MatrixLocale, MotionCurveSpec, RuneTestHarness, ScriptBuilder, run_matrix,
};
use rune::{
    Color, Cursor, El, Icon, Key, KeyEvent, KeyHandler, PointerHandler, StateAccess, Tx,
    TxHandler, col, el, row, text,
};

// ---------------------------------------------------------------------------
// 1. CustomToken & CustomLocale extensions defined strictly outside core crates
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq)]
struct ScopedPickerTokens {
    accent: Color,
    selected_bg: Color,
    selected_hover_bg: Color,
    surface: Color,
    badge_bg: Color,
    row_height: f32,
    popup_radius: f32,
    row_radius: f32,
}

impl CustomToken for ScopedPickerTokens {
    fn derive(theme: &AntTheme) -> Self {
        let (surface, badge_bg) = if theme.dark {
            (theme.color_bg_elevated, mix(theme.primary.bg, theme.color_bg_elevated, 0.35))
        } else {
            (theme.color_bg_container, theme.primary.bg)
        };
        Self {
            accent: theme.primary.base,
            selected_bg: theme.primary.bg,
            selected_hover_bg: theme.primary.bg_hover,
            surface,
            badge_bg,
            row_height: theme.control_height,
            popup_radius: theme.border_radius_lg,
            row_radius: theme.border_radius_sm,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct ScopedPickerLocale {
    placeholder: String,
    empty_text: String,
    selected_prefix: String,
    clear_label: String,
}

impl CustomLocale for ScopedPickerLocale {
    fn for_locale(lang_tag: &str) -> Self {
        if is_zh_cn_tag(lang_tag) {
            Self {
                placeholder: "请选择作用域".into(),
                empty_text: "暂无可选项".into(),
                selected_prefix: "当前作用域".into(),
                clear_label: "清除选择".into(),
            }
        } else {
            Self {
                placeholder: "Select scope".into(),
                empty_text: "No options".into(),
                selected_prefix: "Active scope".into(),
                clear_label: "Clear selection".into(),
            }
        }
    }
}

// ---------------------------------------------------------------------------
// 2. External Custom Widget (`ScopedPicker`) built solely on public primitives
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ScopedPickerPart {
    Trigger,
    Prefix,
    ValueText,
    ClearButton,
    Suffix,
    Popup,
    OptionRow,
    EmptyState,
}

#[derive(Clone)]
struct ScopedPickerOption { value: String, label: Slot, disabled: bool }

impl ScopedPickerOption {
    fn new(value: impl Into<String>, label: impl Into<Slot>) -> Self {
        Self { value: value.into(), label: label.into(), disabled: false }
    }
    fn disabled(mut self, disabled: bool) -> Self { self.disabled = disabled; self }
    fn search_label(&self) -> &str { self.label.search_text().unwrap_or(self.value.as_str()) }
}

type PickerSelectFn = Rc<dyn Fn(StateAccess<'_>, Option<&str>, &mut Tx)>;

struct ScopedPicker {
    key: String,
    options: Vec<ScopedPickerOption>,
    value: Option<Option<String>>,
    open: Option<bool>,
    variant: Variant,
    status: Option<ValidateStatus>,
    disabled: bool,
    show_summary: bool,
    width: Option<f32>,
    placeholder: Option<String>,
    empty_text: Option<String>,
    prefix_icon: Option<IconSource>,
    parts: PartModifiers<ScopedPickerPart>,
    on_change: Option<PickerSelectFn>,
}

impl ScopedPicker {
    fn new(key: impl Into<String>, options: Vec<ScopedPickerOption>) -> Self {
        Self {
            key: key.into(),
            options,
            value: None,
            open: None,
            variant: Variant::Outlined,
            status: None,
            disabled: false,
            show_summary: false,
            width: None,
            placeholder: None,
            empty_text: None,
            prefix_icon: None,
            parts: PartModifiers::new(),
            on_change: None,
        }
    }

    fn value(mut self, value: Option<String>) -> Self { self.value = Some(value); self }
    fn open(mut self, open: bool) -> Self { self.open = Some(open); self }
    fn variant(mut self, variant: Variant) -> Self { self.variant = variant; self }
    fn status(mut self, status: ValidateStatus) -> Self { self.status = Some(status); self }
    fn disabled(mut self, disabled: bool) -> Self { self.disabled = disabled; self }
    fn show_summary(mut self, show: bool) -> Self { self.show_summary = show; self }
    fn width(mut self, w: f32) -> Self { self.width = Some(w); self }
    fn prefix_icon(mut self, icon: impl Into<IconSource>) -> Self { self.prefix_icon = Some(icon.into()); self }
    fn parts(mut self, parts: PartModifiers<ScopedPickerPart>) -> Self { self.parts = parts; self }

    fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, Option<&str>, &mut Tx) + 'static) -> Self {
        self.on_change = Some(Rc::new(move |s: StateAccess<'_>, val, tx| f(s.downcast::<S>(), val, tx)));
        self
    }

    fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let tokens = cx.theme_ext::<ScopedPickerTokens>();
        let loc = cx.locale_ext::<ScopedPickerLocale>();
        let placeholder = self.placeholder.unwrap_or_else(|| loc.placeholder.clone());
        let empty_text = self.empty_text.unwrap_or_else(|| loc.empty_text.clone());

        let disabled = self.disabled || cx.field_disabled();
        let status = self.status.or_else(|| cx.field_status());
        let size = cx.field_size().unwrap_or(theme.component_size);
        let h = theme.size_height(size);
        let pad_x = FieldChrome::default_pad_x(size);

        let trigger_key = format!("{}/trigger", self.key);
        let sel_store_key = format!("{}/sel", self.key);
        let controlled_open = self.open.is_some();
        let ctrl = PopupTriggerController::new(&self.key)
            .mode(PopupTriggerMode::Click)
            .disabled(disabled);
        let is_open = ctrl.is_open(cx, self.open);

        let controlled_idx = self.value.as_ref().map(|opt| {
            let mut m = SelectionModel::single();
            if let Some(val) = opt.as_deref() && let Some(i) = self.options.iter().position(|o| o.value == val) { m.select_only(i); }
            m
        });
        let selection = cx.store().resolve_state(cx.scope(), &sel_store_key, controlled_idx.as_ref(), SelectionModel::single);
        let selected_opt = selection.selected().iter().next().copied().and_then(|i| self.options.get(i));

        let label_el = match selected_opt {
            Some(opt) => opt.label.render_styled(cx, theme.font_base(), if disabled { theme.color_text_disabled } else { theme.color_text }),
            None => text(placeholder.clone()).font(theme.font_base()).color(if disabled { theme.color_text_disabled } else { theme.color_text_placeholder }),
        };
        let label_el = self.parts.apply_part(ScopedPickerPart::ValueText, el().grow(1.0).min_w(0.0).child(label_el), theme);

        let mut trigger = row()
            .key(trigger_key.clone()).role("combobox").label(placeholder).expanded(is_open)
            .h(h).px(pad_x).gap(6.0).center_y().focusable(!disabled).keyboard_focus_only();
        trigger = match self.width { Some(w) => trigger.w(w), None => trigger.w_fit() };
        if let Some(icon) = self.prefix_icon {
            let ic_color = if disabled { theme.color_text_disabled } else { tokens.accent };
            trigger = trigger.child(self.parts.apply_part(ScopedPickerPart::Prefix, AntIcon::new(icon).size(14.0).color(ic_color).build(cx), theme));
        }
        trigger = trigger.child(label_el);

        let (store, scope, close_handler, on_change_cb, controlled_val) = (
            cx.store().clone(), cx.scope().to_owned(),
            ctrl.close_handler(cx, controlled_open, None), self.on_change.clone(), self.value.is_some(),
        );
        if !disabled && selected_opt.is_some() {
            let (st_c, sc_c, sk_c, cb_c) = (store.clone(), scope.clone(), sel_store_key.clone(), on_change_cb.clone());
            let clear_btn = el().key(format!("{}/clear", self.key)).role("button").label(loc.clear_label.clone())
                .w(16.0).h(16.0).center().cursor(Cursor::Pointer).focusable(true).preserve_focus_on_press(true).keyboard_focus_only()
                .on_press(TxHandler::from_erased(move |s, tx| {
                    if !controlled_val { st_c.update(&sc_c, &sk_c, SelectionModel::single, |m| m.clear()); }
                    if let Some(cb) = &cb_c { cb(s, None, tx); }
                }))
                .child(AntIcon::new(&CLOSE_CIRCLE_FILLED).size(12.0).color(theme.color_text_quaternary).build(cx));
            trigger = trigger.child(self.parts.apply_part(ScopedPickerPart::ClearButton, clear_btn, theme));
        }

        let suffix_c = if disabled { theme.color_text_disabled } else { theme.color_text_quaternary };
        trigger = trigger.child(self.parts.apply_part(ScopedPickerPart::Suffix, AntIcon::new(&DOWN).size(12.0).color(suffix_c).build(cx), theme));
        trigger = PopupFrame::attach_trigger_width_observer(trigger, cx, &trigger_key, is_open);
        trigger = ctrl.attach_trigger(cx, trigger, is_open, controlled_open);
        trigger = FieldChrome::new(&trigger_key).variant(self.variant).size(size).status(status).disabled(disabled).focused(is_open).track_focus_within(false).apply(trigger, cx);

        let key_handler = Self::build_key_handler(
            cx, &self.key, &sel_store_key, &self.options, is_open, controlled_open, controlled_val,
            &ctrl, &close_handler, on_change_cb.clone(),
        );
        if !disabled {
            trigger = trigger.cursor(Cursor::Pointer).on_key_handler(key_handler.clone());
            if is_open { trigger = trigger.on_escape_handler(close_handler.clone()); }
        }
        let trigger = self.parts.apply_part(ScopedPickerPart::Trigger, trigger, theme);

        if is_open {
            let sec_close = close_handler.clone();
            let scrim = el().key(format!("{}/scrim", self.key)).role("none").absolute(0.0, 0.0).w_full().h_full()
                .on_press(close_handler.clone())
                .on_secondary_press_local_handler(PointerHandler::from_erased(move |s, _, tx| sec_close.call(s, tx)));
            cx.push_popup(scrim);

            let mut popup = PopupFrame::new(format!("{}/popup", self.key), &trigger_key)
                .width_mode(PopupWidthMode::MinTrigger).radius(tokens.popup_radius).bg(tokens.surface)
                .role("listbox").focus_return(&trigger_key).preserve_focus_on_press(true).on_close(close_handler.clone());
            if self.options.is_empty() {
                let empty_el = el().key(format!("{}/empty", self.key)).w_full().py(12.0).center()
                    .child(text(empty_text).font(theme.font_sm()).color(theme.color_text_disabled));
                popup = popup.child(self.parts.apply_part(ScopedPickerPart::EmptyState, empty_el, theme));
            } else {
                let cursor_idx = selection.cursor();
                for (idx, opt) in self.options.iter().enumerate() {
                    let is_sel = selection.is_selected(idx);
                    let row_bg = if is_sel { tokens.selected_bg } else if cursor_idx == Some(idx) { theme.color_fill_tertiary } else { Color::TRANSPARENT };
                    let txt_c = if opt.disabled { theme.color_text_disabled } else if is_sel { tokens.accent } else { theme.color_text };
                    let mut opt_row = row()
                        .key(format!("{}/opt-{idx}", self.key)).role("option").label(opt.search_label().to_owned()).a11y_selected(is_sel)
                        .w_full().h(tokens.row_height).px(10.0).gap(8.0).center_y().justify_between().radius(tokens.row_radius).fill(row_bg)
                        .focusable(!opt.disabled).preserve_focus_on_press(true).keyboard_focus_only()
                        .child(opt.label.render_styled(cx, if is_sel { theme.font_strong() } else { theme.font_base() }, txt_c));
                    if is_sel { opt_row = opt_row.child(AntIcon::new(&CHECK).size(12.0).color(tokens.accent).build(cx)); }
                    if opt.disabled {
                        opt_row = opt_row.disabled(true).cursor(Cursor::NotAllowed);
                    } else {
                        let (st_r, sc_r, sk_r, cl_r, cb_r) = (store.clone(), scope.clone(), sel_store_key.clone(), close_handler.clone(), on_change_cb.clone());
                        let picked_val = opt.value.clone();
                        opt_row = opt_row.hover_fill(if is_sel { tokens.selected_hover_bg } else { theme.color_fill_tertiary })
                            .cursor(Cursor::Pointer).on_key_handler(key_handler.clone())
                            .on_press(TxHandler::from_erased(move |mut s, tx| {
                                if !controlled_val { st_r.update(&sc_r, &sk_r, SelectionModel::single, |m| m.select_only(idx)); }
                                if let Some(cb) = &cb_r { cb(s.reborrow(), Some(picked_val.as_str()), tx); }
                                cl_r.call(s, tx);
                            }));
                    }
                    popup = popup.child(self.parts.apply_part(ScopedPickerPart::OptionRow, opt_row, theme));
                }
            }
            cx.push_popup(self.parts.apply_part(ScopedPickerPart::Popup, popup.build(cx).on_key_handler(key_handler), theme));
        }

        let summary_text = selected_opt.map_or_else(
            || loc.selected_prefix.clone(),
            |opt| format!("{}: {}", loc.selected_prefix, opt.search_label()),
        );
        let summary_inner = row()
            .key(format!("{}/summary-inner", self.key))
            .w_full().px(10.0).py(6.0).radius(tokens.row_radius).fill(tokens.badge_bg)
            .child(text(summary_text).key(format!("{}/summary-txt", self.key)).font(theme.font_sm()).color(tokens.accent));
        let summary_box = MotionPrimitives::animated_disclosure_box(summary_inner, self.show_summary, theme)
            .key(format!("{}/summary", self.key));
        self.parts.apply_root(col().key(format!("{}/root", self.key)).w_fit().gap(4.0).child(trigger).child(summary_box), theme)
    }

    #[allow(clippy::too_many_arguments)]
    fn build_key_handler(
        cx: &UiCtx, key: &str, sel_store_key: &str, options: &[ScopedPickerOption], is_open: bool,
        controlled_open: bool, controlled_val: bool, ctrl: &PopupTriggerController, close_handler: &TxHandler,
        on_change: Option<PickerSelectFn>,
    ) -> KeyHandler {
        let (store, scope, ctrl_key, key_owned, sel_key, close) = (
            cx.store().clone(), cx.scope().to_owned(), ctrl.key().to_owned(),
            key.to_owned(), sel_store_key.to_owned(), close_handler.clone(),
        );
        let meta: Vec<(String, String, bool)> = options.iter().map(|o| (o.value.clone(), o.search_label().to_owned(), o.disabled)).collect();

        KeyHandler::from_erased(move |mut s, ev: &KeyEvent, tx| {
            if !is_open {
                let open_trigger = matches!(ev.key, Key::Enter | Key::Down | Key::Up)
                    || matches!(&ev.key, Key::Text(t) if t == " ");
                if open_trigger {
                    if !controlled_open {
                        store.update(&scope, &ctrl_key, PopupTriggerState::default, |st| {
                            st.open = true;
                            st.opened_by_hover = false;
                        });
                    }
                    if let Some(idx) = meta.iter().position(|(_, _, d)| !*d) {
                        tx.focus(&format!("{key_owned}/opt-{idx}"), true);
                    }
                    return true;
                }
                return false;
            }
            if ev.key == Key::Escape { close.call(s, tx); return true; }
            let mut outcome = SelectionKeyOutcome::Ignored;
            store.update(&scope, &sel_key, SelectionModel::single, |m| {
                outcome = m.handle_key(ev, meta.len(), 4, 0.0, false, |i| meta[i].1.as_str(), |i| meta[i].2);
            });
            match outcome {
                SelectionKeyOutcome::Moved(idx) | SelectionKeyOutcome::SelectionChanged(idx) => {
                    tx.focus(&format!("{key_owned}/opt-{idx}"), true);
                    true
                }
                SelectionKeyOutcome::Activated(idx) | SelectionKeyOutcome::Toggled(idx) => {
                    if !controlled_val {
                        store.update(&scope, &sel_key, SelectionModel::single, |m| m.select_only(idx));
                    }
                    if let Some(cb) = &on_change { cb(s.reborrow(), Some(meta[idx].0.as_str()), tx); }
                    close.call(s, tx);
                    true
                }
                SelectionKeyOutcome::Ignored => false,
            }
        })
    }
}

fn demo_options() -> Vec<ScopedPickerOption> {
    vec![
        ScopedPickerOption::new("alpha", "Alpha Workspace"),
        ScopedPickerOption::new(
            "beta",
            Slot::render(|cx| {
                row().key("beta-slot").gap(6.0).center_y()
                    .child(AntIcon::new(&FILTER).size(12.0).color(cx.theme().primary.base).build(cx))
                    .child(text("Beta Cluster").font(cx.theme().font_base()))
            })
            .with_search_text("Beta Cluster"),
        ),
        ScopedPickerOption::new("locked", "Locked Archive").disabled(true),
        ScopedPickerOption::new("gamma", "Gamma Production"),
    ]
}

// ---------------------------------------------------------------------------
// 3. Contract Test Suite (`RuneTestHarness`)
// ---------------------------------------------------------------------------

#[test]
fn custom_token_and_custom_locale_derive_register_and_override() {
    let light_theme = ConfigProvider::new()
        .primary(PresetColor::Blue.seed())
        .density(DensityProfile::Standard)
        .register_token::<ScopedPickerTokens>()
        .resolve();
    let dark_theme = ConfigProvider::from_theme(&light_theme)
        .dark(true)
        .primary(PresetColor::Purple.seed())
        .density(DensityProfile::IdeDense)
        .resolve();

    assert!(light_theme.extensions.contains::<ScopedPickerTokens>());
    assert!(dark_theme.extensions.contains::<ScopedPickerTokens>());
    let lt_a = light_theme.ext::<ScopedPickerTokens>();
    assert!(Rc::ptr_eq(&lt_a, &light_theme.ext::<ScopedPickerTokens>()));

    let dt = dark_theme.ext::<ScopedPickerTokens>();
    assert_ne!(lt_a.surface, dt.surface);
    assert_ne!(lt_a.accent, dt.accent);
    assert_ne!(lt_a.badge_bg, dt.badge_bg);
    assert_eq!((lt_a.row_height, dt.row_height), (32.0, 24.0));

    let cx_en = UiCtx::standalone_with(&light_theme, &AntLocale::en_us());
    let cx_zh = cx_en.with_locale(AntLocale::zh_cn()).with_theme(dark_theme);
    assert_eq!(cx_en.locale_ext::<ScopedPickerLocale>().placeholder, "Select scope");
    assert_eq!(cx_zh.locale_ext::<ScopedPickerLocale>().placeholder, "请选择作用域");

    let custom_zh = AntLocale::zh_cn().with_ext(ScopedPickerLocale {
        placeholder: "自定义域".into(),
        empty_text: "无匹配".into(),
        selected_prefix: "已激活".into(),
        clear_label: "清空".into(),
    });
    assert_eq!(cx_zh.with_locale(custom_zh).locale_ext::<ScopedPickerLocale>().placeholder, "自定义域");
    assert_eq!(cx_zh.locale_ext::<ScopedPickerLocale>().placeholder, "请选择作用域");
}

#[test]
fn eight_way_matrix_renders_tokens_densities_and_locales() {
    #[derive(Clone, Default)]
    struct MatrixState {
        picked: Option<String>,
    }

    let dyn_icon: IconSource = Arc::new(Icon {
        name: "contract-dot",
        view: 16.0,
        body: r#"<circle cx="8" cy="8" r="5" fill="currentColor"/>"#,
    })
    .into();

    let report = run_matrix(
        (960.0, 640.0),
        MatrixState::default,
        move |_s, ui| {
            let picker = ScopedPicker::new("scope", demo_options())
                .prefix_icon(dyn_icon.clone())
                .parts(PartModifiers::new().map_root(|el, t| el.padding(2.0).radius(t.border_radius_lg)))
                .on_change(|st: &mut MatrixState, val, _| st.picked = val.map(str::to_owned))
                .build(ui);
            col().key("matrix-wrap").padding(24.0).child(picker)
        },
        |h, variant| {
            let expected_h = match variant.density {
                DensityProfile::Standard => 32.0,
                DensityProfile::IdeDense => 24.0,
                other => other.base_control_height(),
            };
            let trig = h.elements().into_iter().find(|e| e.key.as_deref() == Some("scope/trigger")).expect("trigger");
            assert!((trig.rect[3] - expected_h).abs() <= 0.5);

            let expected_bg = if variant.dark { h.theme().color_bg_elevated } else { h.theme().color_bg_container };
            assert_eq!(h.theme().ext::<ScopedPickerTokens>().surface, expected_bg);

            let expected_ph = match variant.locale {
                MatrixLocale::EnUs => "Select scope",
                MatrixLocale::ZhCn => "请选择作用域",
            };
            assert!(h.elements().into_iter().any(|e| e.text.as_deref() == Some(expected_ph)));

            h.click_key("scope/trigger");
            h.assert_no_sticky_mouse_focus();
            h.assert_no_duplicate_keys();
            let popup = h.elements().into_iter().find(|e| !e.exiting && e.key.as_deref() == Some("scope/popup")).expect("popup");
            assert_eq!(popup.fill, expected_bg);
        },
    );
    assert_eq!(report.variants.len(), 8);
}

#[test]
fn all_four_field_chrome_variants_and_field_scope_inherit_cleanly() {
    let mut h = RuneTestHarness::new(
        (),
        |_, ui| {
            let custom_icon = IconSource::custom(|ctx, size, _| {
                el().key("custom-prefix").size(size, size).radius(size * 0.5).fill(ctx.theme().success.base)
            });
            let disabled_cx = ui.with_field_context(FieldScope {
                status: Some(ValidateStatus::Error),
                disabled: true,
                size: None,
            });
            col().key("variants-col").padding(20.0).gap(12.0)
                .child(ScopedPicker::new("v-out", demo_options()).variant(Variant::Outlined).width(200.0).prefix_icon(&PLUS).build(ui))
                .child(ScopedPicker::new("v-fill-rest", demo_options()).variant(Variant::Filled).width(200.0).prefix_icon(&PLUS).build(ui))
                .child(ScopedPicker::new("v-fill-open", demo_options()).variant(Variant::Filled).open(true).width(200.0).prefix_icon(&PLUS).build(ui))
                .child(ScopedPicker::new("v-under", demo_options()).variant(Variant::Underlined).width(200.0).prefix_icon(&PLUS).build(ui))
                .child(ScopedPicker::new("v-none", demo_options()).variant(Variant::Borderless).width(200.0).prefix_icon(custom_icon).build(ui))
                .child(ScopedPicker::new("v-dis", demo_options()).status(ValidateStatus::Warning).width(200.0).build(&disabled_cx))
                .child(ScopedPicker::new("v-prop-dis", Vec::new()).disabled(true).width(200.0).build(ui))
        },
        (720.0, 520.0),
    );
    h.set_motion(false);
    h.assert_no_duplicate_keys();

    let theme = h.theme();
    let el_of = |key: &str| h.elements().into_iter().find(|e| e.key.as_deref() == Some(key)).expect(key);
    assert_eq!(el_of("v-out/trigger").fill, theme.components.input_bg);
    assert_eq!(el_of("v-fill-rest/trigger").fill, theme.color_fill_tertiary);
    assert_eq!(el_of("v-fill-open/trigger").fill, theme.color_bg_container);
    assert_eq!(el_of("v-under/trigger").fill, theme.components.input_bg);
    assert_eq!(el_of("v-none/trigger").fill, Color::TRANSPARENT);
    assert_eq!(el_of("v-dis/trigger").fill, theme.color_bg_container_disabled);
    assert_eq!(el_of("v-prop-dis/trigger").fill, theme.color_bg_container_disabled);
    assert!(h.find("custom-prefix").is_some());

    h.click_key("v-dis/trigger");
    assert!(h.find("v-dis/popup").is_none());
}

#[test]
fn multiframe_pointer_press_hold_popup_pick_escape_and_focus_return() {
    #[derive(Clone, Default)]
    struct PickState {
        last_picked: Option<String>,
        controlled: Option<String>,
    }

    let mut h = RuneTestHarness::new(
        PickState { last_picked: None, controlled: Some("alpha".into()) },
        |st, ui| {
            col().key("root").padding(24.0).gap(12.0)
                .child(
                    ScopedPicker::new("pick", demo_options())
                        .prefix_icon(&PLUS)
                        .on_change(|s: &mut PickState, val, _| s.last_picked = val.map(str::to_owned))
                        .build(ui),
                )
                .child(
                    ScopedPicker::new("ctrl", demo_options())
                        .value(st.controlled.clone())
                        .on_change(|s: &mut PickState, val, _| s.controlled = val.map(str::to_owned))
                        .build(ui),
                )
        },
        (800.0, 500.0),
    );
    h.runtime_mut().set_tab_visits_controls(true);

    // 1. Mouse click opens popup without sticky focus; multi-frame press-hold picks Beta; clear resets it.
    h.click_key("pick/trigger");
    h.assert_no_sticky_mouse_focus();
    h.pump_until_idle(1.0 / 60.0, 30);
    assert!(h.find("pick/popup").is_some());

    h.press_hold_release("pick/opt-1", 4, 1.0 / 60.0);
    h.pump_until_idle(1.0 / 60.0, 30);
    assert_eq!(h.state().last_picked.as_deref(), Some("beta"));
    assert!(h.find("pick/popup").is_none());
    h.assert_no_sticky_mouse_focus();

    h.click_key("pick/clear");
    assert_eq!(h.state().last_picked, None);
    h.click_key("ctrl/clear");
    assert_eq!(h.state().controlled, None);

    // 2. Click open then click outside scrim closes popup cleanly.
    h.click_key("pick/trigger");
    h.pump_until_idle(1.0 / 60.0, 30);
    assert!(h.find("pick/popup").is_some());
    h.click_at(680.0, 420.0);
    h.pump_until_idle(1.0 / 60.0, 30);
    assert!(h.find("pick/popup").is_none());
    h.assert_no_sticky_mouse_focus();

    // 3. Keyboard Tab -> Enter opens & focuses option -> Down skips disabled -> Escape returns focus.
    h.press_key(Key::Tab);
    assert_eq!(h.runtime().presented_focus_key(), Some("pick/trigger"));
    h.press_key(Key::Enter);
    h.pump_until_idle(1.0 / 60.0, 30);
    assert!(h.find("pick/popup").is_some());
    assert_eq!(h.runtime().presented_focus_key(), Some("pick/opt-0"));

    h.press_key(Key::Down);
    h.press_key(Key::Down);
    h.press_key(Key::Down);
    assert_eq!(h.runtime().presented_focus_key(), Some("pick/opt-3"));

    h.press_key(Key::Escape);
    h.pump_until_idle(1.0 / 60.0, 30);
    assert!(h.find("pick/popup").is_none());
    h.assert_focus_returned("pick/trigger");
    h.assert_no_duplicate_keys();
}

#[test]
fn motion_convergence_zero_fps_idle_and_reduced_motion() {
    #[derive(Clone, Default)]
    struct MotionState {
        summary_open: bool,
    }

    let mut h = RuneTestHarness::new(
        MotionState::default(),
        |st, ui| {
            let picker = ScopedPicker::new("mot", demo_options())
                .show_summary(st.summary_open)
                .build(ui);
            col().key("mot-wrap").padding(24.0).child(picker)
        },
        (700.0, 460.0),
    );

    h.click_key("mot/trigger");
    h.assert_motion_curve_and_zero_fps_idle("mot/popup", 1.0 / 60.0, 0.70);

    h.click_at(640.0, 420.0);
    h.pump_until_idle(1.0 / 60.0, 30);
    h.assert_motion_and_reduced_motion(
        MotionCurveSpec::new("mot/summary", 1.0 / 60.0, 0.35),
        |harness| {
            harness.update_state(|s, tx| {
                s.summary_open = false;
                tx.settle();
            });
            harness.pump_rendered_frames(1, 1.0 / 60.0);
        },
        |harness| {
            harness.update_state(|s, tx| {
                s.summary_open = true;
                tx.animated();
            });
        },
    );
}

#[test]
fn unmounted_widget_store_gc_and_preserve_scope() {
    #[derive(Clone)]
    struct GcState {
        mount_ephemeral: bool,
        mount_keep_alive: bool,
    }

    let mut h = RuneTestHarness::new(
        GcState { mount_ephemeral: true, mount_keep_alive: true },
        |st, ui| {
            let mut root = col().key("gc-root").padding(20.0).gap(12.0);
            if st.mount_ephemeral {
                let eph_cx = ui.with_scope("ephemeral");
                root = root.child(ScopedPicker::new("eph-p", demo_options()).build(&eph_cx));
            }
            if st.mount_keep_alive {
                let ka_cx = ui.with_scope("keep-alive");
                root = root.child(ScopedPicker::new("ka-p", demo_options()).build(&ka_cx));
            }
            root
        },
        (720.0, 400.0),
    );

    for (trig, opt) in [("eph-p/trigger", "eph-p/opt-0"), ("ka-p/trigger", "ka-p/opt-0")] {
        h.click_key(trig);
        h.pump_until_idle(1.0 / 60.0, 30);
        h.press_hold_release(opt, 2, 1.0 / 60.0);
        h.pump_until_idle(1.0 / 60.0, 30);
    }
    assert!(h.store().active_entry_count() > 0);
    h.assert_no_duplicate_keys();

    h.store().preserve_scope("keep-alive");
    h.update_state(|s, _| {
        s.mount_ephemeral = false;
        s.mount_keep_alive = false;
    });
    h.pump_grace_epochs(1.0 / 60.0);
    assert!(h.store().get::<SelectionModel>("ephemeral", "eph-p/sel").is_none());
    assert!(h.store().get::<SelectionModel>("keep-alive", "ka-p/sel").is_some());

    h.store().release_scope("keep-alive");
    h.pump_grace_epochs(1.0 / 60.0);
    h.assert_store_gc_clean(0);
}

#[test]
fn script_builder_emits_bom_free_utf8_json_for_scoped_picker() {
    let mut sb = ScriptBuilder::new();
    sb.move_to("pick/trigger")
        .click("pick/trigger")
        .wait(0.25)
        .click_hold("pick/opt-1", 0.08)
        .mark("picked")
        .key("Tab")
        .key("Enter")
        .key("ArrowDown")
        .key("Escape")
        .mark("closed");

    let bytes = sb.to_json_bytes();
    assert!(!bytes.starts_with(&[0xEF, 0xBB, 0xBF]), "must be BOM-free UTF-8");
    let text = std::str::from_utf8(&bytes).expect("valid UTF-8");
    assert!(text.starts_with('{') && text.contains("\"events\"") && text.contains("\"pick/trigger\""));
    assert!(text.contains("\"Escape\"") && text.contains("\"closed\""));
    assert_eq!(sb.events().len(), 9);

    let out_path = std::env::temp_dir().join("antd_primitives_contract").join("scoped_picker_script.json");
    sb.write_utf8_no_bom(&out_path).expect("write BOM-free script");
    assert_eq!(fs::read(&out_path).expect("read written script"), bytes);
    let _ = fs::remove_dir_all(out_path.parent().expect("parent dir"));
}
