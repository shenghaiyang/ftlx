use std::collections::{HashMap, HashSet};

use fluent_syntax::ast;

use crate::Error;
use crate::Result;

/// Validate a parsed FTL resource before code generation.
///
/// Rejects everything that would otherwise produce invalid Rust code or send the
/// generator into infinite recursion: duplicate ids or attributes, duplicate variant
/// keys, and cyclic message/term references.
pub(crate) fn validate_resource(resource: &ast::Resource<&str>) -> Result<()> {
    let mut messages = HashSet::new();
    let mut terms = HashSet::new();
    let mut nodes: HashMap<String, &ast::Pattern<&str>> = HashMap::new();
    let mut dependencies: HashMap<String, Vec<String>> = HashMap::new();
    let mut order: Vec<String> = Vec::new();

    for entry in &resource.body {
        match entry {
            ast::Entry::Message(message) => {
                if !messages.insert(message.id.name) {
                    return Err(Error::DuplicateMessage(message.id.name.to_string()));
                }

                let mut attributes = HashSet::new();
                for attribute in &message.attributes {
                    if !attributes.insert(attribute.id.name) {
                        return Err(Error::DuplicateAttribute(
                            message.id.name.to_string(),
                            attribute.id.name.to_string(),
                        ));
                    }
                }

                if let Some(value) = &message.value {
                    let key = message.id.name.to_string();
                    dependencies.insert(key.clone(), collect_references(value)?);
                    order.push(key.clone());
                    nodes.insert(key, value);
                }

                for attribute in &message.attributes {
                    let key = format!("{}.{}", message.id.name, attribute.id.name);
                    dependencies.insert(key.clone(), collect_references(&attribute.value)?);
                    order.push(key.clone());
                    nodes.insert(key, &attribute.value);
                }
            }
            ast::Entry::Term(term) => {
                if !terms.insert(term.id.name) {
                    return Err(Error::DuplicateTerm(term.id.name.to_string()));
                }

                let key = format!("-{}", term.id.name);
                dependencies.insert(key.clone(), collect_references(&term.value)?);
                order.push(key.clone());
                nodes.insert(key, &term.value);
            }
            _ => {}
        }
    }

    let mut state: HashMap<&str, Visit> = HashMap::new();
    let mut path: Vec<String> = Vec::new();
    for key in &order {
        visit(key, &dependencies, &mut state, &mut path)?;
    }

    Ok(())
}

#[derive(Clone, Copy, PartialEq)]
enum Visit {
    InProgress,
    Done,
}

/// Depth-first search that reports the first reference cycle it finds.
fn visit<'a>(
    node: &'a str,
    dependencies: &'a HashMap<String, Vec<String>>,
    state: &mut HashMap<&'a str, Visit>,
    path: &mut Vec<String>,
) -> Result<()> {
    match state.get(node) {
        Some(Visit::Done) => return Ok(()),
        Some(Visit::InProgress) => {
            let start = path.iter().position(|item| item == node).unwrap_or(0);
            let mut cycle = path[start..].to_vec();
            cycle.push(node.to_string());
            return Err(Error::CyclicReference(cycle.join(" -> ")));
        }
        None => {}
    }

    state.insert(node, Visit::InProgress);
    path.push(node.to_string());

    for dependency in dependencies.get(node).into_iter().flatten() {
        if !dependencies.contains_key(dependency) {
            continue;
        }
        visit(dependency, dependencies, state, path)?;
    }

    path.pop();
    state.insert(node, Visit::Done);
    Ok(())
}

/// Collect the message and term ids referenced by a pattern.
fn collect_references(pattern: &ast::Pattern<&str>) -> Result<Vec<String>> {
    let mut references = Vec::new();
    walk_pattern(pattern, &mut references)?;
    Ok(references)
}

fn walk_pattern(pattern: &ast::Pattern<&str>, references: &mut Vec<String>) -> Result<()> {
    for element in &pattern.elements {
        if let ast::PatternElement::Placeable { expression } = element {
            walk_expression(expression, references)?;
        }
    }
    Ok(())
}

fn walk_expression(expression: &ast::Expression<&str>, references: &mut Vec<String>) -> Result<()> {
    match expression {
        ast::Expression::Select { selector, variants } => {
            walk_inline_expression(selector, references)?;

            let mut keys: HashSet<String> = HashSet::new();
            for variant in variants {
                let key = match &variant.key {
                    ast::VariantKey::Identifier { name } => (*name).to_string(),
                    ast::VariantKey::NumberLiteral { value } => format!("#{value}"),
                };
                if !keys.insert(key.clone()) {
                    return Err(Error::DuplicateVariant(key));
                }
                walk_pattern(&variant.value, references)?;
            }
        }
        ast::Expression::Inline(inline) => walk_inline_expression(inline, references)?,
    }
    Ok(())
}

fn walk_inline_expression(
    expression: &ast::InlineExpression<&str>,
    references: &mut Vec<String>,
) -> Result<()> {
    match expression {
        ast::InlineExpression::MessageReference { id, attribute } => {
            let key = match attribute {
                Some(attribute) => format!("{}.{}", id.name, attribute.name),
                None => id.name.to_string(),
            };
            references.push(key);
        }
        ast::InlineExpression::TermReference { id, .. } => {
            references.push(format!("-{}", id.name));
        }
        ast::InlineExpression::FunctionReference { arguments, .. } => {
            for argument in &arguments.named {
                walk_inline_expression(&argument.value, references)?;
            }
            for argument in &arguments.positional {
                walk_inline_expression(argument, references)?;
            }
        }
        ast::InlineExpression::Placeable { expression } => {
            walk_expression(expression, references)?;
        }
        _ => {}
    }
    Ok(())
}
