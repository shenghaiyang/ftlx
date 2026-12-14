/// Error during code generation or compilation.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// FTL source parse errors.
    #[error("Parse error: {0}")]
    ParseError(String),

    /// Failed to read an FTL file.
    #[error("Failed to read {path}: {source}")]
    ReadFile {
        path: std::path::PathBuf,
        source: std::io::Error,
    },

    /// Failed to read a locale directory.
    #[error("Failed to read directory {path}: {source}")]
    ReadDir {
        path: std::path::PathBuf,
        source: std::io::Error,
    },

    /// A locale directory contains no FTL file.
    #[error("No .ftl files found in {0}")]
    NoFtlFiles(std::path::PathBuf),

    /// An FTL file name is not valid UTF-8.
    #[error("Invalid file name {0}")]
    InvalidFileName(std::path::PathBuf),

    /// No locale is configured.
    #[error("No locales configured")]
    NoLocales,

    /// Failed to write the generated code file.
    #[error("Failed to write {path}: {source}")]
    WriteFile {
        path: std::path::PathBuf,
        source: std::io::Error,
    },

    /// Reference to an unknown message.
    #[error("Message `{0}` not found")]
    MessageNotFound(String),

    /// Reference to an unknown term.
    #[error("Term `-{0}` not found")]
    TermNotFound(String),

    /// Attribute not found on a message.
    #[error("Attribute `{0}.{1}` not found")]
    AttributeNotFound(String, String),

    /// Message has no value to reference.
    #[error("Message `{0}` has no value")]
    NoValue(String),

    /// Unknown FTL function.
    #[error("Unknown function `{0}`")]
    UnknownFunction(String),

    /// Duplicate message id inside one FTL resource.
    #[error("Duplicate message `{0}`")]
    DuplicateMessage(String),

    /// Duplicate term id inside one FTL resource.
    #[error("Duplicate term `-{0}`")]
    DuplicateTerm(String),

    /// A term call is missing an argument for one of the term's parameters.
    #[error("Term `-{0}` requires an argument for `${1}`")]
    MissingTermArgument(String, String),

    /// Duplicate attribute on one message.
    #[error("Duplicate attribute `{0}.{1}`")]
    DuplicateAttribute(String, String),

    /// Duplicate variant key inside one select expression.
    #[error("Duplicate variant `{0}`")]
    DuplicateVariant(String),

    /// A message or term reference cycle.
    #[error("Cyclic reference: {0}")]
    CyclicReference(String),

    /// A term argument is neither a string nor a number literal.
    #[error("Term `-{0}` argument for `${1}` must be a string or number literal")]
    InvalidTermArgument(String, String),

    /// A translation uses a variable the template does not declare.
    #[error(
        "`{locale}` defines `{target}` with `${variable}`, which the template does not declare"
    )]
    UnknownVariable {
        locale: String,
        target: String,
        variable: String,
    },

    /// A translation needs runtime formatting while the template message is static.
    #[error(
        "`{locale}` defines `{target}` with runtime formatting, but the template message is static"
    )]
    DynamicTranslation { locale: String, target: String },
}

/// Alias for a [`Result`] that returns a single [`Error`].
pub type Result<T> = std::result::Result<T, Error>;
