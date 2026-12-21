//! Vitest's test tags, read from the config: `test.tags` (the tag definitions),
//! `test.tagsFilter` and `test.strictTags`. The config is parsed (oxc), not evaluated: the
//! values must be written as literals, and a `tags` or `tagsFilter` that is not is an error,
//! never silently ignored.

use oxc_allocator::Allocator;
use oxc_ast::ast::UnaryOperator;
use oxc_ast::ast::{Expression, ObjectProperty, ObjectPropertyKind};
use oxc_ast_visit::{walk, Visit};
use oxc_parser::Parser;
use oxc_span::{GetSpan, SourceType};
use std::path::Path;

/// The keys of a tag definition: Vitest's `TestTagDefinition` (every test option but `tags` and
/// `shuffle`, plus `name`, `description` and `priority`). The runtime applies each of them to
/// the tests that carry the tag; no other key is accepted.
const TEXT_KEYS: [&str; 2] = ["name", "description"];
const NUMBER_KEYS: [&str; 4] = ["priority", "timeout", "retry", "repeats"];
const FLAG_KEYS: [&str; 5] = ["concurrent", "skip", "only", "todo", "fails"];

const FILTER_NOT_ARRAY: &str =
    "test.tagsFilter must be an array of expression strings (a plain string is an error in Vitest)";

/// What the config says about tags.
#[derive(Debug, Default, PartialEq)]
pub struct TagsConfig {
    /// `test.tags` as a JSON array, when the config has it.
    pub definitions: Option<String>,
    /// `test.tagsFilter`: the expressions.
    pub filter: Vec<String>,
    /// `test.strictTags: false`.
    pub strict_off: bool,
}

/// The first `tags`, `tagsFilter` and `strictTags` properties of the config, as they are met.
struct Finder<'s> {
    source: &'s str,
    config: TagsConfig,
    error: Option<String>,
    seen: [bool; 3],
}

impl Finder<'_> {
    /// Keep the first error; `set` stores a value that was read.
    fn take<T>(&mut self, read: Result<T, String>, set: impl FnOnce(&mut TagsConfig, T)) {
        match read {
            Ok(value) => set(&mut self.config, value),
            Err(error) => {
                self.error.get_or_insert(error);
            }
        }
    }

    /// Mark property `index` (0 tags, 1 tagsFilter, 2 strictTags) as met; false when it was.
    fn first(&mut self, index: usize) -> bool {
        !std::mem::replace(&mut self.seen[index], true)
    }
}

impl<'a> Visit<'a> for Finder<'_> {
    fn visit_object_property(&mut self, it: &ObjectProperty<'a>) {
        let name = it.key.static_name();
        match name.as_deref() {
            Some("tags") if self.first(0) => {
                self.take(definitions(it, self.source), |c, defs| {
                    c.definitions = Some(defs)
                });
            }
            Some("tagsFilter") if self.first(1) => {
                self.take(filter(&it.value), |c, filter| c.filter = filter);
            }
            Some("strictTags") if self.first(2) => {
                self.config.strict_off = is_false(&it.value);
            }
            _ => walk::walk_object_property(self, it),
        }
    }
}

/// Read the tag settings of the config `text` (the file at `path`).
pub fn read(text: &str, path: &Path) -> Result<TagsConfig, String> {
    let allocator = Allocator::default();
    let source_type = SourceType::from_path(path).unwrap_or_default();
    let parsed = Parser::new(&allocator, text, source_type).parse();
    if let Some(error) = parsed.errors.first() {
        let mentions_tags = ["tags", "tagsFilter", "strictTags"]
            .iter()
            .any(|key| text.contains(key));
        let message = format!("could not parse the config to read its tags: {error}");
        return if mentions_tags {
            Err(message)
        } else {
            Ok(TagsConfig::default())
        };
    }
    let mut finder = Finder {
        source: text,
        config: TagsConfig::default(),
        error: None,
        seen: [false; 3],
    };
    finder.visit_program(&parsed.program);
    match finder.error {
        Some(error) => Err(error),
        None => Ok(finder.config),
    }
}

/// Whether `expr` is the literal `false`.
fn is_false(expr: &Expression) -> bool {
    matches!(expr.get_inner_expression(), Expression::BooleanLiteral(b) if !b.value)
}

/// The value of a string literal, or of a template literal without substitutions.
fn string_value(expr: &Expression) -> Option<String> {
    match expr.get_inner_expression() {
        Expression::StringLiteral(s) => Some(s.value.to_string()),
        Expression::TemplateLiteral(t) if t.expressions.is_empty() => t
            .quasis
            .first()?
            .value
            .cooked
            .as_ref()
            .map(|c| c.to_string()),
        _ => None,
    }
}

/// A literal of the config as JSON: strings (templates without substitutions too), numbers,
/// `Infinity` (the string "Infinity": JSON has none), booleans, `null`, and arrays and objects of
/// those.
fn literal_json(expr: &Expression) -> Option<serde_json::Value> {
    match expr.get_inner_expression() {
        Expression::ArrayExpression(list) => list
            .elements
            .iter()
            .map(|element| element.as_expression().and_then(literal_json))
            .collect::<Option<Vec<_>>>()
            .map(Into::into),
        Expression::ObjectExpression(object) => object_json(object),
        other => scalar_json(other),
    }
}

/// An object literal as JSON, when every property is a plain `key: literal`.
fn object_json(object: &oxc_ast::ast::ObjectExpression) -> Option<serde_json::Value> {
    let mut map = serde_json::Map::new();
    for property in &object.properties {
        let ObjectPropertyKind::ObjectProperty(p) = property else {
            return None;
        };
        if p.shorthand || p.method {
            return None;
        }
        map.insert(p.key.static_name()?.to_string(), literal_json(&p.value)?);
    }
    Some(map.into())
}

/// A string, number, boolean or `null` literal as JSON.
fn scalar_json(expr: &Expression) -> Option<serde_json::Value> {
    match expr {
        Expression::BooleanLiteral(b) => Some(b.value.into()),
        Expression::NullLiteral(_) => Some(serde_json::Value::Null),
        other => string_value(other)
            .map(Into::into)
            .or_else(|| number_json(other)),
    }
}

/// A numeric literal (`30000`, `600_000`, `-1`) or `Infinity`.
fn number_json(expr: &Expression) -> Option<serde_json::Value> {
    match expr {
        Expression::NumericLiteral(n) => serde_json::Number::from_f64(n.value).map(Into::into),
        Expression::Identifier(id) if id.name == "Infinity" => Some("Infinity".into()),
        Expression::UnaryExpression(u) if u.operator == UnaryOperator::UnaryNegation => {
            negated(&number_json(u.argument.get_inner_expression())?)
        }
        _ => None,
    }
}

/// `-n` of a JSON number.
fn negated(number: &serde_json::Value) -> Option<serde_json::Value> {
    serde_json::Number::from_f64(-number.as_f64()?).map(Into::into)
}

/// What the option `key` of a tag definition must be, as words; `None` for a key that is not one.
fn expected(key: &str) -> Option<&'static str> {
    match key {
        _ if TEXT_KEYS.contains(&key) => Some("a string"),
        _ if NUMBER_KEYS.contains(&key) => Some("a number"),
        _ if FLAG_KEYS.contains(&key) => Some("true or false"),
        "meta" => Some("an object"),
        _ => None,
    }
}

/// Whether `value` is what option `key` takes (`expected` says in words).
fn fits(key: &str, value: &serde_json::Value) -> bool {
    match key {
        _ if TEXT_KEYS.contains(&key) => value.is_string(),
        "meta" => value.is_object(),
        "retry" => value.is_number(),
        _ if NUMBER_KEYS.contains(&key) => value.is_number() || value == "Infinity",
        _ => value.is_boolean(),
    }
}

/// Whether option `key` of tag `tag` is one Vitest takes in a tag definition, with a fitting value.
fn check_option(tag: &str, key: &str, value: &serde_json::Value) -> Result<(), String> {
    let Some(want) = expected(key) else {
        return Err(format!("test.tags: tag `{tag}` option `{key}` is not an option this runner applies to tagged tests; remove it"));
    };
    if fits(key, value) {
        return Ok(());
    }
    Err(format!(
        "test.tags: tag `{tag}` option `{key}` must be {want}, not {value}"
    ))
}

/// One tag definition, as JSON, checked: it needs a string `name`, and every option must be
/// one Vitest takes in a tag definition with a value of its type. This is the single check of
/// the definitions the runtime applies, whether the config was parsed or already resolved
/// (`index` names an unnamed tag).
pub fn tag_definition(index: usize, raw: &serde_json::Value) -> Result<serde_json::Value, String> {
    let Some(object) = raw.as_object() else {
        return Err(unsupported_definitions(
            "a tag definition must be an object literal",
        ));
    };
    let tag = object
        .get("name")
        .and_then(serde_json::Value::as_str)
        .map_or_else(|| format!("#{}", index + 1), str::to_string);
    for (key, value) in object {
        check_option(&tag, key, value)?;
    }
    if object.contains_key("name") {
        return Ok(raw.clone());
    }
    Err(format!(
        "test.tags: tag {tag} needs a `name` string literal"
    ))
}

/// One `key: value` property of a tag definition, into `raw`; a value that is not a literal is
/// an error naming the tag, the option and the source text.
fn definition_property(
    raw: &mut serde_json::Map<String, serde_json::Value>,
    property: &ObjectPropertyKind,
    source: &str,
    tag: &str,
) -> Result<(), String> {
    let ObjectPropertyKind::ObjectProperty(p) = property else {
        return Err(unsupported_definitions(
            "a tag definition property must be `key: value`",
        ));
    };
    let key = p.key.static_name().filter(|_| !p.shorthand && !p.method);
    let Some(key) = key else {
        return Err(unsupported_definitions(
            "a tag definition property must be `key: value`",
        ));
    };
    let Some(value) = literal_json(&p.value) else {
        let text = &source[p.value.span().start as usize..p.value.span().end as usize];
        return Err(format!("test.tags: tag `{tag}` option `{key}` is `{text}`, which this runner cannot evaluate (it parses the config and does not run it); write a literal value"));
    };
    raw.insert(key.to_string(), value);
    Ok(())
}

/// The `name` of the tag definition `object`, when it is a string literal (for messages).
fn tag_label(index: usize, object: &oxc_ast::ast::ObjectExpression) -> String {
    object
        .properties
        .iter()
        .find_map(|property| match property {
            ObjectPropertyKind::ObjectProperty(p)
                if p.key.static_name().as_deref() == Some("name") =>
            {
                string_value(&p.value)
            }
            _ => None,
        })
        .unwrap_or_else(|| format!("#{}", index + 1))
}

/// One tag definition (`{ name: 'slow', timeout: 30000 }`) as JSON.
fn definition(index: usize, expr: &Expression, source: &str) -> Result<serde_json::Value, String> {
    let Expression::ObjectExpression(object) = expr.get_inner_expression() else {
        return Err(unsupported_definitions(
            "a tag definition must be an object literal",
        ));
    };
    let tag = tag_label(index, object);
    let mut raw = serde_json::Map::new();
    for property in &object.properties {
        definition_property(&mut raw, property, source, &tag)?;
    }
    tag_definition(index, &raw.into())
}

/// The error for a `test.tags` of a shape this runner does not read.
pub fn unsupported_definitions(why: &str) -> String {
    format!("test.tags must be an array of object literals ({why}); this runner reads only literal tag definitions")
}

/// `test.tags` as a JSON array of checked definitions.
fn definitions(property: &ObjectProperty, source: &str) -> Result<String, String> {
    let Expression::ArrayExpression(list) = property.value.get_inner_expression() else {
        let why = if property.shorthand {
            "a shorthand property"
        } else {
            "not an array literal"
        };
        return Err(unsupported_definitions(why));
    };
    let mut defs = Vec::new();
    for (index, element) in list.elements.iter().enumerate() {
        let Some(expr) = element.as_expression() else {
            return Err(unsupported_definitions(
                "a tag definition must be an object literal",
            ));
        };
        defs.push(definition(index, expr, source)?);
    }
    Ok(serde_json::Value::Array(defs).to_string())
}

/// `test.tagsFilter`: an array of expression strings, as Vitest requires (a string is an
/// error there).
fn filter(value: &Expression) -> Result<Vec<String>, String> {
    let Expression::ArrayExpression(list) = value.get_inner_expression() else {
        return Err(FILTER_NOT_ARRAY.to_string());
    };
    list.elements
        .iter()
        .map(|element| {
            element
                .as_expression()
                .and_then(string_value)
                .ok_or_else(|| "test.tagsFilter must hold string literals".to_string())
        })
        .collect()
}

/// `\w` of a JavaScript regular expression.
fn is_word(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

/// Whether there is a `\b` between `before` and `after` (either may be missing).
fn word_boundary(before: Option<char>, after: Option<char>) -> bool {
    before.is_some_and(is_word) != after.is_some_and(is_word)
}

/// Vitest's `([\w\-/]+)\b` after `@module-tag\s+`: the longest run of `[\w\-/]` that ends on a
/// word boundary (the regex gives characters back until one does).
fn tag_run(name: &str) -> Option<&str> {
    let run = name
        .find(|c: char| !(is_word(c) || c == '-' || c == '/'))
        .map_or(name, |end| &name[..end]);
    let mut end = run.len();
    while end > 0 {
        let after = name[end..].chars().next();
        if word_boundary(run[..end].chars().next_back(), after) {
            return Some(&run[..end]);
        }
        end -= run[..end].chars().next_back().map_or(1, char::len_utf8);
    }
    None
}

/// The tag after the `@module-tag` at `at` of `src`, with the offset where the match ends.
fn module_tag_at(src: &str, at: usize) -> Option<(String, usize)> {
    let rest = &src[at + "@module-tag".len()..];
    let name = rest.trim_start();
    if name.len() == rest.len() {
        return None;
    }
    let tag = tag_run(name)?;
    Some((tag.to_string(), src.len() - name.len() + tag.len()))
}

/// The tags a test file declares in its comments, as Vitest finds them: each
/// `(//|*)\s*@module-tag\s+([\w\-/]+)\b` match, searching on after the previous one.
pub fn module_tags(src: &str) -> Vec<String> {
    let mut tags = Vec::new();
    let mut from = 0;
    while let Some(rel) = src[from..].find("@module-tag") {
        let at = from + rel;
        let head = src[from..at].trim_end();
        let found = (head.ends_with("//") || head.ends_with('*'))
            .then(|| module_tag_at(src, at))
            .flatten();
        match found {
            Some((tag, end)) => {
                tags.push(tag);
                from = end;
            }
            None => from = at + 1,
        }
    }
    tags
}

#[cfg(test)]
#[path = "tags_config_tests.rs"]
mod tests;
