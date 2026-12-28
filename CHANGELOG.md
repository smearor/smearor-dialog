# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- `SmearorAlertPicker`: the `AdwAlertDialog` counterpart - a `title`
  and `body` (`body-use-markup`) over a row of id-keyed response
  buttons (`add_response`, `set_response_appearance`,
  `set_default_response`, `set_close_response`). A response click
  records its id in `response` and emits `activated`; the close
  response and `_Cancel` emit `cancelled`.
- `SmearorTextPicker`: a single-line text input ("save as",
  "rename") - `text` mirrors the entry live, `placeholder-text`,
  `requires-text` (default) keeps accept insensitive while empty.
  `activated` fires on accept or Enter, `cancelled` on `_Cancel`.
- `SmearorFilePicker` gained `show-preview`: a preview pane next to
  the chooser showing the selected image (scaled to fit, with its
  basename) - hidden for folders, non-images and empty selections.
  The texture decodes off the main loop.
- `SmearorFilePicker` gained `show-count`: a count line listing how
  many files in the current folder match the active filter (hidden
  entries and subdirectories never count). It renders left-aligned in
  the footer action row, or under the chooser while `show-header` is
  on. The count follows folder navigation, filter switching and
  file-system changes via a monitored `GtkDirectoryList`; it
  disappears in views without a folder (recent/search).
- `SmearorFilePicker::current_folder()` returns the folder the
  chooser currently browses (`None` in recent/search views) - for
  hosts remembering the browsed directory when a picker card closes.

### Fixed

- `SmearorFilePicker`'s `initial-file`, `initial-folder` and
  `initial-name` were no-ops when set after construction: they now
  apply to the live chooser, so a remembered `initial-folder` also
  survives GTK's `startup-mode=recent` reload at map time.
- `SmearorFilePicker` emitted an empty `activated` file list when
  confirming `select-folder` with no row selected; it now reports
  the browsed folder, matching native select-folder semantics.
- `SmearorFontPicker`'s family list collapsed to a single row when
  the picker was laid out at natural size (e.g. inside a
  floating-board card): the chooser's internal `GtkScrolledWindow`
  now requests a minimum content height (~six families).
- The default stylesheet is installed at most once per process
  (`ensure_default_css`), not once per dialog instance.

### Changed

- The backdrop's CSS node is named `smearor-dialog-backdrop` (dashed,
  namespaced); `SmearorDialog`, `SmearorOverlay` and
  `SmearorColorSwatch` carry `smearor-dialog`, `smearor-overlay` and
  `smearor-color-swatch` respectively.
- The crate's default CSS moved into `src/css/default.css` and is
  registered at `STYLE_PROVIDER_PRIORITY_FALLBACK`, so consumer themes
  always win.
- The picker dialogs' header chrome (`adw::HeaderBar` vs
  `GtkHeaderBar`) is shared through `header::DialogHeader`.
- User-facing strings are localized through the embedded Fluent
  catalog (`i18n/{en,de}/main.ftl`, `smearor-commons-i18n`) instead of
  per-file gettext helpers.

### Added

- `adwaita` feature: libadwaita picker chrome (`adw::HeaderBar` +
  `adw::WindowTitle`) plus a `smearor_dialog::adw` re-export for
  `adw::init()`.
- `smearor-commons-color` feature: `Color<f32>` accessors
  (`with_color`/`color`/`set_color`) on `SmearorColorSwatch`,
  `SmearorColorDialogButton` and `SmearorColorPicker`.
- `SmearorColorSwatch` is now a public export.
- `SmearorColorPicker`: the color-picking content
  `SmearorColorDialogButton` wraps in a `SmearorDialog`, as a
  standalone embeddable widget - e.g. as card content on a
  floating-board. `rgba` mirrors the chooser's live selection;
  `activated`/`cancelled` signals carry `_Select`/`_Cancel`. With
  `show-header` off, the actions drop into a footer row for hosts
  supplying their own title bar.
- `SmearorFontPicker`: same pattern for fonts - `font-desc` mirrors
  the chooser's live selection; `level`/`language`/`use-features` map
  the `GtkFontDialogButton` contract onto the embedded
  `GtkFontChooserWidget`.
- `SmearorFilePicker`: same pattern for files - `action`
  (construct-only), `select-multiple`, `title`, `accept-label`,
  `initial-file`/`initial-folder`/`initial-name`, `filters` and
  `default-filter`; `activated` exposes the selection through
  `file()`/`files()`.
- `test_support::gtk_guard` serializes GTK-touching unit tests;
  previously concurrent widget construction raced GLib/GIO global
  state (deadlocks, heap corruption, OOM-killed allocation bursts).
