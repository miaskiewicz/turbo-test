//! FileReader uses an internal full codec, independent of page constructors.
#![cfg(unix)]
mod common;
use common::{json_report, repo_root, turbo_test, Project};

const PROBE: &str = include_str!("data/file_reader_codec/codec.test.cjs");

#[test]
fn file_reader_internal_codec_matches_jsdom_after_constructor_replacement() {
    let oracle = format!(
        r#"const assert=require('node:assert/strict');
const {{JSDOM}}=require('jsdom');const window=new JSDOM('').window;
globalThis.FileReader=window.FileReader;globalThis.Blob=window.Blob;
globalThis.expect=actual=>({{toEqual:expected=>assert.deepStrictEqual(actual,expected)}});
globalThis.test=async(name,body)=>{{try{{await body();console.log('PASS')}}catch(error){{console.error(error);process.exitCode=1}}finally{{window.close()}}}};
{}"#,
        PROBE
    );
    let reference = std::process::Command::new("node")
        .args(["-e", &oracle])
        .current_dir(repo_root())
        .output()
        .unwrap();
    assert!(
        reference.status.success(),
        "{}",
        String::from_utf8_lossy(&reference.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&reference.stdout).trim(), "PASS");
    let project = Project::new("file-reader-internal-codec");
    project.file("package.json", "{}");
    project.file("codec.test.cjs", PROBE);
    let run = turbo_test(
        &project.dir,
        &["--environment", "jsdom", "--reporter", "json"],
        &[],
    );
    assert_eq!(run.code, Some(0), "{}", run.all());
    let report = json_report(&run);
    assert_eq!(report["numPassedTests"], 1);
    assert_eq!(report["numFailedTests"], 0);
}
