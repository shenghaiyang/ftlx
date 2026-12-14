use std::collections::HashMap;

use fluent_syntax::ast;
use heck::ToSnakeCase;
use proc_macro2::{Ident, Span, TokenStream};
use quote::quote;

use crate::Error;
use crate::Result;

use super::ident::ftl_to_rust_ident;
use super::method::build_pass_args;
use super::params::Params;
use super::pattern::{PatternCode, generate_pattern_code};
use super::select::generate_select_code;

/// Generate code for an expression (Placeable).
pub(crate) fn generate_expression_code(
    expression: &ast::Expression<&str>,
    messages: &HashMap<&str, &ast::Message<&str>>,
    terms: &HashMap<&str, &ast::Term<&str>>,
    locale: Option<&str>,
) -> Result<(Params, PatternCode)> {
    match expression {
        ast::Expression::Select { selector, variants } => {
            generate_select_code(selector, variants, messages, terms, locale)
        }
        ast::Expression::Inline(expr) => {
            generate_inline_expression_code(expr, messages, terms, locale, true)
        }
    }
}

/// Generate code for an inline expression.
pub(crate) fn generate_inline_expression_code(
    expr: &ast::InlineExpression<&str>,
    messages: &HashMap<&str, &ast::Message<&str>>,
    terms: &HashMap<&str, &ast::Term<&str>>,
    locale: Option<&str>,
    _top_level: bool,
) -> Result<(Params, PatternCode)> {
    match expr {
        ast::InlineExpression::StringLiteral { value } => {
            let value = unescape_string_literal(value);
            Ok((
                Params::default(),
                PatternCode {
                    code: quote! { #value },
                    is_static: false,
                    is_string: false,
                },
            ))
        }
        ast::InlineExpression::NumberLiteral { value } => {
            let number: f64 = value.parse().unwrap_or_default();
            Ok((
                Params::default(),
                PatternCode {
                    code: quote! { #number },
                    is_static: false,
                    is_string: false,
                },
            ))
        }
        ast::InlineExpression::VariableReference { id } => {
            let ident = ftl_to_rust_ident(id.name);
            let mut params = Params::default();
            params.insert(id.name);
            Ok((
                params,
                PatternCode {
                    code: quote! { #ident },
                    is_static: false,
                    is_string: false,
                },
            ))
        }
        ast::InlineExpression::MessageReference { id, attribute } => {
            let msg_id = id.name;
            let msg = messages
                .get(msg_id)
                .ok_or_else(|| Error::MessageNotFound(msg_id.to_string()))?;

            let (pattern, rust_id) = match attribute {
                Some(attr) => {
                    let attr_pattern = msg
                        .attributes
                        .iter()
                        .find(|candidate| candidate.id.name == attr.name)
                        .ok_or_else(|| {
                            Error::AttributeNotFound(msg_id.to_string(), attr.name.to_string())
                        })?;
                    let rust_id = Ident::new(
                        &format!("{}_{}", msg_id.to_snake_case(), attr.name.to_snake_case()),
                        Span::call_site(),
                    );
                    (&attr_pattern.value, rust_id)
                }
                None => {
                    let value = msg
                        .value
                        .as_ref()
                        .ok_or_else(|| Error::NoValue(msg_id.to_string()))?;
                    (value, ftl_to_rust_ident(msg_id))
                }
            };

            let (params, _) = generate_pattern_code(pattern, messages, terms, locale)?;
            let pass_args = build_pass_args(&params);
            Ok((
                params,
                PatternCode {
                    code: quote! { self.#rust_id(#pass_args) },
                    is_static: false,
                    is_string: true,
                },
            ))
        }
        ast::InlineExpression::TermReference {
            id,
            attribute: _,
            arguments,
        } => {
            let term_id = id.name;
            let term = terms
                .get(term_id)
                .ok_or_else(|| Error::TermNotFound(term_id.to_string()))?;

            let (term_params, _) = generate_pattern_code(&term.value, messages, terms, locale)?;
            let call_args = build_term_call_args(term_id, &term_params, arguments)?;
            let rust_id = ftl_to_rust_ident(term_id);

            Ok((
                Params::default(),
                PatternCode {
                    code: quote! { self.#rust_id(#call_args) },
                    is_static: false,
                    is_string: true,
                },
            ))
        }
        ast::InlineExpression::FunctionReference { id, arguments } => {
            let func_name = id.name.to_uppercase();
            match func_name.as_str() {
                "NUMBER" | "DATETIME" => {
                    generate_function_args_code(arguments, messages, terms, locale)
                }
                _ => Err(Error::UnknownFunction(func_name)),
            }
        }
        ast::InlineExpression::Placeable { expression } => {
            generate_expression_code(expression, messages, terms, locale)
        }
    }
}

/// Generate code for function arguments.
pub(crate) fn generate_function_args_code(
    arguments: &ast::CallArguments<&str>,
    messages: &HashMap<&str, &ast::Message<&str>>,
    terms: &HashMap<&str, &ast::Term<&str>>,
    locale: Option<&str>,
) -> Result<(Params, PatternCode)> {
    if let Some(first_arg) = arguments.positional.first() {
        generate_inline_expression_code(first_arg, messages, terms, locale, true)
    } else {
        Ok((
            Params::default(),
            PatternCode {
                code: quote! { String::new() },
                is_static: false,
                is_string: true,
            },
        ))
    }
}

/// Build the argument list of a term call.
///
/// The Fluent grammar restricts term arguments to string and number literals.
/// Named arguments are matched to the term's parameters by name, the remaining ones
/// are filled positionally in the term's parameter order.
fn build_term_call_args(
    term_id: &str,
    term_params: &Params,
    arguments: &Option<ast::CallArguments<&str>>,
) -> Result<TokenStream> {
    if term_params.is_empty() {
        return Ok(TokenStream::new());
    }

    let mut positional: Vec<&ast::InlineExpression<&str>> = Vec::new();
    let mut named: Vec<(&str, &ast::InlineExpression<&str>)> = Vec::new();
    if let Some(arguments) = arguments {
        for argument in &arguments.named {
            named.push((argument.name.name, &argument.value));
        }
        positional.extend(arguments.positional.iter());
    }

    let mut call_args = TokenStream::new();
    for (index, param) in term_params.iter().enumerate() {
        let literal = named
            .iter()
            .find(|(name, _)| name == param)
            .map(|(_, value)| *value)
            .or_else(|| positional.get(index).copied())
            .ok_or_else(|| Error::MissingTermArgument(term_id.to_string(), param.clone()))?;

        let code = literal_to_value_code(term_id, param, literal)?;
        call_args.extend(quote! { #code, });
    }

    Ok(call_args)
}

/// Build the `Value` expression for a term argument literal.
fn literal_to_value_code(
    term_id: &str,
    param: &str,
    literal: &ast::InlineExpression<&str>,
) -> Result<TokenStream> {
    match literal {
        ast::InlineExpression::StringLiteral { value } => {
            let value = unescape_string_literal(value);
            Ok(quote! { (#value).into() })
        }
        ast::InlineExpression::NumberLiteral { value } => {
            let number: f64 = value.parse().unwrap_or_default();
            Ok(quote! { (#number).into() })
        }
        _ => Err(Error::InvalidTermArgument(
            term_id.to_string(),
            param.to_string(),
        )),
    }
}

/// Unescape the escapes allowed in a Fluent string literal.
///
/// Handles `\\`, `\"` and `\uXXXX`; the parser has already validated them.
fn unescape_string_literal(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut chars = raw.chars();

    while let Some(ch) = chars.next() {
        if ch != '\\' {
            out.push(ch);
            continue;
        }

        match chars.next() {
            Some('\\') => out.push('\\'),
            Some('"') => out.push('"'),
            Some('u') => {
                let hex: String = chars.by_ref().take(4).collect();
                match u32::from_str_radix(&hex, 16).ok().and_then(char::from_u32) {
                    Some(decoded) => out.push(decoded),
                    None => {
                        out.push('\\');
                        out.push('u');
                        out.push_str(&hex);
                    }
                }
            }
            Some(other) => {
                out.push('\\');
                out.push(other);
            }
            None => out.push('\\'),
        }
    }

    out
}

/// Get a Rust ident for the selector variable.
pub(crate) fn get_selector_expr_ident(expr: &ast::InlineExpression<&str>) -> Ident {
    match expr {
        ast::InlineExpression::VariableReference { id } => ftl_to_rust_ident(id.name),
        ast::InlineExpression::FunctionReference { id, arguments }
            if id.name.to_uppercase() == "NUMBER" =>
        {
            arguments
                .positional
                .first()
                .map(get_selector_expr_ident)
                .unwrap_or_else(|| Ident::new("_selector", Span::call_site()))
        }
        _ => Ident::new("_selector", Span::call_site()),
    }
}
