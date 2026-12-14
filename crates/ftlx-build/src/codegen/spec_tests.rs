use super::generate;

use crate::{Error, Result};

/// Generate a single-locale module named `AppLocalizations` from an FTL snippet.
fn generate_one(template: &str) -> Result<String> {
    generate_with_result(template, &[])
}

/// Generate with the template written for `en` plus extra locales.
fn generate_with_result(template: &str, locales: &[(&str, &str)]) -> Result<String> {
    let mut all_locales = vec![("en".to_string(), template.to_string())];
    all_locales.extend(
        locales
            .iter()
            .map(|(id, source)| (id.to_string(), source.to_string())),
    );
    generate(template, &all_locales, "AppLocalizations", "en")
}

fn generate_ok(template: &str) -> String {
    generate_one(template).expect("generation failed")
}

fn generate_with(template: &str, locales: &[(&str, &str)]) -> String {
    generate_with_result(template, locales).expect("generation failed")
}

fn generate_with_err(template: &str, locales: &[(&str, &str)]) -> Error {
    generate_with_result(template, locales).expect_err("expected a generation error")
}

#[test]
fn simple_text_message() {
    let output = generate_ok("a = plain text\n");
    assert!(output.contains("fn a(&self) -> &'static str"));
    assert!(output.contains("\"plain text\""));
    assert!(!output.contains("use ftlx::Value"));
}

#[test]
fn multiline_indent_and_blank_lines() {
    let output = generate_ok("a = First line\n    Second line\n\n    Third line\n");
    assert!(output.contains(r#""First line\nSecond line\n\nThird line""#));
}

#[test]
fn unicode_text_is_preserved() {
    let output = generate_ok("a = 你好 { $x } 🎉\n");
    assert!(output.contains("你好"));
    assert!(output.contains("🎉"));
}

#[test]
fn backslash_is_literal_in_text() {
    // Fluent text elements have no escapes: two backslashes stay two backslashes.
    let output = generate_ok("a = x \\\\ y\n");
    assert!(output.contains(r#""x \\\\ y""#));
}

#[test]
fn braces_via_string_literal_placeable() {
    let output = generate_ok("a = x { \"{\" } y\n");
    assert!(output.contains(r#"format!("x {} y", ("{"))"#));
}

#[test]
fn string_literal_escapes_are_unescaped() {
    let output = generate_ok("a = { \"q\\\"x\\\" back\\\\slash \\u0041\" }\n");
    assert!(output.contains(r#""q\"x\" back\\slash A""#));
}

#[test]
fn number_literal_placeable() {
    let output = generate_ok("a = { 3.14 }\nb = pi is { 3.14 }\n");
    assert!(output.contains("(3.14f64).to_string()"));
    assert!(output.contains(r#"format!("pi is {}", (3.14f64))"#));
}

#[test]
fn single_variable_placeable() {
    let output = generate_ok("a = { $var }\n");
    // Must be a String expression, not a bare Value
    assert!(output.contains("fn a(&self, var: Value) -> String"));
    assert!(output.contains("(var).to_string()"));
}

#[test]
fn function_placeable_is_stringified() {
    let output = generate_ok("a = { NUMBER($n) }\nb = { DATETIME($d, month: \"long\") }\n");
    assert!(output.contains("(n).to_string()"));
    assert!(output.contains("(d).to_string()"));
}

#[test]
fn message_reference() {
    let output = generate_ok("b = B\na = { b }!\n");
    assert!(output.contains("fn a(&self) -> String"));
    assert!(output.contains(r#"format!("{}!", (self.b()))"#));
}

#[test]
fn message_attribute_reference_uses_attribute_params() {
    let template =
        "greeting = Hi { $name }\n    .short = Hi { $nick }\nother = { greeting.short }\n";
    let output = generate_ok(template);
    assert!(output.contains("fn other(&self, nick: Value) -> String"));
    assert!(output.contains("self.greeting_short(nick)"));
    // The message value's parameter must not leak into the attribute reference
    assert!(!output.contains("fn other(&self, name: Value)"));
}

#[test]
fn undefined_message_reference_is_rejected() {
    let error = generate_one("a = { nope }\n").unwrap_err();
    assert!(
        error.to_string().contains("Message `nope` not found"),
        "{error}"
    );
}

#[test]
fn undefined_attribute_reference_is_rejected() {
    let error = generate_one("a = text\nb = { a.nope }\n").unwrap_err();
    assert!(
        error.to_string().contains("Attribute `a.nope` not found"),
        "{error}"
    );
}

#[test]
fn attribute_only_message_cannot_be_referenced_as_value() {
    let error = generate_one("only =\n    .attr = A\nb = { only }\n").unwrap_err();
    assert!(error.to_string().contains("has no value"), "{error}");
}

#[test]
fn duplicate_message_id_is_rejected() {
    let error = generate_one("a = one\na = two\n").unwrap_err();
    assert!(
        error.to_string().contains("Duplicate message `a`"),
        "{error}"
    );
}

#[test]
fn duplicate_term_id_is_rejected() {
    let error = generate_one("-t = one\n-t = two\n").unwrap_err();
    assert!(error.to_string().contains("Duplicate term `-t`"), "{error}");
}

#[test]
fn term_call_positional_arguments() {
    let output = generate_ok("-t = { $a }-{ $b }\nm = { -t(\"one\", \"two\") }\n");
    assert!(output.contains(r#"self.t(("one").into(), ("two").into())"#));
}

#[test]
fn term_call_named_arguments() {
    let template = "-brand = { $case ->\n   [gen] Brand\n  *[other] BrandX\n}\nm = { -brand(case: \"gen\") }\n";
    let output = generate_ok(template);
    assert!(output.contains(r#"self.brand(("gen").into())"#));
}

#[test]
fn term_call_missing_argument_is_rejected() {
    let error = generate_one("-t = { $a }-{ $b }\nm = { -t(\"one\") }\n").unwrap_err();
    assert!(
        error.to_string().contains("requires an argument"),
        "{error}"
    );
}

#[test]
fn plural_select_cardinal() {
    let template = "m = { $count ->\n   [one] one\n  *[other] other\n}\n";
    let output = generate_ok(template);
    assert!(output.contains(r#"ftlx::plural_category("en", _n)"#));
    assert!(output.contains(r#""one" =>"#));
}

#[test]
fn plural_select_ordinal() {
    let template = "m = { NUMBER($pos, type: \"ordinal\") ->\n   [one] {$pos}st\n   [two] {$pos}nd\n  *[other] {$pos}th\n}\n";
    let output = generate_ok(template);
    assert!(output.contains(r#"ftlx::ordinal_category("en", _n)"#));
    assert!(!output.contains("ftlx::plural_category"));
}

#[test]
fn exact_number_keys() {
    let template = "m = { $n ->\n   [0] zero\n   [1.5] one and a half\n  *[other] many\n}\n";
    let output = generate_ok(template);
    assert!(output.contains("match _n"));
    assert!(output.contains("ftlx::Number::I8(v)"));
    assert!(output.contains("ftlx::Number::F64(v)"));
    assert!(output.contains("if *v == 0"));
    assert!(output.contains("if *v == 1.5"));
}

#[test]
fn exact_number_keys_match_each_number_variant() {
    let template = "m = { $n ->\n   [1] one\n  *[other] many\n}\n";
    let output = generate_ok(template);
    let variant_names = [
        "I8", "I16", "I32", "I64", "I128", "Isize", "U8", "U16", "U32", "U64", "U128", "Usize",
        "F32", "F64",
    ];
    for name in variant_names {
        assert!(
            output.contains(&format!("ftlx::Number::{name}(v)")),
            "missing variant {name}"
        );
    }
}

#[test]
fn exact_number_keys_out_of_range_skip_narrow_variants() {
    let template = "m = { $n ->\n   [1000] big\n  *[other] other\n}\n";
    let output = generate_ok(template);
    let i8_arm = output
        .split("ftlx::Number::I8(v) => {")
        .nth(1)
        .expect("I8 arm")
        .split('}')
        .next()
        .expect("I8 arm body");
    assert!(!i8_arm.contains("if *v == 1000"), "I8 must skip 1000");
}

#[test]
fn exact_fractional_key_skips_integer_variants() {
    let template = "m = { $n ->\n   [1.5] half\n  *[other] other\n}\n";
    let output = generate_ok(template);
    let i8_arm = output
        .split("ftlx::Number::I8(v) => {")
        .nth(1)
        .expect("I8 arm")
        .split('}')
        .next()
        .expect("I8 arm body");
    assert!(!i8_arm.contains("if *v"), "integer variants must skip 1.5");
    let f64_arm = output
        .split("ftlx::Number::F64(v) => {")
        .nth(1)
        .expect("F64 arm")
        .split('}')
        .next()
        .expect("F64 arm body");
    assert!(f64_arm.contains("if *v == 1.5"));
}

#[test]
fn nested_select_does_not_shadow_parameters() {
    let template = "n = { $g ->\n   [male] { $n ->\n       [one] he has one\n      *[other] he has many\n  }\n  *[other] they have { $n }\n}\n";
    let output = generate_ok(template);
    assert!(output.contains("fn n(&self, g: Value, n: Value) -> String"));
    assert!(output.contains("Value::Number(_n)"));
    // The old generator shadowed the `n` parameter with `let n = *n`
    assert!(!output.contains("let n = *n"));
}

#[test]
fn string_select() {
    let template = "m = { $state ->\n   [online] on\n   [offline] off\n  *[unknown] unknown\n}\n";
    let output = generate_ok(template);
    assert!(output.contains(r#"if s == "online""#));
    assert!(output.contains(r#"if s == "offline""#));
    assert!(!output.contains("ftlx::plural_category"));
}

#[test]
fn select_with_only_default_variant() {
    let output = generate_ok("m = { $n ->\n  *[other] always\n}\n");
    assert!(!output.contains("ftlx::plural_category"));
    assert!(!output.contains("match &n"));
    assert!(output.contains("(\"always\").to_string()"));
}

#[test]
fn cldr_keys_do_not_match_string_selectors() {
    // Documented deviation: variant keys that look like CLDR categories are only
    // matched against numbers, a string selector falls back to the default variant.
    let output = generate_ok("m = { $s ->\n   [one] ONE\n  *[other] OTHER\n}\n");
    assert!(!output.contains(r#"s == "one""#));
    assert!(output.contains(r#""one" =>"#));
}

#[test]
fn keyword_idents_are_raw() {
    let output = generate_ok("type = T\nmatch = M\n");
    assert!(output.contains("fn r#type(&self)"));
    assert!(output.contains("fn r#match(&self)"));
}

#[test]
fn comments_are_ignored() {
    let output =
        generate_ok("### Resource comment\n## Group comment\n# Standalone comment\na = value\n");
    assert!(output.contains(
        r#"fn a(&self) -> &'static str {
        "value"
    }"#
    ));
}

#[test]
fn duplicate_variant_key_is_rejected() {
    let error = generate_one("m = { $n ->\n   [one] a\n   [one] b\n  *[other] c\n}\n").unwrap_err();
    assert!(error.to_string().contains("Duplicate variant"), "{error}");
}

#[test]
fn duplicate_number_variant_key_is_rejected() {
    let error = generate_one("m = { $n ->\n   [1] a\n   [1] b\n  *[other] c\n}\n").unwrap_err();
    assert!(error.to_string().contains("Duplicate variant"), "{error}");
}

#[test]
fn duplicate_attribute_is_rejected() {
    let error = generate_one("a = v\n    .x = 1\n    .x = 2\n").unwrap_err();
    assert!(
        error.to_string().contains("Duplicate attribute `a.x`"),
        "{error}"
    );
}

#[test]
fn self_reference_cycle_is_rejected() {
    let error = generate_one("a = { a }\n").unwrap_err();
    assert!(error.to_string().contains("Cyclic reference"), "{error}");
}

#[test]
fn mutual_reference_cycle_is_rejected() {
    let error = generate_one("a = { b }\nb = { a }\n").unwrap_err();
    assert!(
        error.to_string().contains("Cyclic reference: a -> b -> a"),
        "{error}"
    );
}

#[test]
fn term_cycle_is_rejected() {
    let error = generate_one("-a = { -b }\n-b = { -a }\nm = { -a }\n").unwrap_err();
    assert!(error.to_string().contains("Cyclic reference"), "{error}");
}

#[test]
fn acyclic_references_are_allowed() {
    let output = generate_ok("-t = T\nb = { -t } B\na = { b } A\n");
    assert!(output.contains("fn a(&self) -> String"));
    assert!(output.contains("fn b(&self) -> String"));
}

#[test]
fn cldr_zero_category_arm() {
    let template = "m = { $n ->\n   [zero] none\n  *[other] some\n}\n";
    let output = generate_ok(template);
    assert!(output.contains(r#""zero" =>"#));
}

#[test]
fn message_with_value_and_attributes() {
    let template = "a = { $x }\n    .y = { $z }\nb = { a.y }\n";
    let output = generate_ok(template);
    assert!(output.contains("fn a(&self, x: Value) -> String"));
    assert!(output.contains("fn a_y(&self, z: Value) -> String"));
    assert!(output.contains("fn b(&self, z: Value) -> String"));
}

#[test]
fn translation_dropping_a_variable_keeps_the_template_signature() {
    let template = "hello = Hello, { $name }!\n";
    let zh = "hello = 你好！\n";
    let output = generate_with(template, &[("zh-CN", zh)]);
    assert!(output.contains("fn hello(&self, name: Value) -> String;"));
    // The unused parameter is underscored, the body is still a `String`
    assert!(output.contains("fn hello(&self, _name: Value) -> String {"));
    assert!(output.contains(r#"("你好！").to_string()"#));
}

#[test]
fn translation_using_an_undeclared_variable_is_rejected() {
    let error = generate_with_err(
        "hello = Hello!\n",
        &[("zh-CN", "hello = 你好，{ $name }！\n")],
    );
    assert!(
        error
            .to_string()
            .contains("`zh-CN` defines `hello` with `$name`"),
        "{error}"
    );
}

#[test]
fn translation_requiring_formatting_of_a_static_template_is_rejected() {
    let error = generate_with_err("hello = Hello!\n", &[("zh-CN", "hello = { 1 }\n")]);
    assert!(
        error.to_string().contains(
            "`zh-CN` defines `hello` with runtime formatting, but the template message is static"
        ),
        "{error}"
    );
}

#[test]
fn translation_without_value_falls_back_to_the_template_value() {
    let template = "greeting = Hi { $name }\n    .title = Name\n";
    let zh = "greeting =\n    .title = 标题\n";
    let output = generate_with(template, &[("zh-CN", zh)]);
    assert!(output.contains("fn greeting(&self, name: Value) -> String;"));
    assert!(output.contains("fn greeting_title(&self) -> &'static str"));
    // zh-CN translates the attribute but not the value
    assert!(output.contains(r#"format!("Hi {}", (name))"#));
    assert!(output.contains(r#""标题""#));
}

#[test]
fn translation_missing_an_attribute_falls_back_per_attribute() {
    let template = "input = Name\n    .placeholder = Enter your name\n    .title = Name Input\n";
    let zh = "input = 名字\n";
    let output = generate_with(template, &[("zh-CN", zh)]);
    assert!(output.contains(r#""名字""#));
    assert!(output.contains(r#""Enter your name""#));
    assert!(output.contains(r#""Name Input""#));
}

#[test]
fn term_translation_without_variables_keeps_the_template_signature() {
    let template = "-count = { $n } items\nm = { -count(3) }\n";
    let zh = "-count = 项目\nm = 项目\n";
    let output = generate_with(template, &[("zh-CN", zh)]);
    assert!(output.contains("fn count(&self, n: Value) -> String;"));
    assert!(output.contains("fn count(&self, _n: Value) -> String"));
}
