use heck::ToSnakeCase;
use proc_macro2::{Ident, Span};

/// Convert an FTL identifier (kebab-case or camelCase) to a Rust ident (snake_case).
/// Uses the `r#` raw prefix when the name is a Rust keyword.
pub(crate) fn ftl_to_rust_ident(name: &str) -> Ident {
    let snake = name.to_snake_case();

    if syn::parse_str::<syn::Ident>(&snake).is_ok() {
        return Ident::new(&snake, Span::call_site());
    }

    if syn::parse_str::<syn::Ident>(&format!("r#{snake}")).is_ok() {
        return Ident::new_raw(&snake, Span::call_site());
    }

    // Keywords that cannot be raw identifiers (`self`, `crate`, `super`, `_`)
    Ident::new(&format!("{snake}_"), Span::call_site())
}

/// Convert a number literal string to a valid f64 literal expression.
/// e.g. "1" -> "1.0", "0.0" -> "0.0", "42" -> "42.0"
pub(crate) fn format_float_literal(value: &str) -> String {
    let n: f64 = value.parse().unwrap_or(0.0);
    if n.fract() == 0.0 && !value.contains('.') {
        format!("{n}.0")
    } else {
        value.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ftl_to_rust_ident() {
        assert_eq!(
            ftl_to_rust_ident("unread-emails").to_string(),
            "unread_emails"
        );
        assert_eq!(ftl_to_rust_ident("userName").to_string(), "user_name");
        assert_eq!(ftl_to_rust_ident("type").to_string(), "r#type");
        assert_eq!(ftl_to_rust_ident("match").to_string(), "r#match");
        assert_eq!(ftl_to_rust_ident("self").to_string(), "self_");
        assert_eq!(ftl_to_rust_ident("crate").to_string(), "crate_");
    }

    #[test]
    fn test_format_float_literal() {
        assert_eq!(format_float_literal("1"), "1.0");
        assert_eq!(format_float_literal("0.0"), "0.0");
        assert_eq!(format_float_literal("1.5"), "1.5");
    }
}
