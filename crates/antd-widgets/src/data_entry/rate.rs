//! Ant Design `Rate` 5-star interactive rating control (`Data Entry`) with `allow_half`,
//! `allow_clear`, `tooltips`, custom `character` `Slot` / index fn / icon, `font_size`,
//! `on_hover_change`, keyboard arrows, `RatePart`, and uncontrolled fallback.

use std::rc::Rc;

use rune::{BoolHandler, Color, Cursor, El, Key, KeyEvent, KeyHandler, TextStyle, Tx, el, row, text};

use crate::context::UiCtx;
use crate::icons::AntIcon;
use crate::primitives::{IconSource, PartModifiers, Slot};
use crate::theme::{AntTheme, AntThemeExt};
use crate::types::{ComponentSize, hex};

/// Stabilized semantic sub-parts for `Rate`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RatePart {
    Root,
    Star,
    StarFirst,
    StarSecond,
}

#[derive(Clone, Copy, Default)]
struct RateUiState {
    value: Option<f32>,
    hover_val: Option<f32>,
    cleaned_val: Option<f32>,
}

#[derive(Clone)]
enum RateChar {
    DefaultStar,
    Icon(IconSource),
    Icons(Vec<IconSource>),
    Text(String),
    Texts(Vec<String>),
    Slot(Slot),
    IndexFn(Rc<dyn Fn(usize, &UiCtx) -> El>),
}

/// Ant Design `Rate` interactive rating control supporting `allow_half`, `allow_clear`,
/// `tooltips`, custom `character` (`Slot`, index fn, string, or `IconSource`), keyboard arrows,
/// `RatePart`, and uncontrolled fallback.
pub struct Rate {
    key: String,
    value: f32,
    count: usize,
    size: Option<ComponentSize>,
    star_size: Option<f32>,
    allow_half: bool,
    allow_clear: bool,
    disabled: bool,
    tooltips: Vec<String>,
    character: RateChar,
    color: Option<Color>,
    on_change: Option<Rc<dyn Fn(rune::StateAccess<'_>, f32, &mut Tx)>>,
    on_hover_change: Option<Rc<dyn Fn(rune::StateAccess<'_>, Option<f32>, &mut Tx)>>,
    parts: PartModifiers<RatePart>,
}

impl Rate {
    pub fn new(key: impl Into<String>, value: f32) -> Self {
        Self {
            key: key.into(),
            value,
            count: 5,
            size: None,
            star_size: None,
            allow_half: false,
            allow_clear: true,
            disabled: false,
            tooltips: Vec::new(),
            character: RateChar::DefaultStar,
            color: None,
            on_change: None,
            on_hover_change: None,
            parts: PartModifiers::new(),
        }
    }

    pub fn count(mut self, count: usize) -> Self { self.count = count.clamp(1, 10); self }
    pub fn size(mut self, size: ComponentSize) -> Self { self.size = Some(size); self }
    pub fn font_size(mut self, px: f32) -> Self { self.star_size = Some(px.max(10.0)); self }
    pub fn star_size(mut self, px: f32) -> Self { self.star_size = Some(px.max(10.0)); self }
    pub fn allow_half(mut self, allow: bool) -> Self { self.allow_half = allow; self }
    pub fn allow_clear(mut self, allow: bool) -> Self { self.allow_clear = allow; self }
    pub fn disabled(mut self, disabled: bool) -> Self { self.disabled = disabled; self }

    pub fn tooltips<I, S>(mut self, tips: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.tooltips = tips.into_iter().map(Into::into).collect();
        self
    }

    pub fn character(mut self, ch: impl Into<String>) -> Self {
        self.character = RateChar::Text(ch.into());
        self
    }

    /// Custom character rendered from any [`Slot`] (`Slot::text`, `Slot::el`, `Slot::render`).
    pub fn character_slot(mut self, slot: impl Into<Slot>) -> Self {
        self.character = RateChar::Slot(slot.into());
        self
    }

    /// Per-star custom renderer receiving 0-based index (`0..count`) and `&UiCtx`.
    pub fn character_fn(mut self, f: impl Fn(usize, &UiCtx) -> El + 'static) -> Self {
        self.character = RateChar::IndexFn(Rc::new(f));
        self
    }

    pub fn character_list<I, S>(mut self, chars: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.character = RateChar::Texts(chars.into_iter().map(Into::into).collect());
        self
    }

    pub fn character_icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.character = RateChar::Icon(icon.into());
        self
    }

    pub fn character_icons<I, T>(mut self, icons: I) -> Self
    where
        I: IntoIterator<Item = T>,
        T: Into<IconSource>,
    {
        self.character = RateChar::Icons(icons.into_iter().map(Into::into).collect());
        self
    }

    pub fn color(mut self, color: Color) -> Self { self.color = Some(color); self }

    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, f32, &mut Tx) + 'static) -> Self {
        self.on_change = Some(Rc::new(move |s: rune::StateAccess<'_>, v, tx| f(s.downcast::<S>(), v, tx)));
        self
    }

    pub fn on_hover_change<S: 'static>(
        mut self,
        f: impl Fn(&mut S, Option<f32>, &mut Tx) + 'static,
    ) -> Self {
        self.on_hover_change = Some(Rc::new(move |s: rune::StateAccess<'_>, v, tx| f(s.downcast::<S>(), v, tx)));
        self
    }

    pub fn parts(mut self, parts: PartModifiers<RatePart>) -> Self { self.parts.extend_from(parts); self }
    pub fn map_part(mut self, part: RatePart, f: impl Fn(El, &AntTheme) -> El + 'static) -> Self {
        self.parts.push_part(part, f); self
    }
    pub fn map_root(mut self, f: impl Fn(El, &AntTheme) -> El + 'static) -> Self {
        self.parts.push_root(f); self
    }

    fn render_glyph(&self, idx: usize, sz: f32, col: Color, cx: &UiCtx) -> El {
        let style = TextStyle::new(sz, 400.0).lh(sz);
        match &self.character {
            RateChar::DefaultStar => AntIcon::new(&crate::icons::STAR_FILLED).size(sz).color(col).build(cx),
            RateChar::Icon(ic) => AntIcon::new(ic.clone()).size(sz).color(col).build(cx),
            RateChar::Icons(list) => {
                let ic = list
                    .get(idx - 1)
                    .or_else(|| list.last())
                    .cloned()
                    .unwrap_or_else(|| IconSource::from(&crate::icons::STAR_FILLED));
                AntIcon::new(ic).size(sz).color(col).build(cx)
            }
            RateChar::Text(t) => text(t.clone()).font(style).color(col),
            RateChar::Texts(list) => {
                let t = list.get(idx - 1).cloned().unwrap_or_else(|| idx.to_string());
                text(t).font(TextStyle::new(sz, 400.0).lh(sz)).color(col)
            }
            RateChar::Slot(slot) => slot.render_styled(cx, style, col),
            RateChar::IndexFn(f) => el().center().color(col).child(f(idx - 1, cx)),
        }
    }

    pub fn build(mut self, cx: &UiCtx) -> El {
        self.disabled = self.disabled || cx.field_disabled();
        self.size = self.size.or(cx.field_size());
        let theme = cx.theme();
        let store = cx.store();
        let scope = cx.scope();

        let active_gold = self.color.unwrap_or_else(|| hex(0xFADB14));
        let inactive = theme.color_fill_secondary;
        let star_sz = self.star_size.unwrap_or_else(|| match self.size.unwrap_or(ComponentSize::Middle) {
            ComponentSize::Small => (theme.control_height_sm * 0.625).round(),
            ComponentSize::Middle => (theme.control_height * 0.625).round(),
            ComponentSize::Large => (theme.control_height_lg * 0.625).round(),
        });
        let box_w = match &self.character {
            RateChar::Text(t) if t.is_ascii() && t.len() == 1 => (star_sz * 0.70).round().max(12.0),
            RateChar::Texts(list) if list.iter().all(|t| t.is_ascii() && t.len() == 1) => (star_sz * 0.65).round().max(12.0),
            _ => star_sz,
        };
        let half_w = box_w * 0.5;
        let max_stars = self.count as f32;
        let step_r = if self.allow_half { 0.5 } else { 1.0 };

        let ui = store.get::<RateUiState>(scope, &self.key).unwrap_or_default();
        let committed_val = if self.on_change.is_some() { self.value } else { ui.value.unwrap_or(self.value) };
        let display_val = if !self.disabled { ui.hover_val.unwrap_or(committed_val) } else { committed_val };

        let (k_emit, store_emit, scope_emit) = (self.key.clone(), store.clone(), scope.to_owned());
        let user_cb = self.on_change.clone();
        let emit: Rc<dyn Fn(rune::StateAccess<'_>, f32, f32, &mut Tx)> = Rc::new(move |s, v, clicked_at, tx| {
            let cleared = v == 0.0 && clicked_at > 0.0;
            store_emit.update(&scope_emit, &k_emit, RateUiState::default, |u| {
                if user_cb.is_none() {
                    u.value = Some(v);
                }
                if cleared {
                    u.hover_val = None;
                    u.cleaned_val = Some(clicked_at);
                } else {
                    u.cleaned_val = None;
                }
            });
            if let Some(cb) = &user_cb {
                cb(s, v, tx);
            }
        });
        let emit_hov: Rc<dyn Fn(rune::StateAccess<'_>, Option<f32>, &mut Tx)> = {
            let (k_h, st_h, sc_h, u_hc) = (self.key.clone(), store.clone(), scope.to_owned(), self.on_hover_change.clone());
            Rc::new(move |s, hv, tx| {
                let mut changed = false;
                let mut eff_hv = hv;
                st_h.update(&sc_h, &k_h, RateUiState::default, |u| {
                    if let Some(c) = u.cleaned_val {
                        if hv.is_some_and(|v| (v - c).abs() < 0.01) {
                            eff_hv = None;
                        } else {
                            u.cleaned_val = None;
                        }
                    }
                    if u.hover_val != eff_hv {
                        u.hover_val = eff_hv;
                        changed = true;
                    }
                });
                if let Some(cb) = &u_hc {
                    cb(s, eff_hv, tx);
                } else if !changed {
                    tx.live_only();
                }
            })
        };

        let mut r = row()
            .key(self.key.clone())
            .role("radiogroup")
            .label("Rating")
            .w_fit()
            .gap(8.0)
            .center_y();

        for idx in 1..=self.count {
            let f_idx = idx as f32;
            let full = display_val >= f_idx - 0.05;
            let half = self.allow_half && !full && display_val >= f_idx - 0.55;
            let full_target = if self.allow_clear && (committed_val - f_idx).abs() < 0.01 { 0.0 } else { f_idx };

            let tip_opt = self.tooltips.get(idx - 1).cloned();
            let aria_lbl = tip_opt.clone().unwrap_or_else(|| format!("{idx} stars"));

            let mut star = el()
                .key(format!("{}/star-{idx}", self.key))
                .role("radio")
                .label(aria_lbl)
                .checked(full || half)
                .w(box_w)
                .h(star_sz)
                .center()
                .focusable(!self.disabled)
                .keyboard_focus_only()
                .child(self.render_glyph(idx, star_sz, if full { active_gold } else { inactive }, cx));

            if half {
                let first_half = el()
                    .w(half_w)
                    .h(star_sz)
                    .absolute(0.0, 0.0)
                    .clip_x()
                    .child(
                        el().w(0.0)
                            .h(0.0)
                            .absolute(0.0, 0.0)
                            .child(
                                el().w(box_w)
                                    .h(star_sz)
                                    .center()
                                    .child(self.render_glyph(idx, star_sz, active_gold, cx)),
                            ),
                    );
                star = star.child(self.parts.apply_part(RatePart::StarFirst, first_half, theme));
            }

            if !self.disabled {
                star = star.cursor(Cursor::Pointer).hover_scale(1.1);
                if let Some(tip_text) = tip_opt {
                    let bubble = theme.apply_shadow(
                        el().px(8.0).py(3.0).center().radius(theme.border_radius_sm).fill(theme.color_bg_spotlight)
                            .child(text(tip_text).font(theme.font_sm()).color(theme.color_text_light_solid)),
                        &theme.box_shadow_tertiary,
                    );
                    star = star.hover_group_pointer().child(
                        el().w(0.0).h(0.0).absolute(0.0, 0.0).inert().child(
                            row().w(96.0).center().absolute((box_w - 96.0) * 0.5, -30.0)
                                .group_opacity(0.0, 1.0).inert().child(bubble),
                        ),
                    );
                }

                let (h_star, h_key) = (emit.clone(), emit.clone());
                star = star
                    .on_press(rune::TxHandler::from_erased(move |s, tx| h_star(s, full_target, f_idx, tx)))
                    .on_key_handler(KeyHandler::from_erased(move |s, ev: &KeyEvent, tx| match ev.key {
                        Key::Right | Key::Up => { h_key(s, (committed_val + step_r).clamp(0.0, max_stars), 0.0, tx); true }
                        Key::Left | Key::Down => { h_key(s, (committed_val - step_r).clamp(0.0, max_stars), 0.0, tx); true }
                        Key::Home => { h_key(s, 0.0, 0.0, tx); true }
                        Key::End => { h_key(s, max_stars, 0.0, tx); true }
                        _ => false,
                    }));

                if self.allow_half {
                    let half_val = f_idx - 0.5;
                    let half_target = if self.allow_clear && (committed_val - half_val).abs() < 0.01 { 0.0 } else { half_val };
                    let (h_left, h_right) = (emit.clone(), emit.clone());
                    let (eh_l, eh_r) = (emit_hov.clone(), emit_hov.clone());
                    let left_zone = el()
                        .key(format!("{}/star-{idx}-half", self.key)).role("button").label(format!("{half_val:.1} stars"))
                        .w(half_w).h(star_sz).absolute(0.0, 0.0).cursor(Cursor::Pointer).focusable(false)
                        .on_hover_change_handler(BoolHandler::from_erased(move |s, inside, tx| {
                            eh_l(s, inside.then_some(half_val), tx);
                        }))
                        .on_press(rune::TxHandler::from_erased(move |s, tx| h_left(s, half_target, half_val, tx)));
                    let right_zone = el()
                        .key(format!("{}/star-{idx}-full", self.key)).role("button").label(format!("{idx} stars"))
                        .w(half_w).h(star_sz).absolute(half_w, 0.0).cursor(Cursor::Pointer).focusable(false)
                        .on_hover_change_handler(BoolHandler::from_erased(move |s, inside, tx| {
                            eh_r(s, inside.then_some(f_idx), tx);
                        }))
                        .on_press(rune::TxHandler::from_erased(move |s, tx| h_right(s, full_target, f_idx, tx)));
                    star = star
                        .child(self.parts.apply_part(RatePart::StarFirst, left_zone, theme))
                        .child(self.parts.apply_part(RatePart::StarSecond, right_zone, theme));
                } else {
                    let eh = emit_hov.clone();
                    star = star.on_hover_change_handler(BoolHandler::from_erased(move |s, inside, tx| {
                        eh(s, inside.then_some(f_idx), tx);
                    }));
                }
            } else {
                star = star.disabled(true).cursor(Cursor::Default);
            }
            r = r.child(self.parts.apply_part(RatePart::Star, star, theme));
        }

        if !self.disabled {
            let eh_out = emit_hov;
            r = r.on_hover_change_handler(BoolHandler::from_erased(move |s, inside, tx| {
                if !inside {
                    eh_out(s, None, tx);
                } else {
                    tx.live_only();
                }
            }));
        }
        self.parts.apply_root(r, theme)
    }
}
