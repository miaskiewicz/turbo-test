//! The timer functions return what Node returns: a `Timeout` from setTimeout/setInterval and an
//! `Immediate` from setImmediate, with ref/unref/hasRef (all Node 22 LTS, no `--node-features`
//! gate), on the real and the fake clock, in every environment (as under Vitest). The runner's
//! requestAnimationFrame keeps numeric ids.
#![cfg(unix)]
mod common;
use common::{json_report, turbo_test, Project};

const NODE_FILE: &str = r#"import { test, expect, vi, afterEach } from 'vitest'
import * as timers from 'node:timers'
afterEach(() => { vi.useRealTimers() })
test('setTimeout returns a Timeout with Node refs', () => {
  const t = setTimeout(() => {}, 1)
  expect(typeof t).toBe('object')
  expect(t.constructor.name).toBe('Timeout')
  expect(t.hasRef()).toBe(true)
  expect(t.unref()).toBe(t)
  expect(t.hasRef()).toBe(false)
  expect(t.ref()).toBe(t)
  expect(t.hasRef()).toBe(true)
  expect(t.refresh()).toBe(t)
  clearTimeout(t)
  const i = setInterval(() => {}, 1)
  expect(i.constructor.name).toBe('Timeout')
  clearInterval(i)
  const im = setImmediate(() => {})
  expect(typeof im).toBe('object')
  expect(im.constructor.name).toBe('Immediate')
  expect(im.hasRef()).toBe(true)
  expect(im.unref().hasRef()).toBe(false)
  expect(im.ref().hasRef()).toBe(true)
  clearImmediate(im)
  expect(timers.setTimeout).toBe(setTimeout)
})
test('the handle converts to its numeric id', async () => {
  const log = []
  const t = setTimeout(() => log.push('number'), 5)
  const id = Number(t)
  expect(typeof id).toBe('number')
  expect(+t).toBe(id)
  const keyed = { [t]: 1 }
  expect(Object.keys(keyed)).toEqual([String(id)])
  clearTimeout(id)
  const u = setTimeout(() => log.push('handle'), 5)
  clearTimeout(u)
  const c = setTimeout(() => log.push('close'), 5)
  expect(c.close()).toBe(c)
  const d = setTimeout(() => log.push('dispose'), 5)
  d[Symbol.dispose]()
  const im = setImmediate(() => log.push('immediate'))
  im[Symbol.dispose]()
  const iv = setInterval(() => log.push('interval'), 1)
  clearTimeout(iv)
  await new Promise((r) => setTimeout(r, 30))
  expect(log).toEqual([])
})
test('unref does not change when a callback fires; refresh restarts the timer', async () => {
  const log = []
  setTimeout((a, b) => log.push(['unref', a, b]), 50, 1, 2).unref()
  setImmediate(() => log.push('immediate')).unref()
  const t = setTimeout(() => log.push('refreshed'), 200)
  await new Promise((r) => setTimeout(r, 120))
  t.refresh()
  await new Promise((r) => setTimeout(r, 120))
  expect(log).toEqual(['immediate', ['unref', 1, 2]])
  await new Promise((r) => setTimeout(r, 200))
  expect(log).toEqual(['immediate', ['unref', 1, 2], 'refreshed'])
  const once = setTimeout(() => log.push('again'), 10)
  await new Promise((r) => setTimeout(r, 100))
  once.refresh()
  await new Promise((r) => setTimeout(r, 100))
  expect(log.slice(3)).toEqual(['again', 'again'])
})
test('refresh inside the callback re-arms the timer, and runs after later timers due together', async () => {
  let n = 0
  const t = setTimeout(() => { if (++n < 3) t.refresh() }, 30)
  await new Promise((r) => setTimeout(r, 300))
  expect(n).toBe(3)
  const log = []
  const a = setTimeout(() => log.push('a'), 50)
  setTimeout(() => log.push('b'), 50)
  a.refresh()
  await new Promise((r) => setTimeout(r, 200))
  expect(log).toEqual(['b', 'a'])
})
test('an interval keeps running after refresh and stops on close', async () => {
  let n = 0
  const iv = setInterval(() => { n++ }, 50)
  await new Promise((r) => setTimeout(r, 220))
  iv.refresh()
  await new Promise((r) => setTimeout(r, 220))
  iv.close()
  const seen = n
  expect(seen).toBeGreaterThanOrEqual(6)
  await new Promise((r) => setTimeout(r, 200))
  expect(n).toBe(seen)
})
test('fake refresh re-arms a fired timer, works in the callback and sorts after later timers', () => {
  vi.useFakeTimers()
  let n = 0
  const t = setTimeout(() => { if (++n < 3) t.refresh() }, 10)
  vi.advanceTimersByTime(100)
  expect(n).toBe(3)
  const log = []
  const a = setTimeout(() => log.push('a'), 10)
  setTimeout(() => log.push('b'), 10)
  a.refresh()
  vi.advanceTimersByTime(10)
  expect(log).toEqual(['b', 'a'])
})
test('fake timers return handles too', () => {
  vi.useFakeTimers()
  const log = []
  const t = setTimeout(() => log.push('t'), 100)
  expect(t.constructor.name).toBe('Timeout')
  expect(t.hasRef()).toBe(true)
  expect(t.unref().hasRef()).toBe(false)
  vi.advanceTimersByTime(60)
  expect(t.refresh()).toBe(t)
  vi.advanceTimersByTime(60)
  expect(log).toEqual([])
  vi.advanceTimersByTime(40)
  expect(log).toEqual(['t'])
  expect(t.refresh()).toBe(t)
  vi.advanceTimersByTime(200)
  expect(log).toEqual(['t', 't'])
  const iv = setInterval(() => log.push('i'), 10)
  expect(iv.constructor.name).toBe('Timeout')
  vi.advanceTimersByTime(25)
  clearInterval(Number(iv))
  const im = setImmediate(() => log.push('im'))
  expect(im.constructor.name).toBe('Immediate')
  expect(im.unref().hasRef()).toBe(false)
  vi.advanceTimersByTime(1)
  clearImmediate(im)
  const gone = setTimeout(() => log.push('gone'), 5)
  clearTimeout(gone)
  vi.advanceTimersByTime(50)
  expect(log).toEqual(['t', 't', 'i', 'i', 'im'])
  expect(vi.getTimerCount()).toBe(0)
})
"#;

const DOM_FILE: &str = r#"import { test, expect } from 'vitest'
test('a DOM environment returns the same handles as Node', () => {
  const t = setTimeout(() => {}, 1)
  const i = setInterval(() => {}, 1)
  const im = setImmediate(() => {})
  expect([t.constructor.name, i.constructor.name, im.constructor.name]).toEqual(['Timeout', 'Timeout', 'Immediate'])
  expect(t.unref().hasRef()).toBe(false)
  expect(window).toBe(globalThis)
  expect(window.setTimeout).toBe(setTimeout)
  clearTimeout(t)
  clearInterval(i)
  clearImmediate(im)
})
test('requestAnimationFrame keeps numeric ids', () => {
  const id = requestAnimationFrame(() => {})
  expect(typeof id).toBe('number')
  cancelAnimationFrame(id)
})
"#;

const HOOKS_FILE: &str = r#"import { test, expect } from 'vitest'
import * as ah from 'node:async_hooks'
test('refresh keeps the async resource: one init, before/after on fire, one destroy', async () => {
  const events = []
  let creating = false
  let tid
  const hook = ah.createHook({
    init(id, type) { if (creating && type === 'Timeout') { tid = id; events.push('init') } },
    before(id) { if (id === tid) events.push('before') },
    after(id) { if (id === tid) events.push('after') },
    destroy(id) { if (id === tid) events.push('destroy') },
  }).enable()
  try {
    creating = true
    const t = setTimeout(() => events.push('fire'), 20)
    creating = false
    await new Promise((r) => setTimeout(r, 10))
    t.refresh()
    await new Promise((r) => setTimeout(r, 15))
    expect(events).toEqual(['init'])
    await new Promise((r) => setTimeout(r, 20))
    await new Promise((r) => setImmediate(r))
    expect(events).toEqual(['init', 'before', 'fire', 'after', 'destroy'])
  } finally { hook.disable() }
})
"#;

#[test]
fn node_timers_return_timeout_and_immediate_handles() {
    let p = Project::new("timer-handles-node");
    p.file("package.json", r#"{"name":"timer-handles-node"}"#);
    p.file("handles.test.js", NODE_FILE);
    for reuse in ["0", "1"] {
        let run = turbo_test(
            &p.dir,
            &["--reporter", "json"],
            &[("TURBO_REUSE_ISOLATE", reuse)],
        );
        assert_eq!(run.code, Some(0), "reuse={reuse}\n{}", run.all());
        assert_eq!(json_report(&run)["numPassedTests"], 7, "{}", run.all());
    }
}

#[test]
fn dom_environments_return_the_same_handles() {
    for environment in ["turbo-dom", "jsdom", "happy-dom"] {
        let p = Project::new("timer-handles-dom");
        p.file("package.json", r#"{"name":"timer-handles-dom"}"#);
        p.file(
            "vitest.config.js",
            &format!("export default {{test:{{environment:{environment:?}}}}};"),
        );
        p.file("ids.test.js", DOM_FILE);
        let run = turbo_test(&p.dir, &["--reporter", "json"], &[]);
        assert_eq!(run.code, Some(0), "{environment}: {}", run.all());
        assert_eq!(json_report(&run)["numPassedTests"], 2, "{}", run.all());
    }
}

#[test]
fn refresh_keeps_the_async_hooks_resource() {
    let p = Project::new("timer-handles-hooks");
    p.file("package.json", r#"{"name":"timer-handles-hooks"}"#);
    p.file("hooks.test.js", HOOKS_FILE);
    let run = turbo_test(&p.dir, &["--reporter", "json"], &[]);
    assert_eq!(run.code, Some(0), "{}", run.all());
    assert_eq!(json_report(&run)["numPassedTests"], 1, "{}", run.all());
}
