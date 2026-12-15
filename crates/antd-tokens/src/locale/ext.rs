//! Type-safe extensible locale registry (`CustomLocale` and [`LocaleExtensions`]).
//!
//! Mirrors [`ThemeExtensions`](crate::theme) so desktop-specific suites and third-party
//! domain widgets can resolve localized strings from the active `AntLocale::lang_tag`
//! without expanding core [`AntLocale`](super::AntLocale) fields.

use std::any::{Any, TypeId};
use std::cell::RefCell;
use std::collections::HashMap;
use std::fmt;
use std::rc::Rc;

/// Trait implemented by external or desktop-domain widgets to derive localized
/// copy from an active BCP-47 language tag (e.g., `"en-US"`, `"zh-CN"`).
///
/// # Examples
///
/// ```
/// use antd_tokens::{AntLocale, CustomLocale};
///
/// #[derive(Clone, Debug, PartialEq, Eq)]
/// struct CommandPaletteLocale {
///     placeholder: &'static str,
///     no_results: &'static str,
/// }
///
/// impl CustomLocale for CommandPaletteLocale {
///     fn for_locale(lang_tag: &str) -> Self {
///         if antd_tokens::locale::is_zh_cn_tag(lang_tag) {
///             Self {
///                 placeholder: "输入命令或搜索...",
///                 no_results: "未找到匹配命令",
///             }
///         } else {
///             Self {
///                 placeholder: "Type a command or search...",
///                 no_results: "No matching commands",
///             }
///         }
///     }
/// }
///
/// // Automatic derivation from the active `lang_tag`:
/// let en = AntLocale::en_us();
/// assert_eq!(en.ext::<CommandPaletteLocale>().placeholder, "Type a command or search...");
///
/// let zh = AntLocale::zh_cn();
/// assert_eq!(zh.ext::<CommandPaletteLocale>().placeholder, "输入命令或搜索...");
///
/// // Explicit override takes precedence over `for_locale`:
/// let custom = AntLocale::zh_cn().with_ext(CommandPaletteLocale {
///     placeholder: "快速跳转...",
///     no_results: "暂无命令",
/// });
/// assert_eq!(custom.ext::<CommandPaletteLocale>().placeholder, "快速跳转...");
/// ```
pub trait CustomLocale: 'static {
    /// Derives localized copy for `lang_tag` (e.g. `"en-US"` or `"zh-CN"`).
    fn for_locale(lang_tag: &str) -> Self
    where
        Self: Sized;
}

/// Returns `true` when `lang_tag` designates Simplified Chinese (`"zh"`, `"zh-CN"`, `"zh_CN"`, `"zh-Hans"`).
pub fn is_zh_cn_tag(lang_tag: &str) -> bool {
    let normalized = lang_tag.trim().to_ascii_lowercase().replace('_', "-");
    normalized == "zh" || normalized == "zh-cn" || normalized.starts_with("zh-hans")
}

/// Type-indexed registry of [`CustomLocale`] packs stored on [`AntLocale`](super::AntLocale).
///
/// Explicitly registered packs take precedence over automatic derivation via
/// [`CustomLocale::for_locale`], and derived packs are cached per `lang_tag` on first read.
///
/// # Examples
///
/// ```
/// use antd_tokens::locale::{CustomLocale, LocaleExtensions};
///
/// #[derive(Clone, Debug, PartialEq, Eq)]
/// struct StatusBarLocale {
///     ready: &'static str,
/// }
///
/// impl CustomLocale for StatusBarLocale {
///     fn for_locale(lang_tag: &str) -> Self {
///         if antd_tokens::locale::is_zh_cn_tag(lang_tag) {
///             Self { ready: "就绪" }
///         } else {
///             Self { ready: "Ready" }
///         }
///     }
/// }
///
/// let mut exts = LocaleExtensions::new();
/// assert_eq!(exts.get_or_derive::<StatusBarLocale>("zh-CN").ready, "就绪");
///
/// exts.insert(StatusBarLocale { ready: "Custom Ready" });
/// assert_eq!(exts.get_or_derive::<StatusBarLocale>("zh-CN").ready, "Custom Ready");
/// ```
#[derive(Default)]
pub struct LocaleExtensions {
    entries: HashMap<TypeId, Rc<dyn Any>>,
    derived_cache: RefCell<HashMap<TypeId, (String, Rc<dyn Any>)>>,
}

impl Clone for LocaleExtensions {
    fn clone(&self) -> Self {
        Self {
            entries: self.entries.clone(),
            derived_cache: RefCell::new(self.derived_cache.borrow().clone()),
        }
    }
}

impl fmt::Debug for LocaleExtensions {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("LocaleExtensions")
            .field("registered_count", &self.entries.len())
            .field("cached_derived_count", &self.derived_cache.borrow().len())
            .finish()
    }
}

impl LocaleExtensions {
    /// Creates an empty extension registry.
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers an explicit extension instance, overriding automatic derivation for `T`.
    pub fn insert<T: CustomLocale + 'static>(&mut self, ext: T) {
        let id = TypeId::of::<T>();
        self.entries.insert(id, Rc::new(ext));
        self.derived_cache.borrow_mut().remove(&id);
    }

    /// Builder-style variant of [`Self::insert`].
    pub fn with<T: CustomLocale + 'static>(mut self, ext: T) -> Self {
        self.insert(ext);
        self
    }

    /// Returns the explicitly registered extension `T`, if present.
    pub fn get<T: 'static>(&self) -> Option<Rc<T>> {
        self.entries
            .get(&TypeId::of::<T>())
            .and_then(|rc| rc.clone().downcast::<T>().ok())
    }

    /// Returns the explicitly registered override for `T`, or lazily derives and caches
    /// `T::for_locale(lang_tag)` when unregistered.
    pub fn get_or_derive<T: CustomLocale + 'static>(&self, lang_tag: &str) -> Rc<T> {
        if let Some(explicit) = self.get::<T>() {
            return explicit;
        }
        let id = TypeId::of::<T>();
        if let Some((cached_tag, cached)) = self.derived_cache.borrow().get(&id)
            && cached_tag == lang_tag
            && let Ok(typed) = cached.clone().downcast::<T>()
        {
            return typed;
        }
        let derived = Rc::new(T::for_locale(lang_tag));
        let erased: Rc<dyn Any> = derived.clone();
        self.derived_cache
            .borrow_mut()
            .insert(id, (lang_tag.to_owned(), erased));
        derived
    }

    /// Returns `true` when an explicit override for `T` has been registered.
    pub fn contains<T: 'static>(&self) -> bool {
        self.entries.contains_key(&TypeId::of::<T>())
    }

    /// Removes an explicitly registered override for `T`, returning `true` if one existed.
    pub fn remove<T: 'static>(&mut self) -> bool {
        let id = TypeId::of::<T>();
        self.derived_cache.borrow_mut().remove(&id);
        self.entries.remove(&id).is_some()
    }

    /// Number of explicitly registered overrides.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Returns `true` when no explicit overrides are registered.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Clears lazily derived cache entries (explicit overrides remain intact).
    pub fn clear_cache(&self) {
        self.derived_cache.borrow_mut().clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::locale::AntLocale;

    #[derive(Clone, Debug, PartialEq, Eq)]
    struct DesktopPaletteLocale {
        title: String,
        empty_hint: String,
    }

    impl CustomLocale for DesktopPaletteLocale {
        fn for_locale(lang_tag: &str) -> Self {
            if is_zh_cn_tag(lang_tag) {
                Self {
                    title: "命令面板".into(),
                    empty_hint: "无匹配命令".into(),
                }
            } else if lang_tag.eq_ignore_ascii_case("fr-FR") {
                Self {
                    title: "Palette de commandes".into(),
                    empty_hint: "Aucune commande".into(),
                }
            } else {
                Self {
                    title: "Command Palette".into(),
                    empty_hint: "No matching commands".into(),
                }
            }
        }
    }

    #[test]
    fn custom_locale_derives_caches_and_respects_explicit_override() {
        let en = AntLocale::en_us();
        let en_ext_a = en.ext::<DesktopPaletteLocale>();
        let en_ext_b = en.ext::<DesktopPaletteLocale>();
        assert_eq!(en_ext_a.title, "Command Palette");
        assert!(Rc::ptr_eq(&en_ext_a, &en_ext_b));
        assert!(en.extensions.is_empty());

        let zh = AntLocale::zh_cn();
        assert_eq!(zh.ext::<DesktopPaletteLocale>().title, "命令面板");

        // Changing tag on a cloned locale re-derives cleanly instead of returning stale cache.
        let fr = en.clone().with_lang_tag("fr-FR");
        assert_eq!(fr.ext::<DesktopPaletteLocale>().title, "Palette de commandes");

        let from_tag = AntLocale::from_lang_tag("zh_CN");
        assert_eq!(from_tag.lang_tag(), "zh-CN");
        assert_eq!(from_tag.ext::<DesktopPaletteLocale>().empty_hint, "无匹配命令");

        // Explicit override beats automatic derivation, and removing it falls back cleanly.
        let mut overridden = zh.with_ext(DesktopPaletteLocale {
            title: "快捷操作".into(),
            empty_hint: "无".into(),
        });
        assert_eq!(overridden.extensions.len(), 1);
        assert!(overridden.extensions.contains::<DesktopPaletteLocale>());
        assert_eq!(overridden.ext::<DesktopPaletteLocale>().title, "快捷操作");
        assert_eq!(overridden.ext::<DesktopPaletteLocale>().empty_hint, "无");

        assert!(overridden.extensions.remove::<DesktopPaletteLocale>());
        assert!(overridden.extensions.is_empty());
        assert_eq!(overridden.ext::<DesktopPaletteLocale>().title, "命令面板");
    }
}
