//! Ant Design `Splitter` & `SplitterPanel` resizable split container (`Layout`).
//!
//! Aligned 1:1 with `.ref/ant-design/components/splitter/`:
//! - Borderless full-bleed flex container with zero-width `SplitBar` overlay (`6px` dragger hit
//!   zone, `2px` centered rail, `2×20` / `20×2` neutral `colorFill` grip pill).
//! - Borderless `12×24` / `24×12` flanking collapse buttons (`Auto` hover-only, `Always`, `Never`)
//!   matching `useResizable.ts` / `useResize.ts`.
//! - Supports both 2-pane `Splitter::new(k, a, b).ratio(r).build(&cx)`
//!   and multi-panel `Splitter::panels(k, vec![...]).build(&cx)` with `lazy`,
//!   `collapsible_motion`, `destroy_on_hidden`, `on_resize`, and `on_dragger_double_click`.

use std::rc::Rc;

use rune::{El, StateAccess, Tx};
use rune_headless::Lens;

use super::splitter_bar::render_splitter;
use super::splitter_state::{DoubleClickHandler, ResizeHandler, SplitterRenderSpec, clear_state};
use crate::context::UiCtx;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SplitterLayout {
    #[default]
    Horizontal,
    Vertical,
}

/// Visibility mode for quick-collapse buttons flanking a `Splitter` bar.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ShowCollapsibleIcon {
    /// Reveal collapse arrows only on split-bar hover/focus (Ant Design `'auto'` default).
    #[default]
    Auto,
    /// Keep collapse arrows visible at rest (`true`).
    Always,
    /// Hide collapse arrows (`false`).
    Never,
}

/// Per-panel collapse capability (`collapsible={{ start, end, showCollapsibleIcon }}`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct PanelCollapsible {
    pub start: bool,
    pub end: bool,
    pub show_icon: ShowCollapsibleIcon,
}

impl PanelCollapsible {
    pub fn both() -> Self {
        Self {
            start: true,
            end: true,
            show_icon: ShowCollapsibleIcon::Auto,
        }
    }

    pub fn start() -> Self {
        Self {
            start: true,
            end: false,
            show_icon: ShowCollapsibleIcon::Auto,
        }
    }

    pub fn end() -> Self {
        Self {
            start: false,
            end: true,
            show_icon: ShowCollapsibleIcon::Auto,
        }
    }

    pub fn show_icon(mut self, mode: ShowCollapsibleIcon) -> Self {
        self.show_icon = mode;
        self
    }
}

/// One panel child inside a multi-panel [`Splitter::panels`] container (`Splitter.Panel`).
pub struct SplitterPanel {
    pub(crate) content: El,
    pub(crate) default_size: Option<f32>,
    pub(crate) size: Option<f32>,
    pub(crate) min: f32,
    pub(crate) max: f32,
    pub(crate) resizable: bool,
    pub(crate) collapsible: PanelCollapsible,
    pub(crate) destroy_on_hidden: Option<bool>,
}

impl SplitterPanel {
    pub fn new(content: El) -> Self {
        Self {
            content,
            default_size: None,
            size: None,
            min: 0.0,
            max: 1.0,
            resizable: true,
            collapsible: PanelCollapsible::default(),
            destroy_on_hidden: None,
        }
    }

    /// Initial uncontrolled fraction (`0.0..=1.0`).
    pub fn default_size(mut self, frac: f32) -> Self {
        self.default_size = Some(frac.clamp(0.0, 1.0));
        self
    }

    /// Controlled size fraction (`0.0..=1.0`).
    pub fn size(mut self, frac: f32) -> Self {
        self.size = Some(frac.clamp(0.0, 1.0));
        self
    }

    /// Minimum allowed fraction (`0.0..=1.0`).
    pub fn min(mut self, frac: f32) -> Self {
        self.min = frac.clamp(0.0, 1.0);
        self
    }

    /// Maximum allowed fraction (`0.0..=1.0`).
    pub fn max(mut self, frac: f32) -> Self {
        self.max = frac.clamp(0.0, 1.0);
        self
    }

    /// Whether drag resizing is enabled for boundaries touching this panel.
    pub fn resizable(mut self, resizable: bool) -> Self {
        self.resizable = resizable;
        self
    }

    /// Enables quick collapse on both start & end edges of this panel.
    pub fn collapsible(mut self, enabled: bool) -> Self {
        self.collapsible.start = enabled;
        self.collapsible.end = enabled;
        self
    }

    pub fn collapsible_start(mut self, enabled: bool) -> Self {
        self.collapsible.start = enabled;
        self
    }

    pub fn collapsible_end(mut self, enabled: bool) -> Self {
        self.collapsible.end = enabled;
        self
    }

    pub fn show_collapsible_icon(mut self, mode: ShowCollapsibleIcon) -> Self {
        self.collapsible.show_icon = mode;
        self
    }

    pub fn collapsible_config(mut self, cfg: PanelCollapsible) -> Self {
        self.collapsible = cfg;
        self
    }

    pub fn destroy_on_hidden(mut self, destroy: bool) -> Self {
        self.destroy_on_hidden = Some(destroy);
        self
    }
}

/// Interactive Ant Design `Splitter` supporting 2-panel or N-panel split layouts.
pub struct Splitter {
    key: String,
    legacy_two_pane: bool,
    initial_ratio: f32,
    layout: SplitterLayout,
    min_ratio: f32,
    max_ratio: f32,
    resizable: bool,
    collapsible_start: bool,
    collapsible_end: bool,
    collapsible_motion: bool,
    show_icon_override: Option<ShowCollapsibleIcon>,
    lazy: bool,
    destroy_on_hidden: bool,
    bar_size: f32,
    trigger_size: f32,
    draggable_size: f32,
    ratio_lens: Option<Lens<f32>>,
    on_resize: Option<ResizeHandler>,
    on_dragger_double_click: Option<DoubleClickHandler>,
    panels: Vec<SplitterPanel>,
}

impl Splitter {
    /// Creates a classic 2-panel `Splitter` (`{key}/a`, `{key}/bar`, `{key}/b`).
    pub fn new(key: impl Into<String>, first: El, second: El) -> Self {
        Self {
            key: key.into(),
            legacy_two_pane: true,
            initial_ratio: 0.5,
            layout: SplitterLayout::Horizontal,
            min_ratio: 0.15,
            max_ratio: 0.85,
            resizable: true,
            collapsible_start: false,
            collapsible_end: false,
            collapsible_motion: false,
            show_icon_override: None,
            lazy: false,
            destroy_on_hidden: false,
            bar_size: 2.0,
            trigger_size: 6.0,
            draggable_size: 20.0,
            ratio_lens: None,
            on_resize: None,
            on_dragger_double_click: None,
            panels: vec![SplitterPanel::new(first), SplitterPanel::new(second)],
        }
    }

    /// Creates an N-panel `Splitter` configured via individual [`SplitterPanel`] builders.
    pub fn panels(key: impl Into<String>, panels: Vec<SplitterPanel>) -> Self {
        Self {
            key: key.into(),
            legacy_two_pane: false,
            initial_ratio: 0.5,
            layout: SplitterLayout::Horizontal,
            min_ratio: 0.0,
            max_ratio: 1.0,
            resizable: true,
            collapsible_start: false,
            collapsible_end: false,
            collapsible_motion: false,
            show_icon_override: None,
            lazy: false,
            destroy_on_hidden: false,
            bar_size: 2.0,
            trigger_size: 6.0,
            draggable_size: 20.0,
            ratio_lens: None,
            on_resize: None,
            on_dragger_double_click: None,
            panels,
        }
    }

    /// Sets initial split ratio (`0.0..=1.0`, default `0.5`) for a 2-pane `Splitter::new`.
    pub fn ratio(mut self, ratio: f32) -> Self {
        self.initial_ratio = ratio;
        self
    }

    /// Clears cached uncontrolled ratios and collapse state for `key`.
    pub fn reset_state(cx: &UiCtx, key: &str) {
        clear_state(cx, key);
    }

    pub fn layout(mut self, layout: SplitterLayout) -> Self {
        self.layout = layout;
        self
    }

    /// Official v6 alias for `.layout(...)`.
    pub fn orientation(mut self, layout: SplitterLayout) -> Self {
        self.layout = layout;
        self
    }

    /// Official v6 shorthand for `SplitterLayout::Vertical`.
    pub fn vertical(mut self, vertical: bool) -> Self {
        if vertical {
            self.layout = SplitterLayout::Vertical;
        }
        self
    }

    pub fn bounds(mut self, min_ratio: f32, max_ratio: f32) -> Self {
        self.min_ratio = min_ratio.clamp(0.05, 0.9);
        self.max_ratio = max_ratio.clamp(self.min_ratio + 0.05, 0.95);
        self
    }

    /// Enables or disables drag resizing on split bars (default `true`).
    pub fn resizable(mut self, resizable: bool) -> Self {
        self.resizable = resizable;
        self
    }

    /// Enables quick-collapse buttons on both sides of the split bar (`Auto` visibility).
    pub fn collapsible(mut self, collapsible: bool) -> Self {
        self.collapsible_start = collapsible;
        self.collapsible_end = collapsible;
        self
    }

    pub fn collapsible_start(mut self, enabled: bool) -> Self {
        self.collapsible_start = enabled;
        self
    }

    pub fn collapsible_end(mut self, enabled: bool) -> Self {
        self.collapsible_end = enabled;
        self
    }

    /// Animates panel transitions on collapse/expand (`0.3s ease-in-out`, official `collapsible.motion`).
    pub fn collapsible_motion(mut self, enabled: bool) -> Self {
        self.collapsible_motion = enabled;
        self
    }

    /// Overrides collapse icon visibility across collapsible panels (`Auto` | `Always` | `Never`).
    pub fn show_collapsible_icon(mut self, mode: ShowCollapsibleIcon) -> Self {
        self.show_icon_override = Some(mode);
        self
    }

    /// Shows a translucent preview bar while dragging and commits only on release (`lazy`).
    pub fn lazy(mut self, lazy: bool) -> Self {
        self.lazy = lazy;
        self
    }

    pub fn destroy_on_hidden(mut self, destroy: bool) -> Self {
        self.destroy_on_hidden = destroy;
        self
    }

    pub fn split_bar_size(mut self, px: f32) -> Self {
        self.bar_size = px;
        self
    }

    pub fn split_trigger_size(mut self, px: f32) -> Self {
        self.trigger_size = px;
        self
    }

    pub fn split_bar_draggable_size(mut self, px: f32) -> Self {
        self.draggable_size = px;
        self
    }

    pub fn bind<S: 'static>(mut self, lens: impl for<'a> Fn(&'a mut S) -> &'a mut f32 + 'static) -> Self {
        self.ratio_lens = Some(Rc::new(move |s: StateAccess<'_>| lens(s.downcast::<S>())));
        self
    }

    pub fn on_resize<S: 'static>(
        mut self,
        f: impl Fn(&mut S, Vec<f32>, &mut Tx) + 'static,
    ) -> Self {
        self.on_resize = Some(Rc::new(move |s: StateAccess<'_>, sizes, tx| {
            f(s.downcast::<S>(), sizes, tx);
        }));
        self
    }

    pub fn on_dragger_double_click<S: 'static>(
        mut self,
        f: impl Fn(&mut S, usize, &mut Tx) + 'static,
    ) -> Self {
        self.on_dragger_double_click = Some(Rc::new(move |s: StateAccess<'_>, idx, tx| {
            f(s.downcast::<S>(), idx, tx);
        }));
        self
    }

    /// Builds the `Splitter` (2-pane `Splitter::new` or N-panel `Splitter::panels`) from `&UiCtx`.
    pub fn build(mut self, cx: &UiCtx) -> El {
        if self.legacy_two_pane && self.panels.len() == 2 {
            let r = if self.ratio_lens.is_some() {
                self.initial_ratio
            } else {
                self.initial_ratio.clamp(self.min_ratio, self.max_ratio)
            };
            self.panels[0].min = self.min_ratio;
            self.panels[0].max = self.max_ratio;
            if self.ratio_lens.is_some() {
                let first = r.clamp(0.0, 1.0);
                self.panels[0].size = Some(first);
                self.panels[1].size = Some((1.0 - first).max(0.0));
            } else {
                self.panels[0].default_size = Some(r);
                self.panels[1].default_size = Some((1.0 - r).max(0.0));
            }
            if !self.resizable {
                self.panels[0].resizable = false;
                self.panels[1].resizable = false;
            }
            if self.collapsible_start {
                self.panels[0].collapsible.end = true;
            }
            if self.collapsible_end {
                self.panels[1].collapsible.start = true;
            }
        }
        if let Some(mode) = self.show_icon_override {
            for p in &mut self.panels {
                p.collapsible.show_icon = mode;
            }
        }
        if !self.resizable {
            for p in &mut self.panels {
                p.resizable = false;
            }
        }
        render_splitter(
            SplitterRenderSpec {
                key: self.key,
                legacy_two_pane: self.legacy_two_pane,
                layout: self.layout,
                lazy: self.lazy,
                collapsible_motion: self.collapsible_motion,
                destroy_on_hidden: self.destroy_on_hidden,
                bar_size: self.bar_size,
                trigger_size: self.trigger_size,
                draggable_size: self.draggable_size,
                ratio_lens: self.ratio_lens,
                on_resize: self.on_resize,
                on_dragger_double_click: self.on_dragger_double_click,
                panels: self.panels,
            },
            cx,
        )
    }
}
