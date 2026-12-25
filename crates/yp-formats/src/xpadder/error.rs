#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum Error {
    #[error(
        "{}",
        yp_model::i18n::tr(
            "Die Datei enthält ungültiges UTF-16",
            "The file contains invalid UTF-16"
        )
    )]
    InvalidUtf16,
    #[error(
        "{} DataType={expected}, {} {found:?}",
        yp_model::i18n::tr("Erwartet wurde", "Expected"),
        yp_model::i18n::tr("gefunden wurde", "found")
    )]
    WrongDataType {
        expected: &'static str,
        found: Option<String>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Warning {
    pub key: String,
    pub value: String,
    pub message: &'static str,
}

impl Warning {
    pub(crate) fn new(key: &str, value: &str, message: &'static str) -> Self {
        Self {
            key: key.to_owned(),
            value: value.to_owned(),
            message,
        }
    }
}
