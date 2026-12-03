#![cfg(unix)]
mod common;
use common::repo_root;
use common::{run_exe, run_exe_unset, Project};

#[cfg(feature = "dom-raster")]
fn fixture() -> Project {
    let p = Project::new("dom-raster");
    p.file("package.json", r#"{"type":"module"}"#);
    install_package(&p);
    p.file("paint.test.js", r#"
// @vitest-environment jsdom
import { it, expect } from 'vitest';
import { captureDOM } from '@miaskiewicz/turbo-test/raster';
it('freezes before the promise and produces deterministic PNG', async () => {
  document.body.innerHTML = '<div class=red></div>';
  const options = { css: 'body{margin:0}div{width:20px;height:10px;background:red}.blue{background:blue}', viewport: {width:20,height:10} };
  const pending = captureDOM(document, options);
  document.body.innerHTML = '<div class=blue></div>';
  const first = await pending;
  expect(Array.from(first)).not.toEqual(Array.from(await captureDOM(document, options)));
  document.body.innerHTML = '<div class=red></div>';
  expect(Array.from(first)).toEqual(Array.from(await captureDOM(document, options)));
  expect(Array.from(first.slice(0,8))).toEqual([137,80,78,71,13,10,26,10]);
  expect(() => captureDOM({}, options)).toThrow(/Document/);
  expect(() => captureDOM(new Proxy(document, {}), options)).toThrow(/Document/);
  expect(() => captureDOM(document.body, options)).toThrow(/Document/);
  // Guest code can bypass the JS helper; native bounds/resource guards still apply.
  expect(() => globalThis.__ttRasterPaint('', '', NaN, 10)).toThrow(/viewport/);
  expect(() => globalThis.__ttRasterPaint('', '', 99999, 10)).toThrow(/viewport/);
  expect(() => globalThis.__ttRasterPaint('', '@import "missing.css";', 20, 10)).toThrow(/unsupported CSS/);
  expect(() => globalThis.__ttRasterPaint('<img src="file:///missing-review-resource.png">', '', 2, 2)).toThrow(/unsupported/);
  expect(() => globalThis.__ttRasterPaint('<div></div>'.repeat(10001), '', 2, 2)).toThrow(/node\/depth/);
  expect(() => globalThis.__ttRasterPaint('<div>'.repeat(129) + 'x' + '</div>'.repeat(129), '', 2, 2)).toThrow(/node\/depth/);
  const xml = new DOMParser().parseFromString('<html xmlns="http://www.w3.org/1999/xhtml"><body/></html>', 'application/xhtml+xml');
  expect(() => captureDOM(xml, options)).toThrow(/Document/);
  const sheet = new CSSStyleSheet();
  sheet.replaceSync('div{color:blue}');
  document.adoptedStyleSheets = [sheet];
  expect(() => captureDOM(document, options)).toThrow(/adopted/);
  document.adoptedStyleSheets = [];
  const effect = document.querySelector('div').animate([{opacity:0},{opacity:1}], {duration:1000,fill:'both'});
  expect(() => captureDOM(document, options)).toThrow(/animation/);
  effect.cancel();
  expect(Array.from(await captureDOM(document, options))).toEqual(Array.from(first));
  document.body.innerHTML = '<input value="not serialized">';
  expect(() => captureDOM(document, options)).toThrow(/unsupported/);
  document.body.innerHTML = '<div popover>hidden until shown</div>';
  const popup = document.querySelector('div');
  expect(popup.matches(':popover-open')).toBe(false);
  expect(() => captureDOM(document, options)).toThrow(/unsupported/);
  popup.showPopover();
  expect(popup.matches(':popover-open')).toBe(true);
  expect(() => captureDOM(document, options)).toThrow(/unsupported/);
  popup.hidePopover();
  document.body.innerHTML = '<div></div>';
  document.querySelector('div').attachShadow({mode:'closed'});
  expect(() => captureDOM(document, options)).toThrow(/shadow/);
});
"#);
    p
}

#[test]
fn default_runner_does_not_expose_raster_callbacks() {
    let p = Project::new("dom-raster-disabled");
    install_package(&p);
    p.file("off.test.js", "import {it,expect} from 'vitest'; import {captureDOM} from '@miaskiewicz/turbo-test/raster'; it('off',()=>{expect(typeof globalThis.__ttRasterFreeze).toBe('undefined');expect(typeof globalThis.__ttRasterPaint).toBe('undefined'); const poison = new Proxy({}, {get(){throw new Error('inspected')}}); expect(()=>captureDOM(poison,poison)).toThrow(/dom-raster.*TURBO_DOM_RASTER=1/)})");
    let run = run_exe_unset(
        env!("CARGO_BIN_EXE_turbo-test"),
        &p.dir,
        &["off.test.js"],
        &[],
        &["TURBO_DOM_RASTER"],
    );
    assert_eq!(run.code, Some(0), "{}", run.all());
}

#[cfg(feature = "dom-raster")]
#[test]
fn opted_in_document_capture_works_and_refuses_state_it_cannot_freeze() {
    let p = fixture();
    let run = run_exe(
        env!("CARGO_BIN_EXE_turbo-test"),
        &p.dir,
        &["paint.test.js"],
        &[("TURBO_DOM_RASTER", "1"), ("TURBO_CSS_TRANSITIONS", "1")],
    );
    assert_eq!(run.code, Some(0), "{}", run.all());
}

#[cfg(not(feature = "dom-raster"))]
#[test]
fn runtime_opt_in_cannot_enable_a_build_without_raster() {
    let p = Project::new("dom-raster-feature-off");
    let helper = repo_root().join("raster.js");
    p.file("off.test.js", &format!("import {{it,expect}} from 'vitest'; import {{captureDOM}} from {}; it('build off',()=>{{expect(typeof globalThis.__ttRasterFreeze).toBe('undefined'); expect(()=>captureDOM({{}},{{}})).toThrow(/dom-raster.*TURBO_DOM_RASTER=1/)}})", serde_json::to_string(&helper.to_string_lossy()).unwrap()));
    let run = run_exe(
        env!("CARGO_BIN_EXE_turbo-test"),
        &p.dir,
        &["off.test.js"],
        &[("TURBO_DOM_RASTER", "1")],
    );
    assert_eq!(run.code, Some(0), "{}", run.all());
}

fn install_package(project: &Project) {
    let package = project.path("node_modules/@miaskiewicz/turbo-test");
    std::fs::create_dir_all(package.parent().unwrap()).unwrap();
    std::os::unix::fs::symlink(repo_root(), package).unwrap();
}
