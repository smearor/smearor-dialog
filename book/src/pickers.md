# Pickers

Every picker exists in two shapes:

- **Drop-in** - a button or service object that presents the dialog
  itself (`SmearorColorDialogButton`, `SmearorFontDialogButton`,
  `SmearorFileDialog`). These fall back to the native toplevel when no
  `SmearorOverlay` ancestor exists.
- **Standalone picker** - the dialog content as an embeddable widget
  (`SmearorColorPicker`, `SmearorFontPicker`, `SmearorFilePicker`,
  `SmearorAlertPicker`, `SmearorTextPicker`) for hosts supplying
  their own chrome - see [Embedding](./pickers/embedding.md).

The chooser widgets (`GtkColorChooserWidget`,
`GtkFontChooserWidget`, `GtkFileChooserWidget`) are deprecated since
GTK 4.10 but remain the only reusable in-process choosers GTK ships -
the crate wraps them once so the deprecation lives in one place.
