#![cfg(unix)]
mod common;
use common::{json_report, turbo_test, Project};
use std::process::Command;

#[test]
fn legacy_parse_matches_node_for_database_connection_urls() {
    let p = Project::new("legacy-url-parse");
    p.file("jest.config.js", "module.exports={testEnvironment:'node'};");
    let source = r#"
const url = require('node:url');
const inputs = [
 'postgres://user:p%40ss@LOCALHOST:5432/db?ssl=true&x=1&x=2#h',
 'sqlite://localhost/:memory:', 'sqlite:///tmp/test.sqlite',
 'http://127.1:3001/a?x=1', '/a/b?x=1', 'example.com/a',
 'postgres://localhost/db', 'http://[::1]:81/path?x=1',
];
const result = inputs.flatMap(input => [false,true].map(parseQuery => JSON.parse(JSON.stringify(url.parse(input,parseQuery)))));
"#;
    let control = Command::new("node")
        .arg("-e")
        .arg(format!("{source}\nconsole.log(JSON.stringify(result));"))
        .output()
        .unwrap();
    assert!(control.status.success());
    let expected = String::from_utf8(control.stdout).unwrap();
    p.file(
        "url.test.js",
        &format!(
            r#"test('legacy URL parse', () => {{ {source} expect(result).toEqual({expected}); }});"#
        ),
    );
    let run = turbo_test(&p.dir, &["--reporter", "json"], &[]);
    assert_eq!(run.code, Some(0), "{}", run.all());
    assert_eq!(json_report(&run)["numPassedTests"], 1, "{}", run.all());
}
