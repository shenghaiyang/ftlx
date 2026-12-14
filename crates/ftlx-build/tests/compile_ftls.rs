use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use ftlx_build::{Config, DEFAULT_INCLUDE_FILE, DEFAULT_SUFFIX, Locale};

struct TempDir(PathBuf);

impl TempDir {
    fn new(label: &str) -> Self {
        static COUNTER: AtomicUsize = AtomicUsize::new(0);
        let path = std::env::temp_dir().join(format!(
            "ftlx-{label}-{}-{}",
            std::process::id(),
            COUNTER.fetch_add(1, Ordering::SeqCst)
        ));
        fs::create_dir_all(&path).expect("create temp dir");
        Self(path)
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn write(path: &Path, contents: &str) {
    fs::create_dir_all(path.parent().expect("parent")).expect("create parent");
    fs::write(path, contents).expect("write file");
}

fn locale(id: &str) -> Locale {
    Locale::try_from_str(id).expect("valid locale")
}

#[test]
fn generates_one_rust_file_per_ftl_file() {
    let dir = TempDir::new("multi");
    let locales = dir.path().join("locales");
    write(
        &locales.join("en/app.ftl"),
        "welcome = Welcome!\nhello = Hello, { $name }!\n",
    );
    write(
        &locales.join("en/about.ftl"),
        "-brand = ftlx\nabout = About { -brand }.\n",
    );
    write(&locales.join("zh-CN/app.ftl"), "welcome = 欢迎！\n");

    let output = dir.path().join("out");
    Config::new()
        .ftl_dir(&locales)
        .template_locale(locale("en"))
        .output_dir(&output)
        .locales(vec![locale("en"), locale("zh-CN")])
        .compile()
        .expect("compile");

    let app = fs::read_to_string(output.join("app.rs")).expect("app.rs");
    let about = fs::read_to_string(output.join("about.rs")).expect("about.rs");

    assert!(app.contains("pub trait AppLocalizationsContract"));
    assert!(app.contains("pub struct AppLocalizationsEn"));
    assert!(app.contains("pub struct AppLocalizationsZhCn"));
    assert!(app.contains("欢迎"));
    assert!(about.contains("pub trait AboutLocalizationsContract"));
    // zh-CN has no about.ftl: the template locale's content is used instead
    assert!(about.contains("About"));
}

#[test]
fn suffix_is_configurable() {
    let dir = TempDir::new("suffix");
    let locales = dir.path().join("locales");
    write(&locales.join("en/errors.ftl"), "oops = Oops!\n");

    let output = dir.path().join("out");
    Config::new()
        .ftl_dir(&locales)
        .template_locale(locale("en"))
        .output_dir(&output)
        .suffix("Strings")
        .locales(vec![locale("en")])
        .compile()
        .expect("compile");

    let errors = fs::read_to_string(output.join("errors.rs")).expect("errors.rs");
    assert!(errors.contains("pub struct ErrorsStrings"));
    assert!(errors.contains("pub trait ErrorsStringsContract"));
}

#[test]
fn default_suffix_is_localizations() {
    assert_eq!(DEFAULT_SUFFIX, "Localizations");
}

#[test]
fn locale_files_are_sorted_by_name() {
    let dir = TempDir::new("sorted");
    let locales = dir.path().join("locales");
    write(&locales.join("en/zz.ftl"), "a = A\n");
    write(&locales.join("en/aa.ftl"), "b = B\n");

    let output = dir.path().join("out");
    Config::new()
        .ftl_dir(&locales)
        .template_locale(locale("en"))
        .output_dir(&output)
        .locales(vec![locale("en")])
        .compile()
        .expect("compile");

    let mut files: Vec<String> = fs::read_dir(&output)
        .expect("read out dir")
        .map(|entry| {
            entry
                .expect("entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    files.sort();
    assert_eq!(files, vec!["aa.rs".to_string(), "zz.rs".to_string()]);
}

#[test]
fn empty_locales_is_rejected() {
    let dir = TempDir::new("no-locales");
    let locales = dir.path().join("locales");
    write(&locales.join("en/app.ftl"), "a = A\n");

    let error = Config::new()
        .ftl_dir(&locales)
        .template_locale(locale("en"))
        .output_dir(dir.path().join("out"))
        .compile()
        .expect_err("expected an error");

    assert!(
        error.to_string().contains("No locales configured"),
        "{error}"
    );
}

#[test]
fn empty_template_directory_is_rejected() {
    let dir = TempDir::new("no-ftl");
    let locales = dir.path().join("locales");
    fs::create_dir_all(locales.join("en")).expect("create locale dir");

    let error = Config::new()
        .ftl_dir(&locales)
        .template_locale(locale("en"))
        .output_dir(dir.path().join("out"))
        .locales(vec![locale("en")])
        .compile()
        .expect_err("expected an error");

    assert!(error.to_string().contains("No .ftl files found"), "{error}");
}

#[test]
fn missing_template_directory_is_rejected() {
    let dir = TempDir::new("missing-dir");
    let error = Config::new()
        .ftl_dir(dir.path().join("locales"))
        .template_locale(locale("en"))
        .output_dir(dir.path().join("out"))
        .locales(vec![locale("en")])
        .compile()
        .expect_err("expected an error");

    assert!(
        error.to_string().contains("Failed to read directory"),
        "{error}"
    );
}

#[test]
fn missing_locale_file_falls_back_to_template() {
    let dir = TempDir::new("fallback");
    let locales = dir.path().join("locales");
    write(&locales.join("en/app.ftl"), "a = English only\n");

    let output = dir.path().join("out");
    Config::new()
        .ftl_dir(&locales)
        .template_locale(locale("en"))
        .output_dir(&output)
        .locales(vec![locale("en"), locale("zh-CN")])
        .compile()
        .expect("compile");

    let app = fs::read_to_string(output.join("app.rs")).expect("app.rs");
    assert!(app.contains("pub struct AppLocalizationsEn"));
    assert!(app.contains("pub struct AppLocalizationsZhCn"));
    // Both impls carry the template text
    assert_eq!(app.matches("English only").count(), 2);
}

#[test]
fn include_file_is_disabled_by_default() {
    let dir = TempDir::new("no-include");
    let locales = dir.path().join("locales");
    write(&locales.join("en/app.ftl"), "a = A\n");

    let output = dir.path().join("out");
    Config::new()
        .ftl_dir(&locales)
        .template_locale(locale("en"))
        .output_dir(&output)
        .locales(vec![locale("en")])
        .compile()
        .expect("compile");

    assert!(!output.join(DEFAULT_INCLUDE_FILE).exists());
}

#[test]
fn include_file_lists_every_generated_module_in_order() {
    let dir = TempDir::new("include");
    let locales = dir.path().join("locales");
    write(&locales.join("en/zz.ftl"), "a = A\n");
    write(&locales.join("en/app.ftl"), "b = B\n");

    let output = dir.path().join("out");
    Config::new()
        .ftl_dir(&locales)
        .template_locale(locale("en"))
        .output_dir(&output)
        .include_file(true)
        .locales(vec![locale("en")])
        .compile()
        .expect("compile");

    let include = fs::read_to_string(output.join(DEFAULT_INCLUDE_FILE)).expect("_includes.rs");
    assert!(include.starts_with("// This file is @generated by ftlx."));
    assert_eq!(
        include.matches("include!(\"").count(),
        2,
        "every generated file is included once: {include}"
    );
    // Sorted by file name
    let app = include.find("mod app").expect("app module");
    let zz = include.find("mod zz").expect("zz module");
    assert!(app < zz, "{include}");
    assert!(include.contains(r#"include!("app.rs");"#));
}

#[test]
fn include_file_uses_valid_module_names() {
    let dir = TempDir::new("include-names");
    let locales = dir.path().join("locales");
    write(&locales.join("en/app-errors.ftl"), "a = A\n");
    write(&locales.join("en/type.ftl"), "b = B\n");

    let output = dir.path().join("out");
    Config::new()
        .ftl_dir(&locales)
        .template_locale(locale("en"))
        .output_dir(&output)
        .include_file(true)
        .locales(vec![locale("en")])
        .compile()
        .expect("compile");

    let include = fs::read_to_string(output.join(DEFAULT_INCLUDE_FILE)).expect("_includes.rs");
    assert!(include.contains("pub mod app_errors {"), "{include}");
    assert!(
        include.contains(r#"include!("app-errors.rs");"#),
        "{include}"
    );
    assert!(include.contains("pub mod r#type {"), "{include}");
}
