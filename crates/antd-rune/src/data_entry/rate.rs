//! Ant Design `Rate` 5-star interactive rating control (`Data Entry`) with `allow_half`,
//! `allow_clear`, `tooltips`, custom character / icon, keyboard navigation, and uncontrolled fallback.

use std::rc::Rc;

use rune::{Color, Cursor, El, Key, KeyEvent, KeyHandler, Tx, el, row, text};

use crate::context::UiCtx;
use crate::icons::AntIcon;
use crate::primitives::IconSource;
use crate::types::{ComponentSize, hex};

#[derive(Clone, Copy)]
struct RateUiState(f32);

#[derive(Clone)]
enum RateChar {
    DefaultStar,
    Icon(IconSource),
    Icons(Vec<IconSource>),
    Text(String),
    Texts(Vec<String>),
}

/// Ant Design `Rate` interactive rating control supporting `allow_half`, `allow_clear`,
/// `tooltips`, custom `character` / `character_icon`, keyboard arrows, and uncontrolled fallback.
pub struct Rate {
    key: String,
    value: f32,
    count: usize,
    size: Option<ComponentSize>,
    allow_half: bool,
    allow_clear: bool,
    disabled: bool,
    tooltips: Vec<String>,
    character: RateChar,
    color: Option<Color>,
    on_change: Option<Rc<dyn Fn(rune::StateAccess<'_>, f32, &mut Tx)>>,
}

impl Rate {
    pub fn new(key: impl Into<String>, value: f32) -> Self {
        Self {
            key: key.into(),
            value,
            count: 5,
            size: None,
            allow_half: false,
            allow_clear: true,
            disabled: false,
            tooltips: Vec::new(),
            character: RateChar::DefaultStar,
            color: None,
            on_change: None,
        }
    }

    pub fn count(mut self, count: usize) -> Self {
        self.count = count.clamp(1, 10);
        self
    }

    pub fn size(mut self, size: ComponentSize) -> Self {
        self.size = Some(size);
        self
    }

    pub fn allow_half(mut self, allow: bool) -> Self {
        self.allow_half = allow;
        self
    }

    pub fn allow_clear(mut self, allow: bool) -> Self {
        self.allow_clear = allow;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Hover tooltip text for each star (1-based index `idx` maps to `tooltips[idx - 1]`).
    pub fn tooltips<I, S>(mut self, tips: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.tooltips = tips.into_iter().map(Into::into).collect();
        self
    }

    /// Custom text character (e.g. `"A"` or `"好"`) replacing the default star.
    pub fn character(mut self, ch: impl Into<String>) -> Self {
        self.character = RateChar::Text(ch.into());
        self
    }

    /// Per-star custom text characters (e.g. `["1", "2", "3", "4", "5"]`).
    pub fn character_list<I, S>(mut self, chars: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.character = RateChar::Texts(chars.into_iter().map(Into::into).collect());
        self
    }

    /// Custom official or custom SVG icon (e.g. `&icons::HEART_FILLED` or `IconSource`) replacing the default star.
    pub fn character_icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.character = RateChar::Icon(icon.into());
        self
    }

    /// Per-star custom SVG icons (matching `character={({ index }) => customIcons[index]}`).
    pub fn character_icons<I, T>(mut self, icons: I) -> Self
    where
        I: IntoIterator<Item = T>,
        T: Into<IconSource>,
    {
        self.character = RateChar::Icons(icons.into_iter().map(Into::into).collect());
        self
    }

    /// Custom active color (defaults to official Ant Design `yellow6` `#FADB14`).
    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, f32, &mut Tx) + 'static) -> Self {
        self.on_change = Some(Rc::new(move |s: rune::StateAccess<'_>, v, tx| {
            f(s.downcast::<S>(), v, tx);
        }));
        self
    }

    fn render_glyph(&self, idx: usize, sz: f32, col: Color, cx: &UiCtx) -> El {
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
            RateChar::Text(t) => text(t.clone())
                .font(rune::TextStyle::new(sz, 600.0).lh(sz))
                .color(col),
            RateChar::Texts(list) => {
                let t = list.get(idx - 1).cloned().unwrap_or_else(|| idx.to_string());
                text(t).font(rune::TextStyle::new(sz * 0.85, 600.0).lh(sz)).color(col)
            }
        }
    }

    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let store = cx.store();
        let scope = cx.scope();

        let active_gold = self.color.unwrap_or_else(|| hex(0xFADB14));
        let inactive = theme.color_fill_secondary;
        let star_sz = match self.size.unwrap_or(ComponentSize::Middle) {
            ComponentSize::Small => (theme.control_height_sm * 0.625).round(),
            ComponentSize::Middle => (theme.control_height * 0.625).round(),
            ComponentSize::Large => (theme.control_height_lg * 0.625).round(),
        };
        let half_w = star_sz * 0.5;
        let max_stars = self.count as f32;
        let step_r = if self.allow_half { 0.5 } else { 1.0 };

        let cur_val = if self.on_change.is_some() {
            self.value
        } else {
            store
                .get::<RateUiState>(scope, &self.key)
                .map(|s| s.0)
                .unwrap_or(self.value)
        };

        let k_emit = self.key.clone();
        let user_cb = self.on_change.clone();
        let store_emit = store.clone();
        let scope_emit = scope.to_owned();
        let emit: Rc<dyn Fn(rune::StateAccess<'_>, f32, &mut Tx)> = Rc::new(move |s, v, tx| {
            if let Some(cb) = &user_cb {
                cb(s, v, tx);
            } else {
                store_emit.set(&scope_emit, &k_emit, RateUiState(v));
            }
        });

        let mut r = row()
            .key(self.key.clone())
            .role("radiogroup")
            .label("Rating")
            .w_fit()
            .gap(8.0)
            .center_y();

        for idx in 1..=self.count {
            let f_idx = idx as f32;
            let full = cur_val >= f_idx - 0.05;
            let half = self.allow_half && !full && cur_val >= f_idx - 0.55;
            let full_target = if self.allow_clear && (cur_val - f_idx).abs() < 0.01 {
                0.0
            } else {
                f_idx
            };

            let tip_opt = self.tooltips.get(idx - 1).cloned();
            let aria_lbl = tip_opt.clone().unwrap_or_else(|| format!("{idx} stars"));

            let mut star = el()
                .key(format!("{}/star-{idx}", self.key))
                .role("radio")
                .label(aria_lbl)
                .checked(full || half)
                .w(star_sz)
                .h(star_sz)
                .center()
                .focusable(!self.disabled)
                .keyboard_focus_only()
                .child(self.render_glyph(idx, star_sz, if full { active_gold } else { inactive }, cx));

            if half {
                star = star.child(
                    el().w(half_w).h(star_sz).absolute(0.0, 0.0).clip_rounded(0.0).child(
                        el().w(star_sz)
                            .h(star_sz)
                            .center()
                            .child(self.render_glyph(idx, star_sz, active_gold, cx)),
                    ),
                );
            }

            if !self.disabled {
                star = star.cursor(Cursor::Pointer).hover_scale(1.1);
                if let Some(tip_text) = tip_opt {
                    let bubble = theme.apply_shadow(
                        el().px(8.0)
                            .py(3.0)
                            .center()
                            .radius(theme.border_radius_sm)
                            .fill(theme.color_bg_spotlight)
                            .child(
                                text(tip_text)
                                    .font(theme.font_sm())
                                    .color(theme.color_text_light_solid),
                            ),
                        &theme.box_shadow_tertiary,
                    );
                    star = star.hover_group_pointer().child(
                        row()
                            .w(96.0)
                            .center()
                            .absolute((star_sz - 96.0) * 0.5, -30.0)
                            .group_opacity(0.0, 1.0)
                            .inert()
                            .child(bubble),
                    );
                }

                let (h_star, h_key) = (emit.clone(), emit.clone());
                star = star
                    .on_press(rune::TxHandler::from_erased(move |s, tx| h_star(s, full_target, tx)))
                    .on_key_handler(KeyHandler::from_erased(move |s, ev: &KeyEvent, tx| match ev.key {
                        Key::Right | Key::Up => {
                            h_key(s, (cur_val + step_r).clamp(0.0, max_stars), tx);
                            true
                        }
                        Key::Left | Key::Down => {
                            h_key(s, (cur_val - step_r).clamp(0.0, max_stars), tx);
                            true
                        }
                        Key::Home => {
                            h_key(s, 0.0, tx);
                            true
                        }
                        Key::End => {
                            h_key(s, max_stars, tx);
                            true
                        }
                        _ => false,
                    }));

                if self.allow_half {
                    let half_val = f_idx - 0.5;
                    let half_target = if self.allow_clear && (cur_val - half_val).abs() < 0.01 {
                        0.0
                    } else {
                        half_val
                    };
                    let (h_left, h_right) = (emit.clone(), emit.clone());
                    let left_zone = el()
                        .key(format!("{}/star-{idx}-half", self.key))
                        .role("button")
                        .label(format!("{half_val:.1} stars"))
                        .w(half_w)
                        .h(star_sz)
                        .absolute(0.0, 0.0)
                        .cursor(Cursor::Pointer)
                        .focusable(false)
                        .on_press(rune::TxHandler::from_erased(move |s, tx| h_left(s, half_target, tx)));
                    let right_zone = el()
                        .key(format!("{}/star-{idx}-full", self.key))
                        .role("button")
                        .label(format!("{idx} stars"))
                        .w(half_w)
                        .h(star_sz)
                        .absolute(half_w, 0.0)
                        .cursor(Cursor::Pointer)
                        .focusable(false)
                        .on_press(rune::TxHandler::from_erased(move |s, tx| h_right(s, full_target, tx)));
                    star = star.child(left_zone).child(right_zone);
                }
            } else {
                star = star.disabled(true).cursor(Cursor::NotAllowed);
            }
            r = r.child(star);
        }
        r
    }
}
