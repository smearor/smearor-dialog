//! `L10n` - the crate's few user-facing strings, localized through
//! Fluent (English and German) with typed keys (`crate::labels::Labels`)
//! and `fl!` call sites. All chooser content is owned by GTK/the
//! consumer and is not localized here.

smearor_commons_i18n::l10n_catalog! {
    ("en", include_str!("../i18n/en/main.ftl")),
    ("de", include_str!("../i18n/de/main.ftl")),
}

#[cfg(test)]
mod tests {
    use super::l10n;
    use crate::labels::Labels;
    use smearor_commons_i18n::fl;

    #[test]
    fn known_message_resolves() {
        assert_ne!(fl!(l10n(), Labels::DialogCancel), "dialog-cancel");
    }

    #[test]
    fn unknown_message_falls_back_to_id() {
        assert_eq!(fl!(l10n(), "no-such-message"), "no-such-message");
    }
}
