//! `Labels` - every i18n key used in the UI, as typed variants
//! resolving through `HasL10nKey`.

smearor_commons_i18n::l10n_keys! {
    /// The i18n message keys of the dialog chrome strings
    /// (see `i18n/en/main.ftl`).
    pub(crate) enum Labels {
        ColorDialogTitle = "color-dialog-title",
        DialogCancel = "dialog-cancel",
        DialogDismissed = "dialog-dismissed",
        DialogSelect = "dialog-select",
        FileDialogTitleOpen = "file-dialog-title-open",
        FileDialogTitleOpenMultiple = "file-dialog-title-open-multiple",
        FileDialogTitleSave = "file-dialog-title-save",
        FileDialogTitleSelectFolders = "file-dialog-title-select-folders",
        FilePickerCount = "file-picker-count",
        FontDialogTitle = "font-dialog-title",
        TextDialogTitle = "text-dialog-title",
    }
}
