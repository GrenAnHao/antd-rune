//! Opt-in `rune-knobs` live token tuning panel (`--features dev-knobs`, `Ctrl+Alt+Shift+K`).

#[cfg(feature = "dev-knobs")]
use antd_rune::prelude::ComponentSize;
use antd_rune::prelude::ConfigProvider;
#[cfg(feature = "dev-knobs")]
use rune::El;
use rune::{KeyEvent, Tx};

#[cfg(feature = "dev-knobs")]
const FONT_SIZE: rune_knobs::Knob = rune_knobs::Knob::new("fontSize", 12.0, 20.0, 14.0)
    .step(1.0)
    .about("Ant Design seed fontSize (px)");
#[cfg(feature = "dev-knobs")]
const BORDER_RADIUS: rune_knobs::Knob = rune_knobs::Knob::new("borderRadius", 0.0, 16.0, 6.0)
    .step(1.0)
    .about("Ant Design seed borderRadius (px)");
#[cfg(feature = "dev-knobs")]
const CONTROL_HEIGHT: rune_knobs::Knob = rune_knobs::Knob::new("controlHeight", 24.0, 44.0, 32.0)
    .step(1.0)
    .about("Ant Design seed controlHeight (px)");
#[cfg(feature = "dev-knobs")]
const MOTION: rune_knobs::Knob =
    rune_knobs::Knob::choice("motion", &["On", "Off"], 0).about("Global motion toggle");
#[cfg(feature = "dev-knobs")]
const WIREFRAME: rune_knobs::Knob =
    rune_knobs::Knob::choice("wireframe", &["Off", "On"], 0).about("Wireframe seed mode");
#[cfg(feature = "dev-knobs")]
const COMP_SIZE: rune_knobs::Knob =
    rune_knobs::Knob::choice("componentSize", &["Small", "Middle", "Large"], 1)
        .about("Global component size override");

#[cfg(feature = "dev-knobs")]
const GROUPS: &[rune_knobs::Group] = &[rune_knobs::Group::new(
    "Ant Design Seed Tokens",
    "gal-shell",
    &[
        FONT_SIZE,
        BORDER_RADIUS,
        CONTROL_HEIGHT,
        COMP_SIZE,
        MOTION,
        WIREFRAME,
    ],
)];

#[cfg(feature = "dev-knobs")]
#[derive(Default)]
pub struct DevKnobs {
    pub inner: rune_knobs::Knobs,
}

#[cfg(feature = "dev-knobs")]
impl DevKnobs {
    pub fn new(open: bool) -> Self {
        let mut inner = rune_knobs::Knobs::default();
        if open {
            inner.show();
        }
        Self { inner }
    }

    pub fn open_panel(&mut self) {
        self.inner.show();
    }

    pub fn side_room(&self) -> f32 {
        self.inner.side_room()
    }

    pub fn apply_theme(&self, mut cp: ConfigProvider) -> ConfigProvider {
        if self.inner.values.contains_key(FONT_SIZE.name) {
            cp = cp.font_size(self.inner.get(&FONT_SIZE));
        }
        if self.inner.values.contains_key(BORDER_RADIUS.name) {
            cp = cp.border_radius(self.inner.get(&BORDER_RADIUS));
        }
        if self.inner.values.contains_key(CONTROL_HEIGHT.name) {
            cp = cp.control_height(self.inner.get(&CONTROL_HEIGHT));
        }
        if self.inner.values.contains_key(MOTION.name) {
            cp = cp.motion(self.inner.get(&MOTION) < 0.5);
        }
        if self.inner.values.contains_key(WIREFRAME.name) {
            cp = cp.wireframe(self.inner.get(&WIREFRAME) >= 0.5);
        }
        if self.inner.values.contains_key(COMP_SIZE.name) {
            let sz = match self.inner.get(&COMP_SIZE).round() as usize {
                0 => ComponentSize::Small,
                2 => ComponentSize::Large,
                _ => ComponentSize::Middle,
            };
            cp = cp.component_size(sz);
        }
        cp
    }

    pub fn on_key(&mut self, ev: &KeyEvent, tx: &mut Tx) -> bool {
        rune_knobs::key_groups(&mut self.inner, GROUPS, ev, tx)
    }
}

#[cfg(feature = "dev-knobs")]
pub fn wrap_side<S: 'static>(
    page: El,
    knobs: &DevKnobs,
    dark: bool,
    get: fn(&mut S) -> &mut rune_knobs::Knobs,
) -> El {
    let style = if dark {
        rune_knobs::Style::dark()
    } else {
        rune_knobs::Style::light()
    };
    rune_knobs::side(page, &knobs.inner, GROUPS, style, get)
}

#[cfg(not(feature = "dev-knobs"))]
#[derive(Default)]
pub struct DevKnobs;

#[cfg(not(feature = "dev-knobs"))]
impl DevKnobs {
    pub fn new(_open: bool) -> Self {
        Self
    }

    pub fn open_panel(&mut self) {}

    pub fn side_room(&self) -> f32 {
        0.0
    }

    pub fn apply_theme(&self, cp: ConfigProvider) -> ConfigProvider {
        cp
    }

    pub fn on_key(&mut self, _ev: &KeyEvent, _tx: &mut Tx) -> bool {
        false
    }
}
