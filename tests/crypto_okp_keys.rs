#![cfg(unix)]
mod common;
use common::{json_report, turbo_test, Project};

#[test]
fn ed25519_x25519_diffie_hellman_and_ieee_p1363_follow_node() {
    let p = Project::new("crypto-okp-keys");
    p.with_esbuild();
    p.file("package.json", r#"{"name":"crypto-okp-keys"}"#);
    p.file("jest.config.js", "module.exports={testEnvironment:'node'};");
    p.file("okp.test.cjs", include_str!("data/crypto-okp/okp.cjs"));
    let run = turbo_test(&p.dir, &["--jobs", "1", "--reporter", "json"], &[]);
    let r = json_report(&run);
    assert_eq!(r["numPassedTests"], 10, "{}", run.all());
    assert_eq!(r["numFailedTests"], 0, "{}", run.all());
}
