//! Extension traits attaching `UiCtx`/`El` operations (`from_ctx`, `render_empty`,
//! `apply_to_ctx`, `render_ctx`, `apply_shadow`) to pure [`AntTheme`] and [`ConfigProvider`].

use std::rc::Rc;

use antd_tokens::theme::{AntTheme, ConfigProvider, OpaqueHook};
use rune::{El, Shadow};

use crate::context::UiCtx;
use crate::host::DesktopHost;
use crate::store::WidgetStore;

/// Callback hook invoked by empty-aware components when `<ConfigProvider renderEmpty={...}>`
/// overrides the built-in `Empty` state.
#[derive(Clone)]
pub struct RenderEmptyHook(Rc<dyn Fn(&str, &UiCtx) -> El>);

impl std::fmt::Debug for RenderEmptyHook {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("RenderEmptyHook(..)")
    }
}

/// Extension methods on [`AntTheme`] requiring [`El`] / [`UiCtx`].
pub trait AntThemeExt {
    /// Invokes a custom `ConfigProvider::render_empty` hook if registered on this theme.
    fn try_render_empty(&self, component_name: &str, cx: &UiCtx) -> Option<El>;

    /// Applies an Ant Design shadow list onto an `El`.
    fn apply_shadow(&self, el: El, shadows: &[Shadow]) -> El;
}

impl AntThemeExt for AntTheme {
    fn try_render_empty(&self, component_name: &str, cx: &UiCtx) -> Option<El> {
        self.render_empty
            .as_ref()
            .and_then(|slot| slot.downcast_ref::<RenderEmptyHook>())
            .map(|hook| (hook.0)(component_name, cx))
    }

    fn apply_shadow(&self, mut el: El, shadows: &[Shadow]) -> El {
        for &s in shadows {
            el = el.box_shadow(s);
        }
        el
    }
}

/// Context-scoping extension methods on [`ConfigProvider`].
pub trait ConfigProviderCtxExt: Sized {
    /// Inherits theme configuration and locale from an existing [`UiCtx`].
    fn from_ctx(cx: &UiCtx) -> Self;

    /// Configures `<ConfigProvider renderEmpty={...}>` (`empty/demo/config-provider.tsx`).
    fn render_empty(self, f: impl Fn(&str, &UiCtx) -> El + 'static) -> Self;

    /// Resets any inherited `render_empty` override back to built-in `Empty`.
    fn clear_render_empty(self) -> Self;

    /// Builds a root [`UiCtx`] from this provider, `store`, and `host`.
    fn resolve_ctx(&self, store: WidgetStore, host: Rc<dyn DesktopHost>) -> UiCtx;

    /// Derives a scoped [`UiCtx`] from `cx`, applying only the theme/locale overrides set here.
    fn apply_to_ctx(&self, cx: &UiCtx) -> UiCtx;

    /// Runs `build(&scoped_cx)` with a derived [`UiCtx`] combining this provider and `cx`.
    fn render_ctx<T>(&self, cx: &UiCtx, build: impl FnOnce(&UiCtx) -> T) -> T;
}

impl ConfigProviderCtxExt for ConfigProvider {
    fn from_ctx(cx: &UiCtx) -> Self {
        Self::inherit_from_theme_and_locale(cx.theme(), cx.locale().clone())
    }

    fn render_empty(self, f: impl Fn(&str, &UiCtx) -> El + 'static) -> Self {
        self.with_render_empty_slot(Some(OpaqueHook::new(RenderEmptyHook(Rc::new(f)))))
    }

    fn clear_render_empty(self) -> Self {
        self.with_render_empty_slot(None)
    }

    fn resolve_ctx(&self, store: WidgetStore, host: Rc<dyn DesktopHost>) -> UiCtx {
        UiCtx::new(self.resolve(), self.resolve_locale(), store, host)
    }

    fn apply_to_ctx(&self, cx: &UiCtx) -> UiCtx {
        let mut out = if self.is_theme_overridden() {
            cx.with_theme(self.resolve().with_viewport(cx.theme().viewport_width))
        } else {
            cx.clone()
        };
        if let Some(locale) = self.configured_locale() {
            out = out.with_locale(locale.clone());
        }
        out
    }

    fn render_ctx<T>(&self, cx: &UiCtx, build: impl FnOnce(&UiCtx) -> T) -> T {
        let scoped = self.apply_to_ctx(cx);
        build(&scoped)
    }
}

#[cfg(test)]
mod tests {
    use antd_tokens::locale::AntLocale;
    use antd_tokens::theme::{AntTheme, ConfigProvider};
    use antd_tokens::types::PresetColor;
    use rune::text;

    use super::*;

    #[test]
    fn render_empty_hook_inherits_and_clears_across_config_providers() {
        let theme = ConfigProvider::new()
            .render_empty(|name, _| text(format!("custom:{name}")))
            .resolve();
        let cx = UiCtx::standalone(&theme);
        assert!(theme.try_render_empty("Table", &cx).is_some());

        let inherited = ConfigProvider::from_ctx(&cx).resolve();
        assert!(inherited.try_render_empty("List", &cx).is_some());

        let cleared = ConfigProvider::from_ctx(&cx).clear_render_empty().resolve();
        assert!(cleared.try_render_empty("List", &cx).is_none());
    }

    #[test]
    fn from_ctx_and_apply_to_ctx_preserve_locale_viewport_and_dark_mode() {
        let dark_en = UiCtx::standalone(&AntTheme::dark().with_viewport(960.0));
        let dark_zh = ConfigProvider::new().locale(AntLocale::zh_cn()).apply_to_ctx(&dark_en);
        assert!(dark_zh.theme().dark);
        assert_eq!(dark_zh.theme().viewport_width, 960.0);
        assert_eq!(dark_zh.locale().lang_tag(), "zh-CN");

        let inherited = ConfigProvider::from_ctx(&dark_zh)
            .primary(PresetColor::Cyan.seed())
            .apply_to_ctx(&dark_zh);
        assert!(inherited.theme().dark);
        assert_eq!(inherited.theme().seed.color_primary, PresetColor::Cyan.seed());
        assert_eq!(inherited.locale().lang_tag(), "zh-CN");
    }
}
