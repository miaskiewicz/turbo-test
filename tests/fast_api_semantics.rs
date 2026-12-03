#![cfg(unix)]
mod common;
use common::{json_report, turbo_test, Project};

#[test]
fn dom_fast_path_candidates_preserve_observable_behavior() {
    let p = Project::new("fast-api-semantics");
    p.file(
        "case.test.js",
        r#"
test('DOM attributes, children, and styles reflect mutations', () => {
  const parent = document.createElement('div');
  expect(parent.nodeType).toBe(1);
  expect(parent.hasChildNodes()).toBe(false);
  expect(parent.hasAttribute('data-x')).toBe(false);
  parent.setAttribute('data-x', 'one');
  expect(parent.hasAttribute('data-x')).toBe(true);
  expect(parent.getAttribute('data-x')).toBe('one');
  const child = document.createElement('span');
  child.className = 'picked';
  parent.appendChild(child);
  document.body.appendChild(parent);
  expect(parent.hasChildNodes()).toBe(true);
  expect(parent.querySelector('.picked')).toBe(child);
  expect(parent.children.length).toBe(1);
  child.style.color = 'red';
  expect(getComputedStyle(child).color).toBe('rgb(255, 0, 0)');
  child.remove();
  parent.removeAttribute('data-x');
  expect(parent.hasChildNodes()).toBe(false);
  expect(parent.hasAttribute('data-x')).toBe(false);
  expect(parent.getAttribute('data-x')).toBeNull();
  expect(parent.children.length).toBe(0);
});
"#,
    );
    let run = turbo_test(
        &p.dir,
        &["--environment", "jsdom", "--reporter", "json"],
        &[],
    );
    assert_eq!(run.code, Some(0), "{}", run.all());
    assert_eq!(json_report(&run)["numPassedTests"], 1, "{}", run.all());
}
