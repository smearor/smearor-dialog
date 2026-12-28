//! The GObject property names of the smearor-dialog widgets -
//! kebab-case, shared by the `#[property]` declarations and every
//! string-keyed glib call site (`Object::builder().property`,
//! `has_property`, `notify`, ...).

use smearor_commons_contract::PspecName;

/// `child` - the wrapped content (`SmearorDialog`, `SmearorOverlay`).
pub const CHILD: PspecName<'static> = PspecName::new("child");
/// `can-close` - whether `SmearorDialog` dismisses on backdrop click/Escape.
pub const CAN_CLOSE: PspecName<'static> = PspecName::new("can-close");
/// `rgba` - the selected color (`SmearorColorSwatch`,
/// `SmearorColorDialogButton`, `SmearorColorPicker`).
pub const RGBA: PspecName<'static> = PspecName::new("rgba");
/// `font-desc` - the selected font (`SmearorFontDialogButton`,
/// `SmearorFontPicker`).
pub const FONT_DESC: PspecName<'static> = PspecName::new("font-desc");
/// `level` - which font aspect the chooser offers (`GtkFontLevel`).
pub const LEVEL: PspecName<'static> = PspecName::new("level");
/// `language` - the chooser's `PangoLanguage` as string.
pub const LANGUAGE: PspecName<'static> = PspecName::new("language");
/// `use-features` - whether the font chooser offers OpenType features.
pub const USE_FEATURES: PspecName<'static> = PspecName::new("use-features");
/// `show-header` - whether a picker carries the `DialogHeader` (true)
/// or the footer action row (false).
pub const SHOW_HEADER: PspecName<'static> = PspecName::new("show-header");
/// `action` - the `FileChooserAction` (`SmearorFilePicker`,
/// construct-only).
pub const ACTION: PspecName<'static> = PspecName::new("action");
/// `select-multiple` - whether multiple files can be selected.
pub const SELECT_MULTIPLE: PspecName<'static> = PspecName::new("select-multiple");
/// `title` - the chrome title (`SmearorFilePicker`,
/// `SmearorFileDialog`).
pub const TITLE: PspecName<'static> = PspecName::new("title");
/// `modal` - whether `SmearorFileDialog` is modal (native fallback
/// path).
pub const MODAL: PspecName<'static> = PspecName::new("modal");
/// `accept-label` - the label of the chrome's accept button.
pub const ACCEPT_LABEL: PspecName<'static> = PspecName::new("accept-label");
/// `initial-file` - pre-selected file for open/save.
pub const INITIAL_FILE: PspecName<'static> = PspecName::new("initial-file");
/// `initial-folder` - folder the chooser starts in.
pub const INITIAL_FOLDER: PspecName<'static> = PspecName::new("initial-folder");
/// `initial-name` - pre-filled name for the save action.
pub const INITIAL_NAME: PspecName<'static> = PspecName::new("initial-name");
/// `filters` - the `FileFilter`s offered to the user.
pub const FILTERS: PspecName<'static> = PspecName::new("filters");
/// `default-filter` - the filter active on presentation.
pub const DEFAULT_FILTER: PspecName<'static> = PspecName::new("default-filter");
/// `show-count` - whether the count line below the chooser shows how
/// many files in the current folder match the active filter.
pub const SHOW_COUNT: PspecName<'static> = PspecName::new("show-count");
/// `body` - the alert's message text (`SmearorAlertPicker`).
pub const BODY: PspecName<'static> = PspecName::new("body");
/// `body-use-markup` - whether `body` is Pango markup.
pub const BODY_USE_MARKUP: PspecName<'static> = PspecName::new("body-use-markup");
/// `response` - the alert response id the last confirm/dismiss stands
/// for (`SmearorAlertPicker`, read-only).
pub const RESPONSE: PspecName<'static> = PspecName::new("response");
/// `text` - the entered text (`SmearorTextPicker`).
pub const TEXT: PspecName<'static> = PspecName::new("text");
/// `placeholder-text` - the entry's placeholder (`SmearorTextPicker`).
pub const PLACEHOLDER_TEXT: PspecName<'static> = PspecName::new("placeholder-text");
/// `requires-text` - whether a non-empty text is required for accept
/// (`SmearorTextPicker`).
pub const REQUIRES_TEXT: PspecName<'static> = PspecName::new("requires-text");
/// `show-preview` - whether the file picker shows a preview pane for
/// the selected image (`SmearorFilePicker`).
pub const SHOW_PREVIEW: PspecName<'static> = PspecName::new("show-preview");
