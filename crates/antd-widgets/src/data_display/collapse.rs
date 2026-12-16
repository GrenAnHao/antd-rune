//! Ant Design v6 `Collapse` & `CollapsePanel`: smooth fixed-topology height/clip disclosure
//! (`MotionPrimitives::animated_disclosure_box`), zero-overshoot arrow rotation, nested panels,
//! `collapsible` (`Header`/`Icon`/`Disabled`), custom `expandIcon` slot & placement (`Start`/`End`),
//! `extra` slot, `borderless`/`ghost`, `accordion`, `PartModifiers<CollapsePart>`, and `WidgetStore`.

use std::f32::consts::FRAC_PI_2;
use std::rc::Rc;

use rune::{Anim, Color, Cursor, El, StateAccess, Tx, TxHandler, col, el, row};

use crate::context::UiCtx;
use crate::icons::AntIcon;
use crate::primitives::{IconSource, MotionPrimitives, PartModifiers, Slot};
use crate::types::ComponentSize;

#[derive(Clone, Default)]
struct CollapseUiState(Vec<String>);

type ToggleHandler = Rc<dyn Fn(StateAccess<'_>, &str, &mut Tx)>;
type ExpandIconRender = Rc<dyn Fn(bool, &UiCtx) -> El>;

/// Placement of the expand indicator icon in `Collapse` headers (`start` or `end`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ExpandIconPlacement {
    #[default]
    Start,
    End,
}

/// Interactive region that triggers panel expansion (`header`, `icon`, or `disabled`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CollapsibleType {
    Header,
    Icon,
    Disabled,
}

/// Sub-part identifiers for `Collapse` styling overrides via [`PartModifiers<CollapsePart>`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CollapsePart {
    Root,
    Item,
    Header,
    ExpandIcon,
    Title,
    Extra,
    Body,
}

enum ExtraContent {
    Element(El),
    Slot(Slot),
}

impl ExtraContent {
    fn render(self, cx: &UiCtx) -> El {
        match self {
            Self::Element(el) => el,
            Self::Slot(slot) => slot.render_el(cx),
        }
    }
}

/// One expandable item inside a [`Collapse`].
pub struct CollapsePanel {
    pub key: String,
    pub label: Slot,
    pub content: El,
    extra: Option<ExtraContent>,
    pub disabled: bool,
    pub show_arrow: bool,
    pub collapsible: Option<CollapsibleType>,
}

impl CollapsePanel {
    /// Creates a panel item accepting a plain string or custom [`Slot`] header label.
    pub fn new(key: impl Into<String>, label: impl Into<Slot>, content: El) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            content,
            extra: None,
            disabled: false,
            show_arrow: true,
            collapsible: None,
        }
    }

    /// Attaches an auxiliary header node at the trailing edge (`extra`).
    pub fn extra(mut self, extra: El) -> Self {
        self.extra = Some(ExtraContent::Element(extra));
        self
    }

    /// Attaches an auxiliary header slot at the trailing edge (`extra`).
    pub fn extra_slot(mut self, extra: impl Into<Slot>) -> Self {
        self.extra = Some(ExtraContent::Slot(extra.into()));
        self
    }

    /// Disables user toggling for this panel item.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Controls whether the panel renders its expand arrow (`showArrow`).
    pub fn show_arrow(mut self, show: bool) -> Self {
        self.show_arrow = show;
        self
    }

    /// Overrides which trigger region collapses/expands this panel (`Header`, `Icon`, `Disabled`).
    pub fn collapsible(mut self, collapsible: CollapsibleType) -> Self {
        self.collapsible = Some(collapsible);
        self
    }
}

/// Accordion / disclosure container aligned 1:1 with Ant Design v6 `Collapse`.
pub struct Collapse {
    key: String,
    active_keys: Vec<String>,
    items: Vec<CollapsePanel>,
    bordered: bool,
    ghost: bool,
    accordion: bool,
    item_gap: f32,
    size: ComponentSize,
    expand_icon_placement: ExpandIconPlacement,
    expand_icon: Option<IconSource>,
    expand_icon_render: Option<ExpandIconRender>,
    collapsible: Option<CollapsibleType>,
    on_toggle: Option<ToggleHandler>,
    parts: PartModifiers<CollapsePart>,
}

impl Collapse {
    pub fn new(
        key: impl Into<String>,
        active_keys: Vec<String>,
        items: Vec<CollapsePanel>,
    ) -> Self {
        Self {
            key: key.into(),
            active_keys,
            items,
            bordered: true,
            ghost: false,
            accordion: false,
            item_gap: 0.0,
            size: ComponentSize::Middle,
            expand_icon_placement: ExpandIconPlacement::Start,
            expand_icon: None,
            expand_icon_render: None,
            collapsible: None,
            on_toggle: None,
            parts: PartModifiers::default(),
        }
    }

    /// Toggles `target` inside `keys`, respecting `accordion` single-panel mode.
    pub fn toggle_key(keys: &mut Vec<String>, target: &str, accordion: bool) {
        if accordion {
            if keys.iter().any(|k| k == target) {
                keys.clear();
            } else {
                *keys = vec![target.to_owned()];
            }
        } else if let Some(pos) = keys.iter().position(|k| k == target) {
            keys.remove(pos);
        } else {
            keys.push(target.to_owned());
        }
    }

    pub fn bordered(mut self, bordered: bool) -> Self {
        self.bordered = bordered;
        self
    }

    pub fn ghost(mut self, ghost: bool) -> Self {
        self.ghost = ghost;
        self
    }

    pub fn accordion(mut self, accordion: bool) -> Self {
        self.accordion = accordion;
        self
    }

    /// Vertical spacing between individual panel items (e.g. `24.0` for custom card-style panels).
    pub fn item_gap(mut self, gap: f32) -> Self {
        self.item_gap = gap.max(0.0);
        self
    }

    pub fn size(mut self, size: ComponentSize) -> Self {
        self.size = size;
        self
    }

    /// Places the expand icon at `End` (`true`) or `Start` (`false`).
    pub fn expand_icon_end(mut self, end: bool) -> Self {
        self.expand_icon_placement = if end {
            ExpandIconPlacement::End
        } else {
            ExpandIconPlacement::Start
        };
        self
    }

    /// Official Ant Design v6 `expandIconPlacement` (`Start` | `End`).
    pub fn expand_icon_placement(mut self, placement: ExpandIconPlacement) -> Self {
        self.expand_icon_placement = placement;
        self
    }

    /// Replaces the default chevron icon using an [`IconSource`]; automatically rotates `0 -> 90°`.
    pub fn expand_icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.expand_icon = Some(icon.into());
        self
    }

    /// Custom expand icon renderer `(is_active, &UiCtx) -> El`, matching `expandIcon` slot.
    pub fn expand_icon_render(
        mut self,
        f: impl Fn(bool, &UiCtx) -> El + 'static,
    ) -> Self {
        self.expand_icon_render = Some(Rc::new(f));
        self
    }

    /// Sets the interactive trigger region for all child panels unless overridden per-panel.
    pub fn collapsible(mut self, collapsible: CollapsibleType) -> Self {
        self.collapsible = Some(collapsible);
        self
    }

    /// Attaches semantic part style/attribute overrides (`Root`, `Item`, `Header`, etc.).
    pub fn parts(mut self, parts: PartModifiers<CollapsePart>) -> Self {
        self.parts = parts;
        self
    }

    pub fn on_toggle<S: 'static>(
        mut self,
        f: impl Fn(&mut S, &str, &mut Tx) + 'static,
    ) -> Self {
        self.on_toggle = Some(Rc::new(move |s: StateAccess<'_>, k: &str, tx: &mut Tx| {
            f(s.downcast::<S>(), k, tx);
        }));
        self
    }

    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let store = cx.store();
        let scope = cx.scope();

        let (hdr_py, hdr_px, body_pt, body_px, body_pb, hdr_font) = match self.size {
            ComponentSize::Small => {
                let (pt, pb) = if self.ghost {
                    (8.0, 8.0)
                } else if self.bordered {
                    (12.0, 12.0)
                } else {
                    (4.0, 12.0)
                };
                (8.0, 12.0, pt, 12.0, pb, theme.font_base())
            }
            ComponentSize::Middle => {
                let (pt, pb) = if self.ghost {
                    (12.0, 12.0)
                } else if self.bordered {
                    (16.0, 16.0)
                } else {
                    (4.0, 16.0)
                };
                (12.0, 16.0, pt, 16.0, pb, theme.font_base())
            }
            ComponentSize::Large => {
                let (pt, pb) = if self.ghost {
                    (12.0, 12.0)
                } else if self.bordered {
                    (24.0, 24.0)
                } else {
                    (4.0, 16.0)
                };
                (16.0, 24.0, pt, 24.0, pb, theme.font_lg())
            }
        };

        let is_controlled = self.on_toggle.is_some();
        let effective_active: Vec<String> = if is_controlled {
            if store.contains::<CollapseUiState>(scope, &self.key) {
                store.remove::<CollapseUiState>(scope, &self.key);
            }
            self.active_keys.clone()
        } else {
            store
                .get::<CollapseUiState>(scope, &self.key)
                .map_or_else(|| self.active_keys.clone(), |st| st.0)
        };

        let body_bg: Option<Color> = if self.ghost || !self.bordered {
            None
        } else {
            Some(theme.color_bg_container)
        };

        let mut root = col().key(self.key.clone()).w_full();
        if self.item_gap > 0.0 {
            root = root.gap(self.item_gap);
        }
        if self.bordered && !self.ghost {
            root = root
                .fill(theme.color_fill_alter)
                .border(1.0, theme.color_border)
                .radius(theme.border_radius_lg)
                .clip_rounded(theme.border_radius_lg);
        } else if !self.bordered && !self.ghost && self.item_gap <= 0.0 {
            root = root
                .fill(theme.color_fill_alter)
                .radius(theme.border_radius_lg)
                .clip_rounded(theme.border_radius_lg);
        } else {
            root = root.fill(Color::TRANSPARENT);
        }

        let len = self.items.len();
        let accordion = self.accordion;
        let init_keys = self.active_keys;
        let base_expand_ic: IconSource =
            self.expand_icon.unwrap_or_else(|| (&crate::icons::RIGHT).into());

        for (idx, item) in self.items.into_iter().enumerate() {
            let expanded = effective_active.iter().any(|k| k == &item.key);
            let effective_collapsible = if item.disabled {
                Some(CollapsibleType::Disabled)
            } else {
                item.collapsible.or(self.collapsible)
            };
            let is_disabled = effective_collapsible == Some(CollapsibleType::Disabled);
            let hdr_fg = if is_disabled {
                theme.color_text_disabled
            } else {
                theme.color_text
            };
            let arrow_fg = if is_disabled {
                theme.color_text_disabled
            } else {
                theme.color_text_secondary
            };

            let toggle_cb: Option<ToggleHandler> = if is_disabled {
                None
            } else {
                let item_key = item.key.clone();
                if let Some(ref on_toggle) = self.on_toggle {
                    let cb = Rc::clone(on_toggle);
                    Some(Rc::new(move |s: StateAccess<'_>, _: &str, tx: &mut Tx| {
                        cb(s, &item_key, tx);
                    }))
                } else {
                    let st_c = store.clone();
                    let sc_c = scope.to_owned();
                    let col_k = self.key.clone();
                    let init_c = init_keys.clone();
                    Some(Rc::new(move |_: StateAccess<'_>, _: &str, _: &mut Tx| {
                        let mut cur = st_c
                            .get::<CollapseUiState>(&sc_c, &col_k)
                            .unwrap_or_else(|| CollapseUiState(init_c.clone()));
                        Self::toggle_key(&mut cur.0, &item_key, accordion);
                        st_c.set(&sc_c, &col_k, cur);
                    }))
                }
            };

            let panel_a11y_label = item
                .label
                .search_text()
                .or_else(|| item.label.as_text())
                .map(str::to_owned)
                .unwrap_or_else(|| format!("Collapse panel {}", item.key));
            let hdr_role = if accordion { "tab" } else { "button" };
            let make_press_clickable = |mut target: El, a11y_label: String, cb: ToggleHandler| {
                let ik = item.key.clone();
                target = target
                    .role(hdr_role)
                    .label(a11y_label)
                    .cursor(Cursor::Pointer)
                    .keyboard_focus_only()
                    .on_press(TxHandler::from_erased(move |s, tx| cb(s, &ik, tx)));
                if theme.motion {
                    target = target.animated_changes();
                }
                target
            };

            let arrow_el = item.show_arrow.then(|| {
                let inner = if let Some(ref render_fn) = self.expand_icon_render {
                    render_fn(expanded, cx)
                } else {
                    let mut arrow_wrap = el()
                        .key(format!("{}/arrow-{}", self.key, item.key))
                        .w(14.0)
                        .h(14.0)
                        .center()
                        .rotate(if expanded { FRAC_PI_2 } else { 0.0 });
                    if theme.motion {
                        arrow_wrap = arrow_wrap
                            .rotate_motion(crate::motion::slide_anim(theme))
                            .animated_changes();
                    } else {
                        arrow_wrap = arrow_wrap
                            .rotate_motion(Anim::INSTANT)
                            .instant_changes();
                    }
                    arrow_wrap.child(
                        AntIcon::new(base_expand_ic.clone())
                            .size(12.0)
                            .color(arrow_fg)
                            .build(cx),
                    )
                };

                let mut icon_slot = el()
                    .key(format!("{}/icon-{}", self.key, item.key))
                    .shrink_by(0.0)
                    .child(inner);
                if matches!(
                    effective_collapsible,
                    Some(CollapsibleType::Header) | Some(CollapsibleType::Disabled)
                ) {
                    // Header mode covers icon click via trigger_box or header; icon-only gets its own handler.
                }
                if effective_collapsible == Some(CollapsibleType::Icon) {
                    if let Some(ref cb) = toggle_cb {
                        icon_slot = make_press_clickable(
                            icon_slot,
                            format!("Toggle {}", item.key),
                            Rc::clone(cb),
                        );
                    }
                }
                self.parts
                    .apply_part(CollapsePart::ExpandIcon, icon_slot, theme)
            });

            let title_content = item.label.render_styled(cx, hdr_font, hdr_fg);
            let mut title_el = el()
                .key(format!("{}/title-{}", self.key, item.key))
                .min_w(0.0)
                .child(title_content);
            if effective_collapsible != Some(CollapsibleType::Header) {
                title_el = title_el.grow(1.0);
            }
            title_el = self.parts.apply_part(CollapsePart::Title, title_el, theme);

            let extra_el = item.extra.map(|extra| {
                let mut ex = el()
                    .key(format!("{}/extra-{}", self.key, item.key))
                    .shrink_by(0.0)
                    .child(extra.render(cx));
                if effective_collapsible.is_none() {
                    // Isolate extra clicks from whole-header toggle unless nested controls consume first.
                    ex = ex.on_press(TxHandler::from_erased(|_, _| {}));
                }
                self.parts.apply_part(CollapsePart::Extra, ex, theme)
            });

            let mut hdr = row()
                .key(format!("{}/hdr-{}", self.key, item.key))
                .w_full()
                .px(hdr_px)
                .py(hdr_py)
                .gap(12.0)
                .center_y();

            if self.expand_icon_placement == ExpandIconPlacement::End {
                hdr = hdr.justify_between();
            }

            if effective_collapsible == Some(CollapsibleType::Header) {
                if self.expand_icon_placement == ExpandIconPlacement::Start {
                    let mut trigger_group = row().w_fit().gap(12.0).center_y();
                    if let Some(a) = arrow_el {
                        trigger_group = trigger_group.child(a);
                    }
                    trigger_group = trigger_group.child(title_el);
                    if let Some(ref cb) = toggle_cb {
                        trigger_group = make_press_clickable(
                            trigger_group,
                            panel_a11y_label.clone(),
                            Rc::clone(cb),
                        );
                    }
                    hdr = hdr.child(trigger_group).child(el().grow(1.0));
                    if let Some(ex) = extra_el {
                        hdr = hdr.child(ex);
                    }
                } else {
                    let mut title_trigger = title_el;
                    if let Some(ref cb) = toggle_cb {
                        title_trigger = make_press_clickable(
                            title_trigger,
                            panel_a11y_label.clone(),
                            Rc::clone(cb),
                        );
                    }
                    let mut tail = row().w_fit().gap(12.0).center_y();
                    if let Some(ex) = extra_el {
                        tail = tail.child(ex);
                    }
                    if let Some(a) = arrow_el {
                        let icon_trigger = if let Some(ref cb) = toggle_cb {
                            make_press_clickable(a, format!("Toggle {}", item.key), Rc::clone(cb))
                        } else {
                            a
                        };
                        tail = tail.child(icon_trigger);
                    }
                    hdr = hdr
                        .child(title_trigger)
                        .child(el().grow(1.0))
                        .child(tail);
                }
            } else {
                if self.expand_icon_placement == ExpandIconPlacement::Start {
                    if let Some(a) = arrow_el {
                        hdr = hdr.child(a);
                    }
                    hdr = hdr.child(title_el);
                    if let Some(ex) = extra_el {
                        hdr = hdr.child(ex);
                    }
                } else {
                    hdr = hdr.child(title_el);
                    if let Some(ex) = extra_el {
                        hdr = hdr.child(ex);
                    }
                    if let Some(a) = arrow_el {
                        hdr = hdr.child(a);
                    }
                }
            }

            if is_disabled {
                hdr = hdr
                    .role(hdr_role)
                    .label(panel_a11y_label)
                    .disabled(true)
                    .cursor(Cursor::NotAllowed);
            } else if effective_collapsible.is_none() {
                if let Some(ref cb) = toggle_cb {
                    hdr = make_press_clickable(
                        hdr,
                        panel_a11y_label,
                        Rc::clone(cb),
                    );
                }
            } else {
                hdr = hdr.cursor(Cursor::Default);
            }

            hdr = self.parts.apply_part(CollapsePart::Header, hdr, theme);

            let body_inner = col()
                .w_full()
                .pt(body_pt)
                .pb(body_pb)
                .px(body_px)
                .child(item.content);
            let mut body = col()
                .key(format!("{}/body-{}", self.key, item.key))
                .w_full();
            if let Some(bg) = body_bg {
                body = body.fill(bg);
            }
            if self.bordered && !self.ghost {
                body = body.child(el().w_full().h(1.0).fill(theme.color_border));
            }
            body = body.child(body_inner);
            body = self.parts.apply_part(CollapsePart::Body, body, theme);

            let disclosure = MotionPrimitives::animated_disclosure_box(body, expanded, theme)
                .key(format!("{}/panel-{}", self.key, item.key));

            let mut panel = col()
                .key(format!("{}/item-{}", self.key, item.key))
                .w_full()
                .child(hdr)
                .child(disclosure);
            if !self.ghost && self.item_gap <= 0.0 && idx + 1 < len {
                panel = panel.child(el().w_full().h(1.0).fill(theme.color_border));
            }
            panel = self.parts.apply_part(CollapsePart::Item, panel, theme);
            root = root.child(panel);
        }

        let root = self.parts.apply_part(CollapsePart::Root, root, theme);
        self.parts.apply_root(root, theme)
    }
}
