//! Vitest rejects hoisted calls hidden inside another scope.
use oxc_ast::ast::{CallExpression, Expression, Statement};
use oxc_ast_visit::{walk, Visit};
use oxc_span::{GetSpan, SourceType};
use std::collections::HashSet;
use std::path::Path;

pub(crate) fn validate(path: &Path, source: &str) -> Result<(), String> {
    let allocator = oxc_allocator::Allocator::default();
    let ty = SourceType::from_path(path).unwrap_or_else(|_| SourceType::mjs());
    let parsed = oxc_parser::Parser::new(&allocator, source, ty).parse();
    let mut check = Hoists {
        allowed: HashSet::new(),
        invalid: None,
    };
    check.allow_statements(&parsed.program.body);
    check.visit_program(&parsed.program);
    check.invalid.map_or(Ok(()), |at| {
        Err(format!(
            "Hoisted mock call at byte {at} must be defined at the module's top level"
        ))
    })
}
struct Hoists {
    allowed: HashSet<u32>,
    invalid: Option<u32>,
}
impl Hoists {
    fn allow_expression(&mut self, expression: &Expression<'_>) {
        let expression = expression.without_parentheses();
        if let Expression::AwaitExpression(value) = expression {
            self.allow_expression(&value.argument);
        } else if let Expression::CallExpression(value) = expression {
            self.allowed.insert(value.span.start);
        }
    }
    fn allow_statements(&mut self, statements: &[Statement<'_>]) {
        for statement in statements {
            match statement {
                Statement::ExpressionStatement(value) => self.allow_expression(&value.expression),
                Statement::VariableDeclaration(value) => {
                    for declaration in &value.declarations {
                        if let Some(value) = &declaration.init {
                            self.allow_expression(value);
                        }
                    }
                }
                Statement::IfStatement(value) if in_source(&value.test) => {
                    if let Statement::BlockStatement(block) = &value.consequent {
                        self.allow_statements(&block.body);
                    }
                }
                _ => {}
            }
        }
    }
}
fn in_source(expression: &Expression<'_>) -> bool {
    let Expression::StaticMemberExpression(member) = expression.without_parentheses() else {
        return false;
    };
    member.property.name == "vitest" && matches!(&member.object, Expression::MetaProperty(_))
}
fn hoisted(call: &CallExpression<'_>) -> bool {
    let Expression::StaticMemberExpression(member) = call.callee.without_parentheses() else {
        return false;
    };
    matches!(member.property.name.as_str(), "mock" | "unmock" | "hoisted")
        && matches!(&member.object, Expression::Identifier(value) if matches!(value.name.as_str(), "vi" | "vitest"))
}
impl<'a> Visit<'a> for Hoists {
    fn visit_call_expression(&mut self, call: &CallExpression<'a>) {
        if hoisted(call) && !self.allowed.contains(&call.span().start) {
            self.invalid = Some(call.span.start);
        }
        walk::walk_call_expression(self, call);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn check(source: &str) -> Result<(), String> {
        validate(Path::new("case.test.ts"), source)
    }
    #[test]
    fn only_direct_module_and_in_source_calls_can_be_hoisted() {
        for source in [
            "let unused;",
            "if(object.vitest){other.mock('x');}",
            "vi.mock('x');",
            "const value=vi.hoisted(()=>42);",
            "await vi.hoisted(async()=>42);",
            "if(import.meta.vitest){vi.mock('x');}",
            "vi.doMock('x');",
            "jest.mock('x');",
            "const value=other.hoisted(()=>42);",
            "let a=1;function f(){ return 1; }",
            "if(other.flag){other.mock('x');}",
        ] {
            assert!(check(source).is_ok(), "{source}");
        }
        for source in [
            "function f(){vi.mock('x');}",
            "describe('x',()=>{vi.mock('x');});",
            "if(flag){vi.unmock('x');}",
            "const value=()=>vi.hoisted(()=>1);",
            "if(import.meta.vitest)vi.mock('x');",
            "if(import.meta.other){vi.mock('x');}",
            "vi.mock('x',()=>{vi.hoisted(()=>42);});",
            "use(vi.mock('x'));",
        ] {
            assert!(check(source).is_err(), "{source}");
        }
    }
}
