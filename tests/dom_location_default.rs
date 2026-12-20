#![cfg(unix)]
mod common;
use common::{json_report, turbo_test, Project};

#[test]
fn native_dom_test_host_supplies_its_default_url() {
    for environment in ["turbo-dom", "jsdom", "happy-dom"] {
        let p = Project::new("dom-test-host-url");
        p.file("package.json", r#"{"name":"dom-test-host-url"}"#);
        p.file(
            "vitest.config.js",
            &format!("export default {{test:{{environment:{environment:?}}}}};"),
        );
        for index in 0..9 {
            p.file(&format!("url{index}.test.js"), r#"
test('host URL initializes Location history and relative URLs',()=>{
 expect(location.href).toBe('http://localhost/');expect(location.hostname).toBe('localhost');
 expect(document.URL).toBe(location.href);expect(document.baseURI).toBe(location.href);
 expect(location.origin).toBe('http://localhost');expect(history.length).toBe(1);
 const a=document.createElement('a');a.href='/payroll';expect(a.href).toBe('http://localhost/payroll');
});
"#);
        }
        let run = turbo_test(&p.dir, &["--reporter", "json"], &[]);
        let report = json_report(&run);
        assert_eq!(run.code, Some(0), "{environment}: {}", run.all());
        assert_eq!(report["numPassedTests"], 9, "{}", run.all());
    }
}
