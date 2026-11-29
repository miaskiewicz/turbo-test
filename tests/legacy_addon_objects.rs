#![cfg(unix)]
mod common;
use common::{json_report, turbo_test, Project};
use std::process::Command;

#[test]
fn object_bridge_matches_node_and_rejects_unsupported_inputs() {
    let p = Project::new("legacy-object-bridge");
    p.with_esbuild();
    let fixture = p.file(
        "sample.cjs",
        r#"
class Counter {
  constructor(n) { this.n = n; }
  add(n) { this.n += n; return this.n; }
  self() { return this; }
}
let getterCount = 0;
class Special extends Array { get map() { getterCount++; return function () { return this.length + getterCount; }; } }
module.exports = { Counter, sum(a, b) { return a + b; },
  echo(x) { return x; }, promise() { return Promise.resolve(1); }, crash() { process.exit(3); },
  shared() { const x = {}; return [x, x]; },
  list() { return [new Counter(1), new Counter(2)]; },
  custom() { return new Special(1, 2); }, getterCount() { return getterCount; },
  fail() { const e = new TypeError('broken'); e.code = 'E_SAMPLE'; throw e; } };
"#,
    );
    let path = serde_json::to_string(&fixture.to_string_lossy()).unwrap();
    let control = Command::new("node")
        .arg("-e")
        .arg(format!(
            r#"
const m=require({path}); const c=new m.Counter(4); const value=c.add(3);
console.log(JSON.stringify({{value,n:c.n,same:c.self()===c,instance:c instanceof m.Counter,
  data:m.echo({{a:[1,'two',null],b:true}}),bytes:Array.from(m.echo(Buffer.from([0,128,255])))}}));
"#
        ))
        .output()
        .unwrap();
    assert!(control.status.success());
    let expected: serde_json::Value = serde_json::from_slice(&control.stdout).unwrap();
    let test = format!(
        r#"
test('remote objects match Node', () => {{
  const bridge = globalThis.__ttLegacyAddonBridge;
  const m = bridge.load({path});
  const c = new m.Counter(4);
  const value = c.add(3);
  expect({{value,n:c.n,same:c.self()===c,instance:c instanceof m.Counter,
    data:bridge.snapshot(m.echo({{a:[1,'two',null],b:true}})),
    bytes:Array.from(bridge.snapshot(m.echo(Buffer.from([0,128,255]))))}}).toEqual({expected});
  c.n = 19;
  expect(c.n).toBe(19);
  expect('n' in c).toBe(true);
  expect(delete c.n).toBe(true);
  expect('n' in c).toBe(false);
  expect(() => m.fail()).toThrow('broken');
  try {{ m.fail(); }} catch (e) {{ expect(e.name).toBe('TypeError'); expect(e.code).toBe('E_SAMPLE'); }}
  expect(m.echo(undefined)).toBeUndefined();
  expect(m.echo(NaN)).toBeNaN();
  expect(m.echo(2n)).toBe(2n);
  expect(() => bridge.snapshot(m.shared())).toThrow(/shared|cycle/i);
  const list = m.list();
  expect(Array.isArray(list)).toBe(true);
  expect(list.map(item => item.add(2))).toEqual([3,4]);
  expect([...list].map(item => item.n)).toEqual([3,4]);
  const special = m.custom();
  expect(special.map()).toBe(3);
  expect(m.getterCount()).toBe(1);
  expect(special.map()).toBe(4);
  expect(m.getterCount()).toBe(2);
  const cycle = {{}}; cycle.self = cycle;
  expect(() => m.echo(cycle)).toThrow(/cyclic/i);
  expect(() => m.echo(() => 1)).toThrow(/function|callback/i);
  expect(() => m.echo({{get x() {{ return 1; }}}})).toThrow(/accessor/i);
  const shared = {{x:1}};
  expect(() => m.echo([shared, shared])).toThrow(/shared/i);
  expect(() => Reflect.apply(m.sum, {{}}, [1, 2])).toThrow(/receiver/i);
  expect(() => m.sum.call(null, 1, 2)).toThrow(/unsupported/i);
  expect(() => Object.keys(c)).toThrow(/enumeration/i);
  const array = [1]; Object.defineProperty(array, '0', {{get() {{ throw Error('getter executed'); }}}});
  expect(() => m.echo(array)).toThrow(/accessor/i);
  expect(() => m.promise()).toThrow(/promise/i);
  expect(bridge.release(c)).toBe(true);
  expect(() => c.add(1)).toThrow(/released/i);
  expect(() => m.crash()).toThrow(/worker/i);
  expect(() => m.sum(1, 2)).toThrow(/released/i);
  expect(bridge.load({path}).sum(1, 2)).toBe(3);
}});
"#
    );
    p.file("objects.test.js", &test);
    p.file(
        "objects-dom.test.js",
        &format!("// @vitest-environment jsdom\n{test}"),
    );
    let run = turbo_test(
        &p.dir,
        &["--reporter", "json"],
        &[("TURBO_LEGACY_ADDON_BRIDGE", "1")],
    );
    assert_eq!(run.code, Some(0), "{}", run.all());
    assert_eq!(json_report(&run)["numPassedTests"], 2, "{}", run.all());
}
