use icu_locale::{Locale, locale};
use std::path::PathBuf;

/// Default suffix appended to the file-name-derived prefix.
pub const DEFAULT_SUFFIX: &str = "Localizations";

/// Default name of the generated module file that includes every generated file.
pub const DEFAULT_INCLUDE_FILE: &str = "_includes.rs";

/// Configuration for the ftlx build process.
///
/// Locales are laid out as one directory per locale, each holding one FTL file
/// per module:
///
/// ```text
/// locales/
/// ├── en/
/// │   ├── app.ftl
/// │   └── about.ftl
/// └── zh-CN/
///     ├── app.ftl
///     └── about.ftl
/// ```
///
/// Every FTL file of the template locale produces one Rust file, named after the
/// FTL file (`app.ftl` → `app.rs`), containing:
/// - A trait named `<File><suffix>Contract` (object-safe, with `Value` parameter types)
/// - One struct per locale implementing the trait
/// - A facade struct named `<File><suffix>` holding a `&'static dyn Trait`, resolved
///   from a runtime `Locale` by language subtag (`zh-Hans-CN` → the `zh-CN` impl) and
///   switchable through `set_locale`
///
/// With [`Config::include_file`] enabled, `_includes.rs` is generated as well, so a
/// single `include!("_includes.rs")` brings every generated module into scope
///
/// # Example
///
/// ```ignore
/// ftlx_build::Config::new()
///     .ftl_dir("locales")
///     .template_locale("en".parse().unwrap())
///     .output_dir("src/generated")
///     .suffix("Localizations")
///     .include_file(true)
///     .locales(vec!["en".parse().unwrap(), "zh-CN".parse().unwrap()])
///     .compile()
///     .unwrap();
/// ```
pub struct Config {
    /// Directory containing the per-locale directories.
    pub ftl_dir: PathBuf,
    /// Locale directory that defines the canonical message set (e.g. "en").
    /// Its impl is also the fallback for locales without a generated impl.
    pub template_locale: Locale,
    /// Output directory for the generated code.
    pub output_dir: PathBuf,
    /// Suffix appended to the file-name-derived prefix (e.g. "app" → "AppLocalizations").
    pub suffix: String,
    /// List of supported locales.
    pub locales: Vec<Locale>,
    /// Whether to emit a module file (`_includes.rs`) that includes every generated file.
    pub include_file: bool,
}

impl Config {
    /// Create a new empty configuration.
    pub fn new() -> Self {
        Self {
            ftl_dir: PathBuf::new(),
            template_locale: locale!("und"),
            output_dir: PathBuf::new(),
            suffix: DEFAULT_SUFFIX.to_string(),
            locales: Vec::new(),
            include_file: false,
        }
    }

    /// Set the directory containing the per-locale directories.
    pub fn ftl_dir(mut self, path: impl Into<PathBuf>) -> Self {
        self.ftl_dir = path.into();
        self
    }

    /// Set the locale directory that defines the canonical message set (e.g. "en").
    pub fn template_locale(mut self, locale: Locale) -> Self {
        self.template_locale = locale;
        self
    }

    /// Set the output directory for the generated code.
    pub fn output_dir(mut self, path: impl Into<PathBuf>) -> Self {
        self.output_dir = path.into();
        self
    }

    /// Set the suffix appended to the file-name-derived prefix (e.g. "Localizations").
    pub fn suffix(mut self, suffix: impl Into<String>) -> Self {
        self.suffix = suffix.into();
        self
    }

    /// Set the list of supported locales.
    pub fn locales(mut self, locales: Vec<Locale>) -> Self {
        self.locales = locales;
        self
    }

    /// Emit a module file (`_includes.rs`) that includes every generated file.
    ///
    /// Disabled by default. When enabled, a single `include!` of that file brings all
    /// generated modules into scope.
    pub fn include_file(mut self, enabled: bool) -> Self {
        self.include_file = enabled;
        self
    }

    /// Consume the config and compile all registered files.
    pub fn compile(self) -> crate::Result<()> {
        crate::compile_ftls(self)
    }
}

impl Default for Config {
    fn default() -> Self {
        Self::new()
    }
}
