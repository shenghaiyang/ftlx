use std::io::Result;

fn main() -> Result<()> {
    let output_dir = "target/l10n";
    if std::fs::exists(output_dir).unwrap_or(false) {
        std::fs::remove_dir_all(output_dir).expect("Could not remove l10n directory");
    }
    ftlx_build::Config::new()
        .ftl_dir("locales")
        .template_locale("en".parse().unwrap())
        .output_dir(output_dir)
        .locales(vec![
            "en".parse().unwrap(),
            "zh-CN".parse().unwrap(),
            "ru".parse().unwrap(),
        ])
        .include_file(true)
        .compile()
        .expect("Could not compile locales");
    Ok(())
}
