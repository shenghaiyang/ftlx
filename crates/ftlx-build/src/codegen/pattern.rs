use std::collections::HashMap;

use fluent_syntax::ast;
use proc_macro2::TokenStream;
use quote::quote;

use crate::Result;

use super::expr::generate_expression_code;
use super::params::Params;

/// Result of generating code for a pattern.
pub(crate) struct PatternCode {
    pub(crate) code: TokenStream,
    pub(crate) is_static: bool,
    pub(crate) is_string: bool,
}

/// One piece of a pattern: either literal text or a placeable expression.
enum Part {
    Text(String),
    Expr { code: TokenStream, is_string: bool },
}

/// Generate Rust code for a pattern.
pub(crate) fn generate_pattern_code(
    pattern: &ast::Pattern<&str>,
    messages: &HashMap<&str, &ast::Message<&str>>,
    terms: &HashMap<&str, &ast::Term<&str>>,
    locale: Option<&str>,
) -> Result<(Params, PatternCode)> {
    let mut all_params = Params::default();
    let mut parts: Vec<Part> = Vec::new();

    for element in &pattern.elements {
        match element {
            ast::PatternElement::TextElement { value } => {
                parts.push(Part::Text(value.to_string()));
            }
            ast::PatternElement::Placeable { expression } => {
                let (expr_params, expr_code) =
                    generate_expression_code(expression, messages, terms, locale)?;
                all_params.extend(expr_params);
                parts.push(Part::Expr {
                    code: expr_code.code,
                    is_string: expr_code.is_string,
                });
            }
        }
    }

    if parts.is_empty() {
        return Ok((
            all_params,
            PatternCode {
                code: quote! { "" },
                is_static: true,
                is_string: false,
            },
        ));
    }

    // Literal text only: emit a single string literal
    if let [Part::Text(text)] = parts.as_slice() {
        return Ok((
            all_params,
            PatternCode {
                code: quote! { #text },
                is_static: true,
                is_string: false,
            },
        ));
    }

    // A single placeable and nothing else: emit its value as a `String`
    if let [Part::Expr { code, is_string }] = parts.as_slice() {
        let code = if *is_string {
            quote! { #code }
        } else {
            quote! { (#code).to_string() }
        };
        return Ok((
            all_params,
            PatternCode {
                code,
                is_static: false,
                is_string: true,
            },
        ));
    }

    // Mixed content: build a `format!()` call
    let mut fmt_str = String::new();
    let mut args: Vec<TokenStream> = Vec::new();
    for part in &parts {
        match part {
            Part::Text(text) => {
                for ch in text.chars() {
                    match ch {
                        '{' => fmt_str.push_str("{{"),
                        '}' => fmt_str.push_str("}}"),
                        c => fmt_str.push(c),
                    }
                }
            }
            Part::Expr { code, .. } => {
                fmt_str.push_str("{}");
                args.push(quote! { (#code) });
            }
        }
    }

    Ok((
        all_params,
        PatternCode {
            code: quote! { format!(#fmt_str, #(#args),*) },
            is_static: false,
            is_string: true,
        },
    ))
}

/// Build the value expression of a `PatternCode` (no `return`).
pub(crate) fn build_value_expr(code: &PatternCode) -> TokenStream {
    let body = &code.code;
    if code.is_static {
        quote! { (#body).to_string() }
    } else {
        quote! { #body }
    }
}

/// Build a `return` expression from a `PatternCode`.
pub(crate) fn build_return_expr(code: &PatternCode) -> TokenStream {
    let value = build_value_expr(code);
    quote! { return #value; }
}
