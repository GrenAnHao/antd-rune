//! Zero-overhead typed semantic part modifiers (`PartModifiers<P>`) for customizing root
//! and named sub-part elements on components without heap allocation in the default path.

use std::fmt;
use std::rc::Rc;

use rune::El;

use antd_tokens::theme::AntTheme;

/// Type-erased element modifier receiving an assembled [`El`] and the active [`AntTheme`].
pub type PartModifierFn = Rc<dyn Fn(El, &AntTheme) -> El>;

/// Zero-overhead modifier container for root and typed semantic part `P` elements.
///
/// [`PartModifiers::default()`] initializes empty `Vec::new()` storage with zero heap allocation
/// and zero runtime overhead when no hooks are registered. Multiple modifiers targeting the root
/// or the same part `P` compose sequentially in registration order.
///
/// # Example
///
/// ```rust
/// use antd_primitives::primitives::PartModifiers;
/// use antd_primitives::theme::AntTheme;
/// use rune::el;
///
/// #[derive(Clone, Copy, Debug, PartialEq, Eq)]
/// enum DemoPart {
///     Frame,
///     Suffix,
/// }
///
/// let theme = AntTheme::light();
/// let mods = PartModifiers::new()
///     .map_root(|root, t| root.radius(t.border_radius_lg))
///     .map_part(DemoPart::Frame, |frame, t| frame.fill(t.primary.bg))
///     .map_part(DemoPart::Suffix, |suffix, _| suffix.opacity(0.75));
///
/// assert_eq!(mods.root_count(), 1);
/// assert_eq!(mods.part_count(), 2);
/// assert!(mods.has_part(&DemoPart::Frame));
///
/// let _root = mods.apply_root(el(), &theme);
/// let _frame = mods.apply_part(DemoPart::Frame, el(), &theme);
/// let _suffix = mods.apply_part(DemoPart::Suffix, el(), &theme);
/// ```
#[derive(Clone)]
pub struct PartModifiers<P> {
    root: Vec<PartModifierFn>,
    parts: Vec<(P, PartModifierFn)>,
}

impl<P> Default for PartModifiers<P> {
    #[inline]
    fn default() -> Self {
        Self {
            root: Vec::new(),
            parts: Vec::new(),
        }
    }
}

impl<P: fmt::Debug> fmt::Debug for PartModifiers<P> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let part_keys: Vec<&P> = self.parts.iter().map(|(p, _)| p).collect();
        f.debug_struct("PartModifiers")
            .field("root_count", &self.root.len())
            .field("parts", &part_keys)
            .finish()
    }
}

impl<P> PartModifiers<P> {
    /// Creates an empty [`PartModifiers`] with zero heap allocation.
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// Returns `true` when neither root nor part modifiers are registered.
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.root.is_empty() && self.parts.is_empty()
    }

    /// Number of registered root modifiers.
    #[inline]
    pub fn root_count(&self) -> usize {
        self.root.len()
    }

    /// Number of registered semantic part modifiers.
    #[inline]
    pub fn part_count(&self) -> usize {
        self.parts.len()
    }

    /// Returns `true` if at least one modifier is registered for `part`.
    pub fn has_part(&self, part: &P) -> bool
    where
        P: PartialEq,
    {
        self.parts.iter().any(|(p, _)| p == part)
    }

    /// Appends a root element modifier in builder-chaining style.
    pub fn map_root(mut self, f: impl Fn(El, &AntTheme) -> El + 'static) -> Self {
        self.root.push(Rc::new(f));
        self
    }

    /// Appends a pre-wrapped `Rc` root modifier in builder-chaining style.
    pub fn map_root_rc(mut self, f: PartModifierFn) -> Self {
        self.root.push(f);
        self
    }

    /// Appends a semantic part modifier in builder-chaining style.
    pub fn map_part(mut self, part: P, f: impl Fn(El, &AntTheme) -> El + 'static) -> Self {
        self.parts.push((part, Rc::new(f)));
        self
    }

    /// Appends a pre-wrapped `Rc` semantic part modifier in builder-chaining style.
    pub fn map_part_rc(mut self, part: P, f: PartModifierFn) -> Self {
        self.parts.push((part, f));
        self
    }

    /// Appends a root element modifier in place (ergonomic inside component builder setters).
    pub fn push_root(&mut self, f: impl Fn(El, &AntTheme) -> El + 'static) -> &mut Self {
        self.root.push(Rc::new(f));
        self
    }

    /// Appends a semantic part modifier in place (ergonomic inside component builder setters).
    pub fn push_part(&mut self, part: P, f: impl Fn(El, &AntTheme) -> El + 'static) -> &mut Self {
        self.parts.push((part, Rc::new(f)));
        self
    }

    /// Appends all root and part modifiers from `other` onto `self`.
    pub fn extend_from(&mut self, other: Self) {
        if !other.root.is_empty() {
            self.root.extend(other.root);
        }
        if !other.parts.is_empty() {
            self.parts.extend(other.parts);
        }
    }

    /// Applies all registered root modifiers to `el` in registration order.
    #[inline]
    pub fn apply_root(&self, mut el: El, theme: &AntTheme) -> El {
        for modifier in &self.root {
            el = modifier(el, theme);
        }
        el
    }

    /// Applies all registered modifiers matching `part` to `el` in registration order.
    #[inline]
    pub fn apply_part(&self, part: P, mut el: El, theme: &AntTheme) -> El
    where
        P: PartialEq,
    {
        for (registered_part, modifier) in &self.parts {
            if *registered_part == part {
                el = modifier(el, theme);
            }
        }
        el
    }
}

#[cfg(test)]
mod tests {
    use rune::{Color, Cx, Env, Runtime, el, row};

    use super::*;

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    enum SamplePart {
        Frame,
        Prefix,
        Suffix,
    }

    #[test]
    fn default_allocates_zero_heap_memory() {
        let mods = PartModifiers::<SamplePart>::default();
        assert!(mods.is_empty());
        assert_eq!(mods.root.capacity(), 0);
        assert_eq!(mods.parts.capacity(), 0);

        struct EmptyModsState {
            mods: PartModifiers<SamplePart>,
            theme: AntTheme,
        }
        fn view(st: &EmptyModsState, _: &mut Cx<EmptyModsState>) -> El {
            let child = st
                .mods
                .apply_part(SamplePart::Frame, el().key("frame").size(20.0, 20.0).fill(Color::BLACK), &st.theme);
            st.mods
                .apply_root(el().key("root").size(40.0, 40.0).opacity(0.5).child(child), &st.theme)
        }
        let theme = AntTheme::light();
        let mut rt = Runtime::new(
            EmptyModsState { mods, theme },
            view,
            (80.0, 80.0),
            Env::new(true, 1.0),
        );
        rt.frame(0.0);
        let els = rt.elements();
        let frame = els.iter().find(|e| e.key.as_deref() == Some("frame")).unwrap();
        let root = els.iter().find(|e| e.key.as_deref() == Some("root")).unwrap();
        assert_eq!(frame.fill, Color::BLACK);
        assert!((root.opacity - 0.5).abs() < 0.01);
    }

    #[test]
    fn root_and_part_modifiers_compose_in_order_and_work_in_runtime() {
        let theme = AntTheme::light();
        let mut mods = PartModifiers::new()
            .map_root(|e, t| e.fill(t.color_bg_container).padding(4.0))
            .map_root(|e, _| e.radius(12.0))
            .map_part(SamplePart::Frame, |e, t| e.fill(t.primary.bg))
            .map_part(SamplePart::Frame, |e, _| e.radius(10.0));
        mods.push_part(SamplePart::Suffix, |e, _| e.opacity(0.6));

        assert!(!mods.is_empty());
        assert_eq!(mods.root_count(), 2);
        assert_eq!(mods.part_count(), 3);
        assert!(mods.has_part(&SamplePart::Frame));
        assert!(mods.has_part(&SamplePart::Suffix));
        assert!(!mods.has_part(&SamplePart::Prefix));

        struct ModsState {
            mods: PartModifiers<SamplePart>,
            theme: AntTheme,
        }
        fn view(st: &ModsState, _: &mut Cx<ModsState>) -> El {
            let prefix = st
                .mods
                .apply_part(SamplePart::Prefix, el().key("prefix").size(16.0, 16.0), &st.theme);
            let frame = st
                .mods
                .apply_part(SamplePart::Frame, el().key("frame").size(80.0, 28.0), &st.theme);
            let suffix = st
                .mods
                .apply_part(SamplePart::Suffix, el().key("suffix").size(16.0, 16.0), &st.theme);
            st.mods.apply_root(
                row().key("root").child(prefix).child(frame).child(suffix),
                &st.theme,
            )
        }

        let mut rt = Runtime::new(
            ModsState {
                mods,
                theme: theme.clone(),
            },
            view,
            (200.0, 80.0),
            Env::new(true, 1.0),
        );
        rt.frame(0.0);
        let els = rt.elements();
        let by_key = |k: &str| els.iter().find(|e| e.key.as_deref() == Some(k)).unwrap();
        assert_eq!(by_key("root").fill, theme.color_bg_container);
        assert_eq!(by_key("frame").fill, theme.primary.bg);
        assert!((by_key("suffix").opacity - 0.6).abs() < 0.01);
    }
}
