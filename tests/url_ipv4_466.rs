#![cfg(unix)]
mod common;
use common::{json_report, turbo_test, Project};
use std::process::Command;

#[test]
fn numeric_ipv4_urls_match_node_and_reject_invalid_hosts() {
    let p = Project::new("numeric-ipv4-urls");
    p.file("jest.config.js", "module.exports={testEnvironment:'node'};");
    let cases = r#"['127.1','2130706433','0x7f000001','0177.1','0x7f.1','127.1.','1.2.65535','4294967295','256.1.1.1','1.2.3.256','4294967296','1.2.3.4.5','09','1.2.3.09','0x','0xg','foo.123','01','1.2..','example.com','12.34.example']"#;
    let eval = format!(
        r#"const cases={cases}; console.log(JSON.stringify(cases.map(host => {{try {{ const u=new URL('http://'+host+':3001/'); return [host,u.hostname,u.href]; }} catch (e) {{ return [host,e.name,e.code]; }} }})));"#
    );
    let control = Command::new("node").args(["-e", &eval]).output().unwrap();
    assert!(control.status.success());
    let expected = String::from_utf8(control.stdout).unwrap();
    let test = format!(
        r#"
test('IPv4 host constructor matches Node', () => {{
 const cases = {cases};
 const actual = cases.map(host => {{ try {{ const u=new URL('http://'+host+':3001/'); return [host,u.hostname,u.href]; }} catch(e) {{ return [host,e.name,e.code]; }} }});
 expect(actual).toEqual({expected});
}});
test('setters canonicalize valid numbers and ignore invalid numbers', () => {{
 const u = new URL('http://example.com:99/');
 u.hostname = '127.1'; expect(u.href).toBe('http://127.0.0.1:99/');
 u.host = '0x7f000001:80'; expect(u.href).toBe('http://127.0.0.1/');
 u.hostname = '1.2.3.256'; expect(u.href).toBe('http://127.0.0.1/');
 u.host = '4294967296:81'; expect(u.href).toBe('http://127.0.0.1/');
}});
"#
    );
    p.file("url.test.js", &test);
    let run = turbo_test(&p.dir, &["--reporter", "json"], &[]);
    assert_eq!(run.code, Some(0), "{}", run.all());
    assert_eq!(json_report(&run)["numPassedTests"], 2, "{}", run.all());
}
