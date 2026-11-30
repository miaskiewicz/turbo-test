#![cfg(unix)]
mod common;
use common::{json_report, turbo_test, Project};
use std::process::Command;

#[test]
fn object_bridge_matches_node_with_expanded_graph_and_reference_operations() {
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
let getterCount = 0, held;
const sharedSymbol = Symbol('native-key');
class Special extends Array { get map() { getterCount++; return function () { return this.length + getterCount; }; } }
module.exports = { Counter, sum(a, b) { return a + b; },
  echo(x) { return x; }, promise() { return Promise.resolve(1); }, crash() { process.exit(3); },
  shared() { const x = {}; return [x, x]; },
  same(a,b) { return a === b; },
  hold() { held = this; },
  saved() { return held; },
  changeSaved() { held.n++; return held.n; },
  dynamic() { this.dynamic.x++; return this.dynamic; },
  symbol() { return sharedSymbol; },
  symbolObject() { return {[sharedSymbol]:'native-value'}; },
  receiver(a) { return this === a; },
  mutate(a) { this.n++; this.child.value++; return this === a; },
  make() { return {value:42}; },
  arrow: () => 1, asyncFn: async () => 1,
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
  const snapshot = bridge.snapshot(m.shared());
  expect(snapshot[0]).toBe(snapshot[1]);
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
  expect(m.same(cycle, cycle)).toBe(true);
  const cycleCopy = bridge.snapshot(m.echo(cycle));
  expect(cycleCopy.self).toBe(cycleCopy);
  const callback = () => 1;
  expect(m.echo(callback)).toBe(callback);
  let reads = 0;
  const accessorCopy = bridge.snapshot(m.echo({{get x() {{ reads++; return 1; }}}}));
  expect(reads).toBe(0); expect(accessorCopy.x).toBe(1); expect(reads).toBe(1);
  const shared = {{x:1}};
  const sharedCopy = bridge.snapshot(m.echo([shared, shared]));
  expect(sharedCopy[0]).toBe(sharedCopy[1]);
  expect(Reflect.apply(m.sum, {{}}, [1, 2])).toBe(3);
  expect(m.sum.call(null, 1, 2)).toBe(3);
  expect(Object.keys(c)).toEqual([]);
  const array = [1]; Object.defineProperty(array, '0', {{get() {{ throw Error('getter executed'); }}}});
  const arrayCopy = bridge.snapshot(m.echo(array));
  expect(() => arrayCopy[0]).toThrow('getter executed');
  const sparse = []; sparse[3] = sparse; Object.defineProperty(sparse, 'hidden', {{value:7}});
  const sparseCopy = bridge.snapshot(m.echo(sparse));
  expect(sparseCopy.length).toBe(4); expect(0 in sparseCopy).toBe(false); expect(sparseCopy[3]).toBe(sparseCopy);
  expect(Object.getOwnPropertyDescriptor(sparseCopy,'hidden').enumerable).toBe(false);
  const local = {{n:1,child:{{value:1}}}};
  expect(m.mutate.call(local,local)).toBe(true); expect(local.n).toBe(2); expect(local.child.value).toBe(2);
  const target = m.make(), locked = {{x:1}}, getter = function() {{ return this.value; }};
  Object.defineProperty(target,'locked',{{value:locked,configurable:false,writable:false}});
  expect(target.locked).toBe(locked); expect(Object.getOwnPropertyDescriptor(target,'locked').value).toBe(locked);
  Object.defineProperty(target,'derived',{{get:getter,configurable:false}});
  expect(target.derived).toBe(42); expect(Object.getOwnPropertyDescriptor(target,'derived').get).toBe(getter);
  const proto = {{marker:1}}; Object.setPrototypeOf(target,proto); expect(Object.getPrototypeOf(target)).toBe(proto);
  Object.freeze(target); expect(Object.isFrozen(target)).toBe(true); expect(target.locked).toBe(locked);
  expect(() => Reflect.construct(function() {{}},[],m.arrow)).toThrow(TypeError);
  expect(() => Reflect.construct(function() {{}},[],m.asyncFn)).toThrow(TypeError);
  class Exotic {{}}
  expect(() => m.echo(new Exotic())).toThrow(/class|native/i);
  expect(() => m.sum.call(new Date(),1,2)).toThrow(/ordinary/i);
  const retained = {{x:1}}, getterReceiver = {{get dynamic() {{ return retained; }}}};
  expect(m.dynamic.call(getterReceiver)).toBe(retained); expect(retained.x).toBe(2);
  const held = {{n:1}}; m.hold.call(held); expect(m.changeSaved()).toBe(2); expect(held.n).toBe(2); expect(m.saved()).toBe(held);
  expect(bridge.release(held)).toBe(true); expect(() => m.changeSaved()).toThrow(/released/);
  const oldSymbol = m.symbol(), symbolObject = m.symbolObject();
  expect(Reflect.ownKeys(symbolObject)[0]).toBe(oldSymbol); expect(symbolObject[oldSymbol]).toBe('native-value');
  const localSymbol = Symbol('local'); symbolObject[localSymbol] = 42; expect(Reflect.ownKeys(symbolObject)).toContain(localSymbol); expect(symbolObject[localSymbol]).toBe(42);
  Object.freeze(m.Counter); expect(Object.isFrozen(m.Counter)).toBe(true);

  expect(bridge.release(c)).toBe(true);
  expect(() => c.add(1)).toThrow(/released/i);
  expect(() => m.crash()).toThrow(/worker/i);
  expect(() => m.sum(1, 2)).toThrow(/released/i);
  const fresh = bridge.load({path});
  expect(fresh.sum(1, 2)).toBe(3); expect(fresh.symbol()).not.toBe(oldSymbol); expect(fresh.same(fresh.symbol(),oldSymbol)).toBe(false); expect(fresh.echo(oldSymbol)).toBe(oldSymbol);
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

#[test]
fn releasing_local_receivers_reclaims_the_worker_proxy_budget() {
    let p = Project::new("legacy-owner-release-budget");
    let fixture = p.file(
        "sample.cjs",
        "module.exports = { same(a,b) { return a === b; } };",
    );
    let path = serde_json::to_string(&fixture.to_string_lossy()).unwrap();
    p.file(
        "release.test.js",
        &format!(
            r#"
test('released receiver slots can be reused', {{timeout:120000}}, () => {{
 const bridge = globalThis.__ttLegacyAddonBridge;
 const m = bridge.load({path});
 for (let index = 0; index < 4100; index++) {{
  const receiver = {{index}};
  expect(m.same.call(receiver, receiver, receiver)).toBe(true);
  expect(bridge.release(receiver)).toBe(true);
 }}
}});
"#
        ),
    );
    let run = turbo_test(
        &p.dir,
        &["--reporter", "json"],
        &[("TURBO_LEGACY_ADDON_BRIDGE", "1")],
    );
    assert_eq!(run.code, Some(0), "{}", run.all());
    assert_eq!(json_report(&run)["numPassedTests"], 1, "{}", run.all());
}
