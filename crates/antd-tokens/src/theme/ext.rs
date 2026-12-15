//! Type-safe open extension tokens (`CustomToken`, `ThemeExtensions`) for downstream crates
//! and custom widgets.

use std::any::{Any, TypeId};
use std::collections::HashMap;
use std::fmt;
use std::rc::Rc;

use super::token::AntTheme;

/// Open extension token trait enabling downstream crates and custom widgets to derive
/// typed design tokens from any resolved [`AntTheme`].
///
/// Registering a `CustomToken` via [`ThemeConfig::register_token`](super::ThemeConfig::register_token)
/// or [`ConfigProvider::register_token`](super::ConfigProvider::register_token) pre-computes
/// the derived token once per theme resolution and caches it in [`ThemeExtensions`]. Querying
/// an unregistered token via [`AntTheme::ext`] safely falls back to calling `T::derive(theme)`.
///
/// # Example
///
/// ```rust
/// use antd_tokens::prelude::*;
/// use rune::Color;
///
/// #[derive(Clone, Debug, PartialEq)]
/// struct EditorPanelTokens {
///     gutter_bg: Color,
///     active_line_bg: Color,
///     row_height: f32,
/// }
///
/// impl CustomToken for EditorPanelTokens {
///     fn derive(theme: &AntTheme) -> Self {
///         Self {
///             gutter_bg: if theme.dark { theme.color_bg_elevated } else { theme.color_fill_alter },
///             active_line_bg: theme.primary.bg,
///             row_height: theme.control_height_sm,
///         }
///     }
/// }
///
/// let theme = ConfigProvider::new()
///     .dark(true)
///     .density(DensityProfile::IdeDense)
///     .register_token::<EditorPanelTokens>()
///     .resolve();
///
/// let tokens = theme.ext::<EditorPanelTokens>();
/// assert_eq!(tokens.gutter_bg, theme.color_bg_elevated);
/// assert_eq!(tokens.row_height, theme.control_height_sm);
/// ```
pub trait CustomToken: 'static {
    /// Derives this custom token value from the resolved `theme`.
    fn derive(theme: &AntTheme) -> Self
    where
        Self: Sized;
}

#[derive(Clone)]
struct RegisteredExtension {
    id: TypeId,
    type_name: &'static str,
    derive_fn: fn(&AntTheme) -> Rc<dyn Any>,
}

/// Ordered registry of [`CustomToken`] derivers stored on [`ThemeConfig`](super::ThemeConfig).
#[derive(Clone, Default)]
pub struct ThemeExtensionRegistry {
    entries: Vec<RegisteredExtension>,
}

impl fmt::Debug for ThemeExtensionRegistry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let names: Vec<&'static str> = self.entries.iter().map(|e| e.type_name).collect();
        f.debug_struct("ThemeExtensionRegistry")
            .field("types", &names)
            .finish()
    }
}

impl PartialEq for ThemeExtensionRegistry {
    fn eq(&self, other: &Self) -> bool {
        self.entries.len() == other.entries.len()
            && self
                .entries
                .iter()
                .all(|a| other.entries.iter().any(|b| b.id == a.id))
    }
}

impl ThemeExtensionRegistry {
    /// Creates an empty extension registry.
    pub fn new() -> Self {
        Self::default()
    }

    /// Returns the number of registered custom token types.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Returns `true` if no custom token types are registered.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Returns `true` if `T` is registered.
    pub fn contains<T: CustomToken>(&self) -> bool {
        let id = TypeId::of::<T>();
        self.entries.iter().any(|e| e.id == id)
    }

    /// Registers `T` to be pre-derived whenever a [`ThemeConfig`](super::ThemeConfig) is resolved.
    ///
    /// Re-registering the same type is idempotent.
    pub fn register<T: CustomToken>(&mut self) {
        fn derive_erased<T: CustomToken>(theme: &AntTheme) -> Rc<dyn Any> {
            Rc::new(T::derive(theme))
        }

        let id = TypeId::of::<T>();
        if self.entries.iter().any(|e| e.id == id) {
            return;
        }
        self.entries.push(RegisteredExtension {
            id,
            type_name: std::any::type_name::<T>(),
            derive_fn: derive_erased::<T>,
        });
    }

    /// Derives all registered tokens in registration order into `theme.extensions`.
    pub(crate) fn derive_into(&self, theme: &mut AntTheme) {
        for entry in &self.entries {
            let value = (entry.derive_fn)(theme);
            theme.extensions.insert_erased(entry.id, value);
        }
    }
}

/// Type-keyed registry of pre-derived [`CustomToken`] instances stored on [`AntTheme`].
///
/// Registered extensions are derived once during [`AntTheme::from_config`] and cached as
/// `Rc<dyn Any>` keyed by [`TypeId`]. Reading an extension via [`ThemeExtensions::get`] or
/// [`AntTheme::ext`] performs an O(1) `TypeId` lookup and cheap `Rc::clone`.
///
/// # Example
///
/// ```rust
/// use antd_tokens::prelude::*;
/// use rune::Color;
///
/// #[derive(Clone, Debug, PartialEq)]
/// struct StatusBarTokens {
///     height: f32,
///     accent: Color,
/// }
///
/// impl CustomToken for StatusBarTokens {
///     fn derive(theme: &AntTheme) -> Self {
///         Self {
///             height: theme.control_height_sm,
///             accent: theme.primary.base,
///         }
///     }
/// }
///
/// let theme = ConfigProvider::new()
///     .primary(PresetColor::Purple.seed())
///     .register_token::<StatusBarTokens>()
///     .resolve();
///
/// assert!(theme.extensions.contains::<StatusBarTokens>());
/// assert_eq!(theme.ext::<StatusBarTokens>().accent, theme.primary.base);
/// ```
#[derive(Clone, Default)]
pub struct ThemeExtensions {
    entries: HashMap<TypeId, Rc<dyn Any>>,
    registry: ThemeExtensionRegistry,
}

impl fmt::Debug for ThemeExtensions {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ThemeExtensions")
            .field("count", &self.entries.len())
            .field("registry", &self.registry)
            .finish()
    }
}

impl ThemeExtensions {
    /// Creates an empty extension container.
    pub fn new() -> Self {
        Self::default()
    }

    /// Creates an extension container preserving `registry` for downstream `from_theme` inheritance.
    pub(crate) fn from_registry(registry: &ThemeExtensionRegistry) -> Self {
        Self {
            entries: HashMap::with_capacity(registry.len()),
            registry: registry.clone(),
        }
    }

    /// Returns the number of pre-derived extension entries stored in this theme.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Returns `true` if no pre-derived extension entries are stored.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Returns `true` if a pre-derived instance of `T` is present.
    pub fn contains<T: CustomToken>(&self) -> bool {
        self.entries.contains_key(&TypeId::of::<T>())
    }

    /// Inserts or replaces a concrete custom token instance `T`.
    pub fn insert<T: CustomToken>(&mut self, value: T) {
        self.entries.insert(TypeId::of::<T>(), Rc::new(value));
    }

    /// Looks up a pre-derived instance of `T`, returning `None` if `T` was not registered.
    pub fn get<T: CustomToken>(&self) -> Option<Rc<T>> {
        let any_rc = self.entries.get(&TypeId::of::<T>())?;
        Rc::downcast::<T>(Rc::clone(any_rc)).ok()
    }

    pub(crate) fn insert_erased(&mut self, id: TypeId, value: Rc<dyn Any>) {
        self.entries.insert(id, value);
    }

    pub(crate) fn registry(&self) -> &ThemeExtensionRegistry {
        &self.registry
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use rune::Color;

    use super::*;
    use crate::theme::{ConfigProvider, DensityProfile, SeedToken, ThemeAlgorithm, ThemeConfig};
    use crate::types::{PresetColor, to_hex};

    thread_local! {
        static DERIVE_CALLS: Cell<usize> = const { Cell::new(0) };
    }

    #[derive(Clone, Debug, PartialEq)]
    struct WorkbenchTokens {
        sidebar_bg: Color,
        accent: Color,
        accent_soft: Color,
        row_height: f32,
        dark: bool,
    }

    impl CustomToken for WorkbenchTokens {
        fn derive(theme: &AntTheme) -> Self {
            DERIVE_CALLS.with(|c| c.set(c.get() + 1));
            Self {
                sidebar_bg: if theme.dark {
                    theme.color_bg_elevated
                } else {
                    theme.color_bg_layout
                },
                accent: theme.primary.base,
                accent_soft: theme.primary.bg,
                row_height: theme.control_height_sm,
                dark: theme.dark,
            }
        }
    }

    #[derive(Clone, Debug, PartialEq)]
    struct DependentPanelTokens {
        header_bg: Color,
        double_row: f32,
    }

    impl CustomToken for DependentPanelTokens {
        fn derive(theme: &AntTheme) -> Self {
            let wb = theme.ext::<WorkbenchTokens>();
            Self {
                header_bg: wb.accent_soft,
                double_row: wb.row_height * 2.0,
            }
        }
    }

    #[derive(Clone, Debug, PartialEq)]
    struct UnregisteredTokens {
        surface: Color,
        pad: f32,
    }

    impl CustomToken for UnregisteredTokens {
        fn derive(theme: &AntTheme) -> Self {
            Self {
                surface: theme.color_bg_container,
                pad: theme.padding_sm,
            }
        }
    }

    #[test]
    fn registered_tokens_derive_and_rederive_across_light_dark_and_primary() {
        let before = DERIVE_CALLS.with(|c| c.get());

        let light_blue_cfg = ThemeConfig::default()
            .register_token::<WorkbenchTokens>()
            .register_token::<WorkbenchTokens>(); // idempotent duplicate registration
        assert_eq!(light_blue_cfg.extensions.len(), 1);
        assert!(light_blue_cfg.extensions.contains::<WorkbenchTokens>());

        let light_blue = AntTheme::from_config(&light_blue_cfg);
        assert_eq!(DERIVE_CALLS.with(|c| c.get()), before + 1);
        assert!(light_blue.extensions.contains::<WorkbenchTokens>());

        let wb_light_a = light_blue.ext::<WorkbenchTokens>();
        let wb_light_b = light_blue.ext::<WorkbenchTokens>();
        assert!(Rc::ptr_eq(&wb_light_a, &wb_light_b));
        // Repeated ext() reads reuse the cached Rc without re-deriving.
        assert_eq!(DERIVE_CALLS.with(|c| c.get()), before + 1);
        assert!(!wb_light_a.dark);
        assert_eq!(to_hex(wb_light_a.sidebar_bg), "#F5F5F5");
        assert_eq!(to_hex(wb_light_a.accent), "#1677FF");
        assert_eq!(wb_light_a.row_height, 24.0);

        // Dark + Purple + IdeDense re-derives cleanly via ThemeConfig and via from_theme
        let dark_purple = AntTheme::from_config(
            &ThemeConfig {
                seed: SeedToken {
                    color_primary: PresetColor::Purple.seed(),
                    ..SeedToken::default()
                },
                algorithms: vec![ThemeAlgorithm::Dark],
                density: Some(DensityProfile::IdeDense),
                ..ThemeConfig::default()
            }
            .register_token::<WorkbenchTokens>(),
        );
        let wb_dark = dark_purple.ext::<WorkbenchTokens>();
        assert!(wb_dark.dark);
        assert_eq!(to_hex(wb_dark.sidebar_bg), "#1F1F1F");
        assert_eq!(wb_dark.accent, dark_purple.primary.base);
        assert_eq!(wb_dark.accent_soft, dark_purple.primary.bg);
        assert_eq!(wb_dark.row_height, 18.0);
        assert_ne!(wb_dark.accent, wb_light_a.accent);
        assert_ne!(wb_dark.sidebar_bg, wb_light_a.sidebar_bg);

        // Inheriting from an existing theme via ConfigProvider::from_theme automatically re-derives
        let derived_dark = ConfigProvider::from_theme(&light_blue)
            .dark(true)
            .primary(PresetColor::Purple.seed())
            .density(DensityProfile::IdeDense)
            .resolve();
        assert_eq!(*derived_dark.ext::<WorkbenchTokens>(), *wb_dark);
    }

    #[test]
    fn unregistered_tokens_fall_back_deterministically_without_panic() {
        let light = AntTheme::light();
        let dark = AntTheme::ide_dense();

        assert!(!light.extensions.contains::<UnregisteredTokens>());
        assert!(light.extensions.get::<UnregisteredTokens>().is_none());

        let u_light = light.ext::<UnregisteredTokens>();
        assert_eq!(u_light.surface, light.color_bg_container);
        assert_eq!(u_light.pad, 12.0);

        let u_dark_ide = ConfigProvider::from_theme(&dark).dark(true).resolve();
        let u_dense = u_dark_ide.ext::<UnregisteredTokens>();
        assert_eq!(to_hex(u_dense.surface), "#141414");
        assert_eq!(u_dense.pad, 4.0);
    }

    #[test]
    fn dependent_custom_tokens_derive_in_registration_order() {
        let mut cfg = ThemeConfig::default();
        cfg.register_token_mut::<WorkbenchTokens>()
            .register_token_mut::<DependentPanelTokens>();
        let theme = ConfigProvider::new()
            .primary(PresetColor::Cyan.seed())
            .density(DensityProfile::DesktopCompact)
            .register_token::<WorkbenchTokens>()
            .register_token::<DependentPanelTokens>()
            .resolve();

        assert_eq!(cfg.extensions.len(), 2);
        let panel = theme.ext::<DependentPanelTokens>();
        assert_eq!(panel.header_bg, theme.primary.bg);
        assert_eq!(panel.double_row, theme.control_height_sm * 2.0);
    }
}
