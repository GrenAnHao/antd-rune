//! Ant Design `Badge` and `BadgeRibbon` (`Data Display`) with rolling digit counter
//! transitions, concentric anti-aliased dots, presets/CSS color parsing, standalone & offset
//! positioning, `title` hover tooltip, and `BadgePart` customization.

use std::sync::OnceLock;

use rune::{Color, El, ElementShader, LoopSpec, ShaderSpec, ShaderUniforms, Transition, el, row, text};

use crate::context::UiCtx;
use crate::data_display::tooltip::Tooltip;
use crate::icons::AntIcon;
use crate::primitives::{IconSource, PartModifiers};
use crate::theme::AntTheme;
use crate::types::{PresetColor, hex, linear_to_srgb, mix, rgba};

/// Semantic sub-part keys for customizing `Badge`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BadgePart {
    Root,
    Indicator,
    Content,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct BadgeRollState {
    last_count: u32,
    dir: i8,
    initialized: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BadgeStatus {
    Success,
    Processing,
    Default,
    Error,
    Warning,
}

impl BadgeStatus {
    fn color(self, theme: &AntTheme) -> Color {
        match self {
            Self::Success => theme.success.base,
            Self::Processing => theme.info.base,
            Self::Default => theme.color_text_placeholder,
            Self::Error => theme.error.base,
            Self::Warning => theme.warning.base,
        }
    }
}

/// Ant Design `Badge` count pill size (`Default` = 20px, `Small` = 14px).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum BadgeSize {
    #[default]
    Default,
    Small,
}

/// Parses CSS `#RGB`, `#RRGGBB`, `rgb(...)`, `hsl(...)`, or `hwb(...)` strings for colorful badges (`badge/demo/colorful.tsx`).
pub fn parse_css_color(spec: &str) -> Option<Color> {
    let s = spec.trim();
    if let Some(h) = s.strip_prefix('#') {
        if h.len() == 3 {
            let mut chars = h.chars();
            let r = chars.next()?.to_digit(16)? as u8;
            let g = chars.next()?.to_digit(16)? as u8;
            let b = chars.next()?.to_digit(16)? as u8;
            return Some(rgba(r * 17, g * 17, b * 17, 1.0));
        }
        if h.len() == 6 {
            return u32::from_str_radix(h, 16).ok().map(hex);
        }
    }
    if let Some(inner) = s.strip_prefix("rgb(").and_then(|v| v.strip_suffix(')')) {
        let nums: Vec<u8> = inner
            .split(',')
            .filter_map(|p| p.trim().parse::<u8>().ok())
            .collect();
        if nums.len() == 3 {
            return Some(rgba(nums[0], nums[1], nums[2], 1.0));
        }
    }
    if let Some(inner) = s.strip_prefix("hsl(").and_then(|v| v.strip_suffix(')')) {
        let parts: Vec<f32> = inner
            .split([',', ' '])
            .filter(|p| !p.is_empty())
            .filter_map(|p| p.trim_end_matches(['%', 'd', 'e', 'g']).parse::<f32>().ok())
            .collect();
        if parts.len() == 3 {
            return Some(hsl_to_color(parts[0], parts[1] / 100.0, parts[2] / 100.0));
        }
    }
    if let Some(inner) = s.strip_prefix("hwb(").and_then(|v| v.strip_suffix(')')) {
        let parts: Vec<f32> = inner
            .split([',', ' '])
            .filter(|p| !p.is_empty())
            .filter_map(|p| p.trim_end_matches(['%', 'd', 'e', 'g']).parse::<f32>().ok())
            .collect();
        if parts.len() == 3 {
            return Some(hwb_to_color(parts[0], parts[1] / 100.0, parts[2] / 100.0));
        }
    }
    None
}

fn hsl_to_color(h: f32, s: f32, l: f32) -> Color {
    let h = ((h % 360.0) + 360.0) % 360.0;
    let c = (1.0 - (2.0 * l - 1.0).abs()) * s.clamp(0.0, 1.0);
    let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
    let m = l.clamp(0.0, 1.0) - c * 0.5;
    let (r1, g1, b1) = match h {
        h if h < 60.0 => (c, x, 0.0),
        h if h < 120.0 => (x, c, 0.0),
        h if h < 180.0 => (0.0, c, x),
        h if h < 240.0 => (0.0, x, c),
        h if h < 300.0 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    rgba(
        ((r1 + m) * 255.0).round() as u8,
        ((g1 + m) * 255.0).round() as u8,
        ((b1 + m) * 255.0).round() as u8,
        1.0,
    )
}

fn hwb_to_color(h: f32, mut w: f32, mut b: f32) -> Color {
    w = w.clamp(0.0, 1.0);
    b = b.clamp(0.0, 1.0);
    if w + b >= 1.0 {
        let g = (w / (w + b) * 255.0).round() as u8;
        return rgba(g, g, g, 1.0);
    }
    let rgb = hsl_to_color(h, 1.0, 0.5);
    let scale = 1.0 - w - b;
    let sr = crate::types::linear_to_srgb(rgb.r) * scale + w;
    let sg = crate::types::linear_to_srgb(rgb.g) * scale + w;
    let sb = crate::types::linear_to_srgb(rgb.b) * scale + w;
    rgba(
        (sr * 255.0).round() as u8,
        (sg * 255.0).round() as u8,
        (sb * 255.0).round() as u8,
        1.0,
    )
}

/// `Badge`: numeric/dot/icon overlay on a child element, standalone count badge, or status dot + label.
pub struct Badge {
    key: Option<String>,
    count: Option<u32>,
    count_icon: Option<IconSource>,
    overflow_count: u32,
    show_zero: bool,
    dot: bool,
    size: BadgeSize,
    offset: (f32, f32),
    color: Option<Color>,
    status: Option<BadgeStatus>,
    status_text: Option<String>,
    title: Option<String>,
    child: Option<El>,
    parts: PartModifiers<BadgePart>,
}

impl Badge {
    pub fn count(count: u32, child: El) -> Self {
        Self {
            key: None,
            count: Some(count),
            count_icon: None,
            overflow_count: 99,
            show_zero: false,
            dot: false,
            size: BadgeSize::Default,
            offset: (0.0, 0.0),
            color: None,
            status: None,
            status_text: None,
            title: None,
            child: Some(child),
            parts: PartModifiers::new(),
        }
    }

    /// Standalone numeric badge with no wrapped child (`badge/demo/no-wrapper.tsx`).
    pub fn standalone(count: u32) -> Self {
        Self {
            key: None,
            count: Some(count),
            count_icon: None,
            overflow_count: 99,
            show_zero: false,
            dot: false,
            size: BadgeSize::Default,
            offset: (0.0, 0.0),
            color: None,
            status: None,
            status_text: None,
            title: None,
            child: None,
            parts: PartModifiers::new(),
        }
    }

    pub fn dot(child: El) -> Self {
        Self {
            key: None,
            count: None,
            count_icon: None,
            overflow_count: 99,
            show_zero: false,
            dot: true,
            size: BadgeSize::Default,
            offset: (0.0, 0.0),
            color: None,
            status: None,
            status_text: None,
            title: None,
            child: Some(child),
            parts: PartModifiers::new(),
        }
    }

    pub fn status(status: BadgeStatus, label: impl Into<String>) -> Self {
        let lbl = label.into();
        Self {
            key: None,
            count: None,
            count_icon: None,
            overflow_count: 99,
            show_zero: false,
            dot: false,
            size: BadgeSize::Default,
            offset: (0.0, 0.0),
            color: None,
            status: Some(status),
            status_text: (!lbl.is_empty()).then_some(lbl),
            title: None,
            child: None,
            parts: PartModifiers::new(),
        }
    }

    /// Standalone status indicator dot with no trailing text label (`badge/demo/status.tsx`).
    pub fn status_dot(status: BadgeStatus) -> Self {
        Self::status(status, "")
    }

    /// Colorful preset status dot + label (`badge/demo/colorful.tsx`).
    pub fn preset_status(preset: PresetColor, label: impl Into<String>) -> Self {
        Self::status(BadgeStatus::Default, label).color(preset.seed())
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    /// Toggles dot mode dynamically (`dot={show}` in `badge/demo/change.tsx`).
    pub fn show_dot(mut self, show: bool) -> Self {
        self.dot = show;
        self
    }

    /// Hover tooltip title shown over the badge (`badge/demo/title.tsx`).
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Renders a custom icon in place of the numeric badge count (e.g., `ClockCircleOutlined`).
    pub fn count_icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.count_icon = Some(icon.into());
        self
    }

    pub fn overflow_count(mut self, max: u32) -> Self {
        self.overflow_count = max;
        self
    }

    pub fn show_zero(mut self, show: bool) -> Self {
        self.show_zero = show;
        self
    }

    pub fn size(mut self, size: BadgeSize) -> Self {
        self.size = size;
        self
    }

    /// Custom `(dx, dy)` offset for overlaid count/dot indicator (`badge/demo/offset.tsx`).
    pub fn offset(mut self, dx: f32, dy: f32) -> Self {
        self.offset = (dx, dy);
        self
    }

    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    pub fn preset(mut self, preset: PresetColor) -> Self {
        self.color = Some(preset.seed());
        self
    }

    pub fn parts(mut self, parts: PartModifiers<BadgePart>) -> Self {
        self.parts = parts;
        self
    }

    pub fn map_root(mut self, f: impl Fn(El, &AntTheme) -> El + 'static) -> Self {
        self.parts.push_root(f);
        self
    }

    pub fn map_part(
        mut self,
        part: BadgePart,
        f: impl Fn(El, &AntTheme) -> El + 'static,
    ) -> Self {
        self.parts.push_part(part, f);
        self
    }

    fn resolve_roll_dir(&self, cx: &UiCtx, count: u32) -> i8 {
        let Some(ref k) = self.key else {
            return 0;
        };
        let store = cx.store();
        let scope = cx.scope();
        let mut dir_out = 0i8;
        store.update(scope, k, BadgeRollState::default, |st| {
            if !st.initialized {
                st.initialized = true;
                st.last_count = count;
                st.dir = 0;
            } else if st.last_count != count {
                st.dir = if count > st.last_count { 1 } else { -1 };
                st.last_count = count;
            }
            dir_out = st.dir;
        });
        dir_out
    }

    fn render_rolling_digits(
        &self,
        cx: &UiCtx,
        display: &str,
        pill_h: f32,
        pill_font: f32,
        dir: i8,
        fg: Color,
    ) -> El {
        let theme = cx.theme();
        let chars: Vec<char> = display.chars().collect();
        let len = chars.len();
        let k_base = self.key.as_deref().unwrap_or("badge");

        let mut digits_row = row().w_fit().h(pill_h).center_y();
        for (i, ch) in chars.into_iter().enumerate() {
            let place = len - 1 - i;
            let glyph_key = format!("{k_base}/d/{place}/{ch}");
            let mut txt = text(ch.to_string())
                .key(glyph_key)
                .font(theme.font_tabular(pill_font).lh(pill_h))
                .color(fg);
            let mut slot = el()
                .key(format!("{k_base}/slot/{place}"))
                .w_fit()
                .h(pill_h)
                .clip_y()
                .center();
            if theme.motion && dir != 0 && self.key.is_some() {
                let d = dir as f32;
                txt = txt.transition(
                    Transition::offset(0.0, d * pill_h).combined(Transition::opacity()),
                );
                slot = slot.child_exit(
                    Transition::offset(0.0, -d * pill_h).combined(Transition::opacity()),
                );
            }
            digits_row = digits_row.child(slot.child(txt));
        }
        digits_row
    }

    fn build_pill(
        &self,
        cx: &UiCtx,
        cnt: u32,
        badge_bg: Color,
        pill_h: f32,
        pill_font: f32,
        pill_px: f32,
        border_ring: bool,
    ) -> El {
        let theme = cx.theme();
        let display = if cnt > self.overflow_count {
            format!("{}+", self.overflow_count)
        } else {
            cnt.to_string()
        };
        let dir = self.resolve_roll_dir(cx, cnt);
        let content = self.render_rolling_digits(
            cx,
            &display,
            pill_h,
            pill_font,
            dir,
            theme.color_text_light_solid,
        );
        let px_pad = if display.len() > 1 { pill_px } else { 0.0 };
        let inner = el()
            .w_fit()
            .h(pill_h)
            .min_w(pill_h)
            .px(px_pad)
            .radius(pill_h * 0.5)
            .fill(badge_bg)
            .center()
            .child(content);
        if border_ring {
            el().w_fit()
                .h(pill_h + 2.0)
                .min_w(pill_h + 2.0)
                .padding(1.0)
                .radius((pill_h + 2.0) * 0.5)
                .fill(theme.color_bg_container)
                .center()
                .child(inner)
        } else {
            inner
        }
    }

    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        if let Some(status) = self.status {
            let dot_c = self.color.unwrap_or_else(|| status.color(theme));
            let has_lbl = self.status_text.as_deref().is_some_and(|s| !s.is_empty());
            let mut r = row().w_fit().center_y().gap(if has_lbl { 8.0 } else { 0.0 });
            if let Some(ref key) = self.key {
                r = r.key(key.clone());
            }
            let dot = if status == BadgeStatus::Processing {
                let core = el().w(6.0).h(6.0).radius(3.0).fill(dot_c);
                let mut ring = el()
                    .w(12.0)
                    .h(12.0)
                    .radius(6.0)
                    .fill(dot_c.alpha(0.28));
                if theme.motion {
                    ring = ring.looping(LoopSpec::opacity(1.2, 0.0, 0.05, 0.8));
                }
                let ring_anchor = el()
                    .w(0.0)
                    .h(0.0)
                    .center()
                    .pin(Some(3.0), Some(3.0), None, None)
                    .child(ring);
                el().w(6.0).h(6.0).center().child(ring_anchor).child(core)
            } else {
                el().w(6.0).h(6.0).radius(3.0).fill(dot_c)
            };
            r = r.child(self.parts.apply_part(BadgePart::Indicator, dot, theme));
            if let Some(lbl) = self.status_text.filter(|s| !s.is_empty()) {
                let txt = text(lbl)
                    .font(theme.font_base())
                    .color(theme.color_text)
                    .selectable(true)
                    .selection_color(theme.primary.base.alpha(0.22));
                r = r.child(self.parts.apply_part(BadgePart::Content, txt, theme));
            }
            return self.parts.apply_root(r, theme);
        }

        let badge_bg = self.color.unwrap_or(theme.error.base);
        let (pill_h, pill_font, pill_px) = match self.size {
            BadgeSize::Default => (20.0, 12.0, 6.0),
            BadgeSize::Small => (14.0, 11.0, 4.0),
        };

        if self.child.is_none() {
            if let Some(ic) = self.count_icon {
                let ic_sz = match self.size {
                    BadgeSize::Default => 16.0,
                    BadgeSize::Small => 12.0,
                };
                let mut badge_ic = AntIcon::new(ic).size(ic_sz).color(badge_bg).build(cx);
                if let Some(ref key) = self.key {
                    badge_ic = badge_ic.key(key.clone());
                }
                let badge_ic = self.parts.apply_part(BadgePart::Indicator, badge_ic, theme);
                return self.parts.apply_root(badge_ic, theme);
            }
            let Some(cnt) = self.count else {
                return self.parts.apply_root(el().w_fit().h_fit(), theme);
            };
            if cnt == 0 && !self.show_zero {
                return self.parts.apply_root(el().w_fit().h_fit(), theme);
            }
            let mut pill = self.build_pill(cx, cnt, badge_bg, pill_h, pill_font, pill_px, false);
            if let Some(ref key) = self.key {
                pill = pill.key(key.clone());
            }
            let pill = self.parts.apply_part(BadgePart::Indicator, pill, theme);
            return self.parts.apply_root(pill, theme);
        }

        let child = self
            .parts
            .apply_part(BadgePart::Content, self.child.clone().unwrap_or_else(el), theme);
        let mut wrap = el().w_fit().h_fit().child(child);
        if let Some(ref key) = self.key {
            wrap = wrap.key(key.clone());
        }

        let (dx, dy) = self.offset;
        let corner_anchor = |indicator: El| {
            let shifted = if dx.abs() > 1e-4 || dy.abs() > 1e-4 {
                indicator.offset(dx, dy)
            } else {
                indicator
            };
            el().w(0.0)
                .h(0.0)
                .center()
                .pin(None, Some(0.0), Some(0.0), None)
                .child(shifted)
        };
        if let Some(ic) = self.count_icon.clone() {
            let ic_sz = match self.size {
                BadgeSize::Default => 16.0,
                BadgeSize::Small => 12.0,
            };
            let badge_ic = AntIcon::new(ic).size(ic_sz).color(badge_bg).build(cx);
            let badge_ic = self.parts.apply_part(BadgePart::Indicator, badge_ic, theme);
            return self.parts.apply_root(wrap.child(corner_anchor(badge_ic)), theme);
        }

        if self.dot {
            let inner_dot = el().w(6.0).h(6.0).radius(3.0).fill(badge_bg);
            let outer_dot = el()
                .w(8.0)
                .h(8.0)
                .radius(4.0)
                .fill(theme.color_bg_container)
                .center()
                .child(inner_dot);
            let dot_el = self.parts.apply_part(BadgePart::Indicator, outer_dot, theme);
            wrap = wrap.child(corner_anchor(dot_el));
        } else if let Some(cnt) = self.count {
            if cnt > 0 || self.show_zero {
                let pill = self.build_pill(cx, cnt, badge_bg, pill_h, pill_font, pill_px, true);
                let pill = self.parts.apply_part(BadgePart::Indicator, pill, theme);
                wrap = wrap.child(corner_anchor(pill));
            }
        }

        let mut root = self.parts.apply_root(wrap, theme);
        if let Some(tip) = self.title {
            let tk = format!("{}/tip", self.key.as_deref().unwrap_or("badge"));
            root = Tooltip::new(tk, tip, root).build(cx);
        }
        root
    }
}

/// Horizontal placement for `BadgeRibbon` (`Start` = top-left, `End` = top-right).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum RibbonPlacement {
    Start,
    #[default]
    End,
}

const RIBBON_CORNER_WGSL: &str = r#"
@fragment
fn fs_main(in: RuneShaderIn) -> @location(0) vec4<f32> {
    let size = max(u_rune.pixel_size, vec2<f32>(1.0, 1.0));
    let p = in.uv * size;
    let fold_c = u_rune.params[0u];
    let is_start = u_rune.params[1u].x > 0.5;
    let inv_diag = 1.0 / length(size);
    var acc = 0.0;
    for (var s = 0u; s < 4u; s = s + 1u) {
        var off = vec2<f32>(-0.125, 0.375);
        if (s == 0u) { off = vec2<f32>(-0.375, -0.125); }
        else if (s == 1u) { off = vec2<f32>(0.125, -0.375); }
        else if (s == 2u) { off = vec2<f32>(0.375, 0.125); }
        let sp = p + off;
        let sx = select(sp.x, size.x - sp.x, is_start);
        let d = (size.y * sx + size.x * sp.y - size.x * size.y) * inv_diag;
        acc = acc + clamp(0.5 - d * 1.5, 0.0, 1.0);
    }
    let avg_a = fold_c.a * (acc * 0.25);
    if (avg_a <= 1e-5) {
        return vec4<f32>(0.0);
    }
    return rune_from_srgb(vec4<f32>(fold_c.rgb, avg_a));
}
"#;

static RIBBON_CORNER_SHADER: OnceLock<ShaderSpec> = OnceLock::new();

fn ribbon_corner_shader() -> ShaderSpec {
    RIBBON_CORNER_SHADER
        .get_or_init(|| ShaderSpec::new(RIBBON_CORNER_WGSL))
        .clone()
}

/// Corner ribbon overlay (`Badge.Ribbon`) wrapping a card or panel.
pub struct BadgeRibbon {
    key: Option<String>,
    text: String,
    color: Option<Color>,
    preset: Option<PresetColor>,
    placement: RibbonPlacement,
    child: El,
}

impl BadgeRibbon {
    pub fn new(text: impl Into<String>, child: El) -> Self {
        Self {
            key: None,
            text: text.into(),
            color: None,
            preset: None,
            placement: RibbonPlacement::End,
            child,
        }
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self.preset = None;
        self
    }

    pub fn preset(mut self, preset: PresetColor) -> Self {
        self.preset = Some(preset);
        self.color = None;
        self
    }

    pub fn placement(mut self, placement: RibbonPlacement) -> Self {
        self.placement = placement;
        self
    }

    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let bg = self
            .color
            .or_else(|| self.preset.map(|p| theme.preset(p).base))
            .unwrap_or(theme.primary.base);
        // Official Ant Design CSS: `filter: brightness(75%)` on folded corner triangle.
        let fold_c = mix(Color::BLACK, bg, 0.25);
        let fold_srgb = [
            linear_to_srgb(fold_c.r),
            linear_to_srgb(fold_c.g),
            linear_to_srgb(fold_c.b),
            fold_c.a.clamp(0.0, 1.0),
        ];
        let offset = theme.margin_xs;
        let top = theme.margin_xs;
        let ribbon_h = theme.line_height_base;
        let corner_w = offset;
        let corner_h = offset * 0.75;
        let r = theme.border_radius_sm;
        let is_start = matches!(self.placement, RibbonPlacement::Start);

        let uniforms = ShaderUniforms::new()
            .vec4(fold_srgb)
            .vec4([if is_start { 1.0 } else { 0.0 }, 0.0, 0.0, 0.0]);
        let mut corner = el()
            .w(corner_w)
            .h(corner_h)
            .inert()
            .shader(ElementShader::new(ribbon_corner_shader()).uniforms(uniforms));
        let mut ribbon = el()
            .w_fit()
            .px(theme.padding_xs)
            .h(ribbon_h)
            .center()
            .fill(bg)
            .child(
                text(self.text)
                    .font(theme.font_base())
                    .color(theme.color_text_light_solid),
            );

        let anchor = if is_start {
            corner = corner.pin(Some(-offset), Some(ribbon_h), None, None);
            ribbon = ribbon
                .corners([r, r, r, 0.0])
                .pin(Some(-offset), Some(0.0), None, None);
            el().w(0.0).h(0.0).pin(Some(0.0), Some(top), None, None)
        } else {
            corner = corner.pin(None, Some(ribbon_h), Some(-offset), None);
            ribbon = ribbon
                .corners([r, r, 0.0, r])
                .pin(None, Some(0.0), Some(-offset), None);
            el().w(0.0).h(0.0).pin(None, Some(top), Some(0.0), None)
        };

        if let Some(ref k) = self.key {
            corner = corner.key(format!("{k}/corner"));
            ribbon = ribbon.key(format!("{k}/indicator"));
        }

        let mut root = el()
            .w_full()
            .child(self.child)
            .child(anchor.child(corner).child(ribbon));
        if let Some(k) = self.key {
            root = root.key(k);
        }
        root
    }
}
