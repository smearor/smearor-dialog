# Patching Recipes: In-Window Dialogs

How to replace GTK4's toplevel dialogs with `smearor-dialog` drop-ins
in an application you are patching (so dialogs live inside the window
tree and follow ancestor transformations such as `RotationWidget`).

## Prerequisite: a `SmearorOverlay` host

Every drop-in needs a `SmearorOverlay` ancestor to present into. When
the app also uses `smearor-wrot-rotation`'s `RotationService`, all
three wrap paths (`install`, `wrap_dialog`, `wrap_window_child`)
insert one automatically. Otherwise wrap the window content manually:

```rust
let overlay = SmearorOverlay::new();
let content = window.child();          // existing content
window.set_child(Some(&overlay));
overlay.set_child(content.as_ref());
```

## Recipes

### `SmearorColorDialogButton` - replaces `GtkColorDialogButton`

| Step | Change |
|---|---|
| 1 | `Cargo.toml`: `smearor-dialog = { path = "../smearor-dialog" }` |
| 2 | `class_init`: `smearor_dialog::SmearorColorDialogButton::ensure_type();` before `bind_template()` |
| 3 | `.blp`: `ColorDialogButton` → `$SmearorColorDialogButton`; remove a `dialog:` property block (it is generated internally) |
| 4 | `imp` struct: `TemplateChild<ColorDialogButton>` → `TemplateChild<SmearorColorDialogButton>`; update the `use` import |

Property parity: `rgba` (get/set/notify). The `dialog` property does
not exist - fallback uses `GtkColorDialog` internally.

### `SmearorFontDialogButton` - replaces `GtkFontDialogButton`

Same four steps; blueprint symbol `$SmearorFontDialogButton`.

Property parity: `font-desc`, `level` (`FontLevel` → chooser-level
mask), `language`, `use-features`. The `dialog` property does not
exist - fallback uses `GtkFontDialog` internally.

### `SmearorFileDialog` - replaces `GtkFileDialog`

The dialog object is created in code, so the recipe differs:

| Step | Change |
|---|---|
| 1 | `Cargo.toml`: dependency as above |
| 2 | Replace `gtk4::FileDialog::builder()...build()` with `SmearorFileDialog` plus the same property names (`title`, `modal`, `accept-label`, `initial-file`, `initial-folder`, `initial-name`, `filters`, `default-filter`) |
| 3 | Change the call site: `open/save/select_folder(parent_window, ...)` → pass a widget **inside** the window (any descendant; the dialog finds its `SmearorOverlay` ancestor itself). A `&gtk4::Window` also works - it is a `Widget`. |
| 4 | API parity: `open`, `open_multiple`, `save`, `select_folder`, `select_multiple_folders` (each with `cancellable` + callback) and `*_future` variants |

Async result contract is identical: `Ok` on accept,
`Err(DialogError::Dismissed)` on cancel/backdrop/Escape.

## Fallback behaviour

Each drop-in checks for a `SmearorOverlay` ancestor first; when none
exists it delegates to the native GTK4 dialog (`GtkColorDialog`,
`GtkFontDialog`, `GtkFileDialog`). Patched widgets therefore work in
unpatched hosts too.

## Known limitations

- `GtkColorChooserWidget`/`GtkFontChooserWidget`/`GtkFileChooserWidget`
  are deprecated since GTK 4.10 but remain the only reusable
  in-process chooser widgets GTK ships.
- `SmearorFileDialog` bypasses the xdg-desktop-portal file chooser
  (portal apps keep working via the native fallback only when no
  overlay host exists - consider whether that is desired before
  patching sandboxed apps).
- `GtkFileDialogButton`'s `font-features`/`filter-func`-level
  customization is not covered by the drop-ins.
