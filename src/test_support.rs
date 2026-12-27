//! Test helpers - the GTK serialization guard.

use std::sync::Mutex;
use std::sync::MutexGuard;

/// Serializes every GTK-touching test.
///
/// GTK4 is single-threaded and `cargo test` runs each `#[test]` on its
/// own worker thread: concurrent widget construction races GLib/GIO
/// global state (`g_static_resource_init` assertion, deadlocks, heap
/// corruption - observed as hangs, SIGSEGV and an ~80 GiB allocation
/// burst killed by the OOM killer). Tests take this guard before
/// `gtk4::init()`, so the first caller wins init on its thread race
/// free. A later test on a different thread cannot use GTK at all
/// (`init()` would panic, widget construction off the init thread is
/// UB) and vacuously skips.
pub fn gtk_guard() -> Option<MutexGuard<'static, ()>> {
    static LOCK: Mutex<()> = Mutex::new(());
    let guard = LOCK.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    if gtk4::is_initialized() && !gtk4::is_initialized_main_thread() {
        return None;
    }
    if gtk4::init().is_err() {
        return None;
    }
    Some(guard)
}
