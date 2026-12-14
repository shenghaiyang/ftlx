mod codegen;
mod config;
mod error;

use std::path::{Path, PathBuf};

use heck::ToUpperCamelCase;

pub use config::{Config, DEFAULT_INCLUDE_FILE, DEFAULT_SUFFIX};
pub use error::{Error, Result};
pub use icu_locale::Locale;

/// Compile all FTL files according to the config.
///
/// Each FTL file of the template locale produces one Rust file named after the
/// FTL file, containing the trait, the per-locale impls, and the facade struct.
/// Missing per-locale files fall back to the template locale's file.
pub fn compile_ftls(config: Config) -> Result<()> {
    if config.locales.is_empty() {
        return Err(Error::NoLocales);
    }

    let template_locale = config.template_locale.to_string();
    let template_dir = config.ftl_dir.join(&template_locale);
    let template_files = collect_ftl_files(&template_dir)?;
    let mut generated_stems: Vec<String> = Vec::new();

    for template_path in &template_files {
        let stem = template_path
            .file_stem()
            .and_then(|stem| stem.to_str())
            .ok_or_else(|| Error::InvalidFileName(template_path.clone()))?;
        let template_source =
            std::fs::read_to_string(template_path).map_err(|e| Error::ReadFile {
                path: template_path.clone(),
                source: e,
            })?;

        let mut locale_sources: Vec<(String, String)> = Vec::new();
        for locale in &config.locales {
            let locale_str = locale.to_string();
            let locale_path = config.ftl_dir.join(&locale_str).join(format!("{stem}.ftl"));

            let source = if locale_path.exists() {
                std::fs::read_to_string(&locale_path).map_err(|e| Error::ReadFile {
                    path: locale_path.clone(),
                    source: e,
                })?
            } else {
                template_source.clone()
            };

            locale_sources.push((locale_str, source));
        }

        let struct_name = struct_name_from_stem(stem, &config.suffix);
        let code = codegen::generate(
            &template_source,
            &locale_sources,
            &struct_name,
            &template_locale,
        )?;

        let output_path = config.output_dir.join(format!("{stem}.rs"));
        if let Some(parent) = output_path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }

        std::fs::write(&output_path, code).map_err(|e| Error::WriteFile {
            path: output_path.clone(),
            source: e,
        })?;

        generated_stems.push(stem.to_string());
    }

    if config.include_file {
        let output_path = config.output_dir.join(DEFAULT_INCLUDE_FILE);
        let code = codegen::generate_module_file(&generated_stems);
        std::fs::write(&output_path, code).map_err(|e| Error::WriteFile {
            path: output_path.clone(),
            source: e,
        })?;
    }

    Ok(())
}

/// Collect the FTL files of a locale directory, sorted by path.
fn collect_ftl_files(dir: &Path) -> Result<Vec<PathBuf>> {
    let entries = std::fs::read_dir(dir).map_err(|e| Error::ReadDir {
        path: dir.to_path_buf(),
        source: e,
    })?;

    let mut files = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|e| Error::ReadDir {
            path: dir.to_path_buf(),
            source: e,
        })?;
        let path = entry.path();
        if path.extension().and_then(|ext| ext.to_str()) == Some("ftl") {
            files.push(path);
        }
    }

    if files.is_empty() {
        return Err(Error::NoFtlFiles(dir.to_path_buf()));
    }

    files.sort();
    Ok(files)
}

/// Build the generated struct name from an FTL file stem and the configured suffix.
///
/// e.g. ("app", "Localizations") → "AppLocalizations", ("my-msgs", "Strings") → "MyMsgsStrings"
fn struct_name_from_stem(stem: &str, suffix: &str) -> String {
    format!("{}{}", stem.to_upper_camel_case(), suffix)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_struct_name_from_stem() {
        assert_eq!(
            struct_name_from_stem("app", "Localizations"),
            "AppLocalizations"
        );
        assert_eq!(
            struct_name_from_stem("errors", DEFAULT_SUFFIX),
            "ErrorsLocalizations"
        );
        assert_eq!(struct_name_from_stem("my-msgs", "Strings"), "MyMsgsStrings");
    }
}
