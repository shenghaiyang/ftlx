use std::collections::HashMap;

use fluent_syntax::ast;
use heck::ToSnakeCase;
use proc_macro2::{Ident, Span, TokenStream};
use quote::quote;

use crate::Error;
use crate::Result;

use super::ident::ftl_to_rust_ident;
use super::params::Params;
use super::pattern::{build_value_expr, generate_pattern_code};

/// A method of the generated localization trait.
///
/// The template locale is the contract: `params` and `returns_static` are derived
/// from the template pattern once and reused verbatim by every locale impl, so the
/// trait, the impls and the facade cannot drift apart.
pub(crate) struct TraitMethod<'a> {
    pub(crate) name: Ident,
    pub(crate) params: Params,
    pub(crate) returns_static: bool,
    pub(crate) source: MethodSource<'a>,
}

/// The template entry a method was generated from.
pub(crate) enum MethodSource<'a> {
    Term(&'a ast::Term<&'a str>),
    MessageValue {
        message: &'a ast::Message<&'a str>,
        value: &'a ast::Pattern<&'a str>,
    },
    Attribute {
        message: &'a ast::Message<&'a str>,
        attribute: &'a ast::Attribute<&'a str>,
    },
}

impl MethodSource<'_> {
    /// Terms are trait methods but not facade methods.
    pub(crate) fn is_term(&self) -> bool {
        matches!(self, Self::Term(_))
    }

    /// Doc comment of the generated method.
    fn doc(&self) -> String {
        match self {
            Self::Term(term) => format!("Term `-{}`", term.id.name),
            Self::MessageValue { message, .. } => format!("Message `{}`", message.id.name),
            Self::Attribute { message, attribute } => {
                format!("Attribute `{}.{}`", message.id.name, attribute.id.name)
            }
        }
    }

    /// FTL name used in diagnostics, e.g. `hello`, `input.title`, `-brand`.
    fn target(&self) -> String {
        match self {
            Self::Term(term) => format!("-{}", term.id.name),
            Self::MessageValue { message, .. } => message.id.name.to_string(),
            Self::Attribute { message, attribute } => {
                format!("{}.{}", message.id.name, attribute.id.name)
            }
        }
    }
}

/// Collect the trait methods of a resource.
///
/// Terms come first since messages may reference them.
pub(crate) fn collect_methods<'a>(
    resource: &'a ast::Resource<&'a str>,
    messages: &HashMap<&'a str, &'a ast::Message<&'a str>>,
    terms: &HashMap<&'a str, &'a ast::Term<&'a str>>,
) -> Result<Vec<TraitMethod<'a>>> {
    let mut methods = Vec::new();

    for entry in &resource.body {
        if let ast::Entry::Term(term) = entry {
            methods.push(term_method(term, messages, terms)?);
        }
    }

    for entry in &resource.body {
        let ast::Entry::Message(message) = entry else {
            continue;
        };

        if let Some(value) = &message.value {
            let (params, code) = generate_pattern_code(value, messages, terms, None)?;
            methods.push(TraitMethod {
                name: ftl_to_rust_ident(message.id.name),
                params,
                returns_static: code.is_static,
                source: MethodSource::MessageValue { message, value },
            });
        }

        for attribute in &message.attributes {
            let (params, code) = generate_pattern_code(&attribute.value, messages, terms, None)?;
            methods.push(TraitMethod {
                name: attribute_ident(message.id.name, attribute.id.name),
                params,
                returns_static: code.is_static,
                source: MethodSource::Attribute { message, attribute },
            });
        }
    }

    Ok(methods)
}

/// Build the trait method of a term.
fn term_method<'a>(
    term: &'a ast::Term<&'a str>,
    messages: &HashMap<&'a str, &'a ast::Message<&'a str>>,
    terms: &HashMap<&'a str, &'a ast::Term<&'a str>>,
) -> Result<TraitMethod<'a>> {
    let (params, code) = generate_pattern_code(&term.value, messages, terms, None)?;
    Ok(TraitMethod {
        name: ftl_to_rust_ident(term.id.name),
        params,
        returns_static: code.is_static,
        source: MethodSource::Term(term),
    })
}

/// Build a trait method signature (no body, `Value` params).
pub(crate) fn build_trait_method_signature(method: &TraitMethod) -> TokenStream {
    let name = &method.name;
    let param_list = build_ftlx_value_params(&method.params);
    let return_type = return_type(method.returns_static);
    quote! {
        fn #name(&self #param_list) -> #return_type;
    }
}

/// Build a facade delegation method (delegates to `self.inner`) with
/// `impl Into<Value>` parameter types.
pub(crate) fn build_facade_method(method: &TraitMethod) -> TokenStream {
    let name = &method.name;
    let param_list = build_impl_into_params(&method.params);
    let conversions = build_param_conversions(&method.params);
    let return_type = return_type(method.returns_static);
    let pass_args = build_pass_args(&method.params);

    quote! {
        pub fn #name(&self #param_list) -> #return_type {
            #(#conversions)*
            self.inner.#name(#pass_args)
        }
    }
}

/// Generate the impl method of a trait method for one locale.
///
/// The locale's own pattern is used where available; a missing message, value or
/// attribute falls back to the template's. The signature always comes from the
/// template, so translations may drop variables but never change the API.
pub(crate) fn generate_impl_method(
    method: &TraitMethod<'_>,
    locale_id: &str,
    locale_messages: &HashMap<&str, &ast::Message<&str>>,
    locale_terms: &HashMap<&str, &ast::Term<&str>>,
    template_messages: &HashMap<&str, &ast::Message<&str>>,
    template_terms: &HashMap<&str, &ast::Term<&str>>,
) -> Result<TokenStream> {
    match &method.source {
        MethodSource::Term(term) => match locale_terms.get(term.id.name) {
            Some(locale_term) => build_impl_method(
                method,
                &locale_term.value,
                locale_messages,
                locale_terms,
                locale_id,
            ),
            None => build_impl_method(
                method,
                &term.value,
                template_messages,
                template_terms,
                locale_id,
            ),
        },
        MethodSource::MessageValue { message, value } => {
            let locale_value = locale_messages
                .get(message.id.name)
                .and_then(|message| message.value.as_ref());
            match locale_value {
                Some(locale_value) => build_impl_method(
                    method,
                    locale_value,
                    locale_messages,
                    locale_terms,
                    locale_id,
                ),
                None => {
                    build_impl_method(method, value, template_messages, template_terms, locale_id)
                }
            }
        }
        MethodSource::Attribute { message, attribute } => {
            let locale_attribute = locale_messages.get(message.id.name).and_then(|message| {
                message
                    .attributes
                    .iter()
                    .find(|candidate| candidate.id.name == attribute.id.name)
            });
            match locale_attribute {
                Some(locale_attribute) => build_impl_method(
                    method,
                    &locale_attribute.value,
                    locale_messages,
                    locale_terms,
                    locale_id,
                ),
                None => build_impl_method(
                    method,
                    &attribute.value,
                    template_messages,
                    template_terms,
                    locale_id,
                ),
            }
        }
    }
}

/// Build an impl method body from the pattern that provides the translation.
fn build_impl_method<'p>(
    method: &TraitMethod<'_>,
    pattern: &'p ast::Pattern<&'p str>,
    messages: &HashMap<&'p str, &'p ast::Message<&'p str>>,
    terms: &HashMap<&'p str, &'p ast::Term<&'p str>>,
    locale_id: &str,
) -> Result<TokenStream> {
    let (params, code) = generate_pattern_code(pattern, messages, terms, Some(locale_id))?;

    for param in params.iter() {
        if !method.params.contains(param) {
            return Err(Error::UnknownVariable {
                locale: locale_id.to_string(),
                target: method.source.target(),
                variable: param.clone(),
            });
        }
    }

    if method.returns_static && !code.is_static {
        return Err(Error::DynamicTranslation {
            locale: locale_id.to_string(),
            target: method.source.target(),
        });
    }

    let name = &method.name;
    let param_list = build_impl_params(&method.params, &params);
    let return_type = return_type(method.returns_static);
    let doc = method.source.doc();
    let body = if method.returns_static {
        let code = &code.code;
        quote! { #code }
    } else {
        build_value_expr(&code)
    };

    Ok(quote! {
        #[doc = #doc]
        fn #name(&self #param_list) -> #return_type {
            #body
        }
    })
}

/// Return type shared by the trait, the impls and the facade.
fn return_type(returns_static: bool) -> TokenStream {
    if returns_static {
        quote! { &'static str }
    } else {
        quote! { String }
    }
}

/// Build parameter list with `Value` types: `, param1: Value, param2: Value`
fn build_ftlx_value_params(params: &Params) -> TokenStream {
    let params: Vec<TokenStream> = params
        .iter()
        .map(|p| {
            let ident = ftl_to_rust_ident(p);
            quote! { #ident: Value }
        })
        .collect();
    quote! { #(, #params)* }
}

/// Build the impl parameter list from the template params.
///
/// Params the locale does not reference are prefixed with `_` to stay warning free
/// without changing the signature.
fn build_impl_params(template: &Params, used: &Params) -> TokenStream {
    let params: Vec<TokenStream> = template
        .iter()
        .map(|name| {
            let ident = if used.contains(name) {
                ftl_to_rust_ident(name)
            } else {
                Ident::new(&format!("_{}", name.to_snake_case()), Span::call_site())
            };
            quote! { #ident: Value }
        })
        .collect();
    quote! { #(, #params)* }
}

/// Build parameter list with `impl Into<Value>` types: `, param1: impl Into<Value>`
fn build_impl_into_params(params: &Params) -> TokenStream {
    let params: Vec<TokenStream> = params
        .iter()
        .map(|p| {
            let ident = ftl_to_rust_ident(p);
            quote! { #ident: impl Into<Value> }
        })
        .collect();
    quote! { #(, #params)* }
}

/// Build `let x = x.into();` conversions for each parameter.
fn build_param_conversions(params: &Params) -> Vec<TokenStream> {
    params
        .iter()
        .map(|p| {
            let ident = ftl_to_rust_ident(p);
            quote! { let #ident = #ident.into(); }
        })
        .collect()
}

/// Build argument-passing expressions: `param1, param2`
pub(crate) fn build_pass_args(params: &Params) -> TokenStream {
    let idents: Vec<Ident> = params.iter().map(|p| ftl_to_rust_ident(p)).collect();
    quote! { #(#idents),* }
}

/// Build the method name of a message attribute: `input` + `placeholder` → `input_placeholder`.
pub(crate) fn attribute_ident(message_id: &str, attribute_id: &str) -> Ident {
    Ident::new(
        &format!(
            "{}_{}",
            message_id.to_snake_case(),
            attribute_id.to_snake_case()
        ),
        Span::call_site(),
    )
}
