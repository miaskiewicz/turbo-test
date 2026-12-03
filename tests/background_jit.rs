#![cfg(unix)]
mod common;
use common::{json_report, turbo_test, Project};
use std::collections::BTreeSet;
use std::path::PathBuf;

#[test]
fn background_jit_switch_preserves_window_snapshots_and_separates_their_keys() {
    let p = Project::new("background-jit-snapshots");
    for n in 0..8 {
        p.file(
            &format!("case{n}.test.js"),
            "test('DOM remains live', () => { const el = document.createElement('div'); el.setAttribute('data-x', 'yes'); expect(el.hasAttribute('data-x')).toBe(true); });",
        );
    }
    for (mode, expected_blobs) in [("0", 1), ("1", 2), ("0", 2)] {
        let run = turbo_test(
            &p.dir,
            &[
                "--environment",
                "jsdom",
                "--jobs",
                "2",
                "--reporter",
                "json",
            ],
            &[("TURBO_BACKGROUND_JIT", mode)],
        );
        assert_eq!(run.code, Some(0), "{}", run.all());
        assert_eq!(json_report(&run)["numPassedTests"], 8, "{}", run.all());
        let blobs: BTreeSet<PathBuf> = glob::glob(&format!(
            "{}/.tt-cache/**/snapshot-window-*.bin",
            p.dir.display()
        ))
        .unwrap()
        .map(Result::unwrap)
        .collect();
        assert_eq!(blobs.len(), expected_blobs, "mode={mode}: {blobs:?}");
    }
}
