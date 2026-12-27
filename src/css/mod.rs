//! The crate's default stylesheet (`default.css`), installed lazily
//! once a display exists.

use gtk4::CssProvider;
use gtk4::gdk::Display;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::Ordering;

const DEFAULT_CSS: &str = include_str!("default.css");

static CSS_LOADED: AtomicBool = AtomicBool::new(false);

/// Installs the crate's default stylesheet on the default display.
///
/// The provider is registered with `STYLE_PROVIDER_PRIORITY_FALLBACK`, so
/// consumer themes and additional providers always win over these defaults.
/// Called lazily from `SmearorDialog::map` - before a display exists the
/// registration is skipped and retried on the next map.
pub(crate) fn ensure_default_css() {
    if CSS_LOADED.load(Ordering::Acquire) {
        return;
    }
    let Some(display) = Display::default() else {
        return;
    };
    let provider = CssProvider::new();
    provider.load_from_string(DEFAULT_CSS);
    gtk4::style_context_add_provider_for_display(&display, &provider, gtk4::STYLE_PROVIDER_PRIORITY_FALLBACK);
    CSS_LOADED.store(true, Ordering::Release);
}
