# File

## `SmearorFileDialog`

Drop-in for `Gtk.FileDialog`: same callback/future API, presenting a
`GtkFileChooserWidget` in a `SmearorDialog`. Falls back to the native
`Gtk.FileDialog` toplevel when `parent` is not inside an overlay.

```rust
let dialog = SmearorFileDialog::new();
dialog.set_filters(Some(&filters));
let file = dialog.open_future(Some(&parent_widget)).await;
```

Operations - each as callback variant plus `*_future`:

- `open` / `open_multiple` - `Ok(File)` / `Ok(ListModel)`
- `save` - `Ok(File)`
- `select_folder` / `select_multiple_folders` - `Ok(File)` / `Ok(ListModel)`

A dismissed dialog resolves to `Err(DialogError::Dismissed)` like the
native API (the message comes from the Fluent catalog).

Properties: `title` (localized defaults per action),
`accept-label` (extra accept button in the header - without it the
chooser's own action button, labelled by GTK per action, applies),
`modal`, `initial-file`/`initial-folder`/`initial-name`, `filters`,
`default-filter`. `cancellable` closes the dialog when cancelled.

## `SmearorFilePicker`

The dialog's content as a standalone widget - see
[Embedding](./embedding.md).

![Chooser with sidebar, path bar, file list and preview pane](img/file.svg)

`action` is construct-only
(`FileChooserAction::Open`/`Save`/`SelectFolder`); `activated` exposes
the selection via `file()`/`files()`. In `SelectFolder` mode an
`activated` with no row selected reports the browsed folder - the
native select-folder semantics ("choose this folder").

Extra properties beyond the shared contract:

- `show-count` - a count line listing how many files in the current
  folder match the active filter (hidden entries and subdirectories
  never count). Follows navigation, filter switching and file-system
  changes; hidden in recent/search views where no folder exists.
- `show-preview` - a preview pane beside the chooser showing the
  selected image scaled to fit, with its basename. Hidden for
  folders, non-images and empty selections; the texture decodes off
  the main loop at preview scale.
- `initial-file`/`initial-folder`/`initial-name` - applied to the
  live chooser when set after construction, not just at build time.
- `current_folder()` - the folder the chooser currently browses
  (`None` in recent/search views) - for hosts remembering the
  browsed directory when a picker card closes.
