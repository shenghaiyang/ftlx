use std::collections::HashMap;

use fluent_syntax::ast;
use icu_plurals::PluralCategory;
use proc_macro2::{Ident, Literal, Span, TokenStream};
use quote::quote;

use crate::Result;

use super::expr::{generate_inline_expression_code, get_selector_expr_ident};
use super::ident::format_float_literal;
use super::params::Params;
use super::pattern::{PatternCode, build_return_expr, build_value_expr, generate_pattern_code};

/// Binding used for the numeric selector value inside generated branches.
///
/// Fluent variable names cannot start with an underscore, so this never shadows a
/// message parameter (a nested select over `$n` used to shadow `n: Value`).
fn number_binding() -> Ident {
    Ident::new("_n", Span::call_site())
}

const INTEGER_VARIANTS: &[(&str, i128, i128)] = &[
    ("I8", i8::MIN as i128, i8::MAX as i128),
    ("I16", i16::MIN as i128, i16::MAX as i128),
    ("I32", i32::MIN as i128, i32::MAX as i128),
    ("I64", i64::MIN as i128, i64::MAX as i128),
    ("I128", i128::MIN, i128::MAX),
    ("Isize", isize::MIN as i128, isize::MAX as i128),
    ("U8", 0, u8::MAX as i128),
    ("U16", 0, u16::MAX as i128),
    ("U32", 0, u32::MAX as i128),
    ("U64", 0, u64::MAX as i128),
    ("U128", 0, i128::MAX),
    ("Usize", 0, usize::MAX as i128),
];

fn parse_key(value: &str) -> Option<i128> {
    if let Ok(n) = value.parse::<i128>() {
        return Some(n);
    }
    let n: f64 = value.parse().ok()?;
    if n.is_finite() && n.fract() == 0.0 && n >= i128::MIN as f64 && n <= i128::MAX as f64 {
        Some(n as i128)
    } else {
        None
    }
}

fn build_number_arms(
    variants: &[ast::Variant<&str>],
    messages: &HashMap<&str, &ast::Message<&str>>,
    terms: &HashMap<&str, &ast::Term<&str>>,
    locale: Option<&str>,
    params: &mut Params,
) -> Result<TokenStream> {
    let mut int_keys: Vec<(i128, TokenStream)> = Vec::new();
    let mut float_keys: Vec<(String, TokenStream)> = Vec::new();

    for variant in variants {
        if let ast::VariantKey::NumberLiteral { value } = &variant.key {
            let (v_params, v_code) =
                generate_pattern_code(&variant.value, messages, terms, locale)?;
            params.extend(v_params);
            let body = build_return_expr(&v_code);
            if let Some(n) = parse_key(value) {
                int_keys.push((n, body));
            } else {
                float_keys.push((format_float_literal(value), body));
            }
        }
    }

    let mut arms = TokenStream::new();
    for &(name, min, max) in INTEGER_VARIANTS {
        let variant = Ident::new(name, Span::call_site());
        let mut checks = TokenStream::new();
        for (n, body) in &int_keys {
            if *n >= min && *n <= max {
                let lit = Literal::i128_unsuffixed(*n);
                checks.extend(quote! { if *v == #lit { #body } });
            }
        }
        arms.extend(quote! { ftlx::Number::#variant(v) => { #checks } });
    }

    for name in ["F32", "F64"] {
        let variant = Ident::new(name, Span::call_site());
        let mut checks = TokenStream::new();
        for (n, body) in &int_keys {
            let lit: TokenStream = format!("{n}.0")
                .parse()
                .expect("Invalid integer-as-float literal");
            checks.extend(quote! { if *v == #lit { #body } });
        }
        for (lit_str, body) in &float_keys {
            let lit: TokenStream = lit_str.parse().expect("Invalid float literal");
            checks.extend(quote! { if *v == #lit { #body } });
        }
        arms.extend(quote! { ftlx::Number::#variant(v) => { #checks } });
    }

    Ok(arms)
}

/// Generate code for a select expression.
pub(crate) fn generate_select_code(
    selector: &ast::InlineExpression<&str>,
    variants: &[ast::Variant<&str>],
    messages: &HashMap<&str, &ast::Message<&str>>,
    terms: &HashMap<&str, &ast::Term<&str>>,
    locale: Option<&str>,
) -> Result<(Params, PatternCode)> {
    let (mut params, _) = generate_inline_expression_code(selector, messages, terms, locale, true)?;

    let plural_category = if is_ordinal_selector(selector) {
        quote! { ftlx::ordinal_category }
    } else {
        quote! { ftlx::plural_category }
    };

    let has_cldr_arms = variants.iter().any(|variant| {
        !variant.default
            && matches!(&variant.key, ast::VariantKey::Identifier { name } if is_cldr_category(name))
    });
    let has_string_keys = variants.iter().any(|variant| {
        !variant.default
            && matches!(&variant.key, ast::VariantKey::Identifier { name } if !is_cldr_category(name))
    });
    let has_number_keys = variants
        .iter()
        .any(|variant| matches!(&variant.key, ast::VariantKey::NumberLiteral { .. }));
    let has_number_branch = has_number_keys || has_cldr_arms;
    let default_variant = variants.iter().find(|variant| variant.default);

    // Nothing but the default variant: emit its body directly
    if !has_number_branch && !has_string_keys {
        let default = default_variant.expect("select without a default variant");
        let (v_params, v_code) = generate_pattern_code(&default.value, messages, terms, locale)?;
        params.extend(v_params);
        return Ok((
            params,
            PatternCode {
                code: build_value_expr(&v_code),
                is_static: false,
                is_string: true,
            },
        ));
    }

    let default_code = match default_variant {
        Some(default) => {
            let (v_params, v_code) =
                generate_pattern_code(&default.value, messages, terms, locale)?;
            params.extend(v_params);
            Some(build_value_expr(&v_code))
        }
        None => None,
    };

    let mut number_branch = TokenStream::new();

    // Exact number key matches
    if has_number_keys {
        let arms = build_number_arms(variants, messages, terms, locale, &mut params)?;
        let binding = number_binding();
        number_branch.extend(quote! {
            match #binding { #arms }
        });
    }

    if has_cldr_arms {
        // CLDR category matches, resolved at runtime with the locale id baked in
        let locale_literal = locale.unwrap_or("und");
        let mut category_arms = TokenStream::new();

        for variant in variants {
            if let ast::VariantKey::Identifier { name } = &variant.key {
                if variant.default || !is_cldr_category(name) {
                    continue;
                }
                let (v_params, v_code) =
                    generate_pattern_code(&variant.value, messages, terms, locale)?;
                params.extend(v_params);
                let body = build_value_expr(&v_code);
                category_arms.extend(quote! {
                    #name => #body,
                });
            }
        }

        if let Some(default_code) = &default_code {
            category_arms.extend(quote! { _ => #default_code, });
        }

        let binding = number_binding();
        number_branch.extend(quote! {
            match #plural_category(#locale_literal, #binding) {
                #category_arms
            }
        });
    } else if let Some(default_code) = &default_code {
        // Only exact number keys: unmatched numbers fall through to the default variant
        number_branch.extend(default_code.clone());
    }

    // String key matches
    let mut string_branch = TokenStream::new();
    if has_string_keys {
        for variant in variants {
            if let ast::VariantKey::Identifier { name } = &variant.key {
                if variant.default || is_cldr_category(name) {
                    continue;
                }
                let (v_params, v_code) =
                    generate_pattern_code(&variant.value, messages, terms, locale)?;
                params.extend(v_params);
                let body = build_return_expr(&v_code);
                string_branch.extend(quote! {
                    if s == #name {
                        #body
                    }
                });
            }
        }
    }

    let selector_ident = get_selector_expr_ident(selector);
    let mut match_arms = TokenStream::new();

    if has_number_branch {
        let binding = number_binding();
        match_arms.extend(quote! {
            Value::Number(#binding) => {
                #number_branch
            }
        });
    }

    if has_string_keys {
        match_arms.extend(quote! {
            Value::String(s) => {
                #string_branch
                #default_code
            }
        });
    }

    // Only add the catch-all arm when one of the value branches is missing
    if !has_number_branch || !has_string_keys {
        match_arms.extend(quote! { _ => #default_code, });
    }

    Ok((
        params,
        PatternCode {
            code: quote! { match &#selector_ident { #match_arms } },
            is_static: false,
            is_string: true,
        },
    ))
}

/// Check if a variant key name is a CLDR plural category.
fn is_cldr_category(name: &str) -> bool {
    PluralCategory::get_for_cldr_string(name).is_some()
}

/// Check whether the selector asks for ordinal plural rules.
fn is_ordinal_selector(selector: &ast::InlineExpression<&str>) -> bool {
    let ast::InlineExpression::FunctionReference { id, arguments } = selector else {
        return false;
    };
    if !id.name.eq_ignore_ascii_case("NUMBER") {
        return false;
    }
    arguments.named.iter().any(|argument| {
        argument.name.name == "type"
            && matches!(
                &argument.value,
                ast::InlineExpression::StringLiteral { value } if *value == "ordinal"
            )
    })
}
