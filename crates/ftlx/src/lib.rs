mod number;
mod value;

use std::cell::RefCell;
use std::collections::HashMap;
use std::str::FromStr;

use fixed_decimal::UnsignedDecimal;

pub use icu_locale::Locale;
pub use icu_plurals::{PluralCategory, PluralRuleType, PluralRules, PluralRulesOptions};
pub use number::Number;
pub use value::Value;

thread_local! {
    static PLURAL_CACHE: RefCell<HashMap<String, PluralRules>> = RefCell::new(HashMap::new());
    static ORDINAL_CACHE: RefCell<HashMap<String, PluralRules>> = RefCell::new(HashMap::new());
}

/// Returns the CLDR plural category for a given locale and number.
///
/// The returned value is one of `"zero"`, `"one"`, `"two"`, `"few"`, `"many"`, `"other"`.
/// This is used by generated code to match against plural variant keys.
///
/// # Panics
///
/// Panics if the locale string cannot be parsed or if plural rules are not available
/// for the given locale.
pub fn plural_category(locale: &str, n: &Number) -> &'static str {
    category_for(&PLURAL_CACHE, locale, n, false)
}

/// Returns the CLDR ordinal category for a given locale and number.
///
/// Used by generated code for `NUMBER(value, type: "ordinal")` select expressions.
///
/// # Panics
///
/// Panics if the locale string cannot be parsed or if ordinal rules are not available
/// for the given locale.
pub fn ordinal_category(locale: &str, n: &Number) -> &'static str {
    category_for(&ORDINAL_CACHE, locale, n, true)
}

fn category_for(
    cache: &'static std::thread::LocalKey<RefCell<HashMap<String, PluralRules>>>,
    locale: &str,
    n: &Number,
    ordinal: bool,
) -> &'static str {
    let lang_str = locale.split('-').next().unwrap_or(locale);

    let category = cache.with(|cache| {
        let mut cache = cache.borrow_mut();
        let rules = cache.entry(lang_str.to_string()).or_insert_with(|| {
            let locale: Locale = lang_str
                .parse()
                .unwrap_or_else(|_| panic!("Invalid locale: {locale}"));
            let rules = if ordinal {
                PluralRules::try_new_ordinal((&locale).into())
            } else {
                PluralRules::try_new_cardinal((&locale).into())
            };
            rules.unwrap_or_else(|_| panic!("Plural rules not available for locale: {locale}"))
        });

        rules.category_for(&{
            UnsignedDecimal::from_str(&n.abs_string())
                .unwrap_or_else(|_| panic!("Invalid number for plural rules: {n}"))
        })
    });

    match category {
        PluralCategory::Zero => "zero",
        PluralCategory::One => "one",
        PluralCategory::Two => "two",
        PluralCategory::Few => "few",
        PluralCategory::Many => "many",
        PluralCategory::Other => "other",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_plural_category_en() {
        assert_eq!(plural_category("en-US", &Number::from(1.0)), "one");
        assert_eq!(plural_category("en-US", &Number::from(2.0)), "other");
        assert_eq!(plural_category("en-US", &Number::from(0.0)), "other");
        assert_eq!(plural_category("en-US", &Number::from(42.0)), "other");
    }

    #[test]
    fn test_plural_category_zh() {
        assert_eq!(plural_category("zh-CN", &Number::from(1.0)), "other");
        assert_eq!(plural_category("zh-CN", &Number::from(42.0)), "other");
    }

    #[test]
    fn test_plural_category_large_integer() {
        assert_eq!(plural_category("en", &Number::from(u64::MAX)), "other");
        assert_eq!(plural_category("ru", &Number::from(u64::MAX)), "many");
    }

    #[test]
    fn test_plural_category_ru() {
        let cases = [
            (1.0, "one"),
            (2.0, "few"),
            (4.0, "few"),
            (5.0, "many"),
            (11.0, "many"),
            (12.0, "many"),
            (14.0, "many"),
            (21.0, "one"),
            (22.0, "few"),
            (25.0, "many"),
            (101.0, "one"),
            (111.0, "many"),
            (1.5, "other"),
            (2.5, "other"),
        ];

        for (n, expected) in cases {
            let number = Number::from(n);
            assert_eq!(plural_category("ru", &number), expected, "ru {n}");
            assert_eq!(plural_category("ru-RU", &number), expected, "ru-RU {n}");
        }
    }

    #[test]
    fn test_ordinal_category_en() {
        assert_eq!(ordinal_category("en", &Number::from(1.0)), "one");
        assert_eq!(ordinal_category("en", &Number::from(2.0)), "two");
        assert_eq!(ordinal_category("en", &Number::from(3.0)), "few");
        assert_eq!(ordinal_category("en", &Number::from(4.0)), "other");
        assert_eq!(ordinal_category("en", &Number::from(11.0)), "other");
        assert_eq!(ordinal_category("en", &Number::from(21.0)), "one");
        assert_eq!(ordinal_category("en", &Number::from(22.0)), "two");
        assert_eq!(ordinal_category("en", &Number::from(101.0)), "one");
    }

    #[test]
    fn test_ordinal_differs_from_cardinal() {
        // en: 2 is "other" for cardinal but "two" for ordinal
        assert_eq!(plural_category("en", &Number::from(2.0)), "other");
        assert_eq!(ordinal_category("en", &Number::from(2.0)), "two");
        assert_eq!(plural_category("en", &Number::from(3.0)), "other");
        assert_eq!(ordinal_category("en", &Number::from(3.0)), "few");
    }
}
