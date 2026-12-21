//! fs.opendirSync / opendir / Dir, linkSync, truncateSync (and their callback and promise forms),
//! process.getBuiltinModule and the node environment's global `navigator`. All of them are in
//! Node 22 (opendir 12.12, getBuiltinModule 22.3 / 20.16, navigator 21.0), so none is gated by
//! `--node-features`.
#![cfg(unix)]
mod common;
use common::{json_report, turbo_test, Project};

const FS_CASES: &str = r#"
import fs from 'node:fs';
import path from 'node:path';
import os from 'node:os';
let dir;
beforeEach(() => {
  dir = fs.mkdtempSync(path.join(os.tmpdir(), 'fsdir-'));
  fs.writeFileSync(path.join(dir, 'a.txt'), 'hello');
  fs.writeFileSync(path.join(dir, 'b.txt'), 'x');
  fs.mkdirSync(path.join(dir, 'sub'));
  fs.writeFileSync(path.join(dir, 'sub', 'c.txt'), 'y');
});
afterEach(() => { fs.rmSync(dir, { recursive: true, force: true }); });
const codeOf = (f) => { try { f(); } catch (e) { return e.name + ' ' + e.code; } return 'returned'; };
const call = (fn, ...args) => new Promise((resolve) => fn(...args, (...result) => resolve(result)));

test('opendirSync hands out Dirents one by one, then null', () => {
  const d = fs.opendirSync(dir);
  expect(d).toBeInstanceOf(fs.Dir);
  expect(d.path).toBe(dir);
  const seen = [];
  for (let e = d.readSync(); e; e = d.readSync()) seen.push([e.name, e.isDirectory(), e.parentPath]);
  expect(seen).toEqual([['a.txt', false, dir], ['b.txt', false, dir], ['sub', true, dir]]);
  expect(d.readSync()).toBeNull();
  d.closeSync();
});

test('a closed Dir throws ERR_DIR_CLOSED, sync and async', async () => {
  const d = fs.opendirSync(dir);
  d.closeSync();
  expect(codeOf(() => d.readSync())).toBe('Error ERR_DIR_CLOSED');
  expect(codeOf(() => d.closeSync())).toBe('Error ERR_DIR_CLOSED');
  await expect(d.read()).rejects.toMatchObject({ code: 'ERR_DIR_CLOSED' });
  await expect(d.close()).rejects.toMatchObject({ code: 'ERR_DIR_CLOSED' });
  expect(codeOf(() => d.read(() => {}))).toBe('Error ERR_DIR_CLOSED');
});

test('Dir.read and Dir.close take a callback or return a promise', async () => {
  const d = fs.opendirSync(dir);
  const order = [];
  const first = new Promise((resolve) => d.read((err, e) => { order.push('callback'); resolve([err, e.name]); }));
  order.push('sync');
  expect(await first).toEqual([null, 'a.txt']);
  expect(order).toEqual(['sync', 'callback']);
  expect((await d.read()).name).toBe('b.txt');
  expect(await call((cb) => d.close(cb))).toEqual([null]);
  const e = fs.opendirSync(dir);
  expect(codeOf(() => e.read('nope'))).toBe('TypeError ERR_INVALID_ARG_TYPE');
  await e.close();
});

test('a Dir is an async iterable that closes itself', async () => {
  const d = fs.opendirSync(dir);
  const names = [];
  for await (const e of d) names.push(e.name);
  expect(names).toEqual(['a.txt', 'b.txt', 'sub']);
  expect(codeOf(() => d.readSync())).toBe('Error ERR_DIR_CLOSED');
  const early = fs.opendirSync(dir);
  for await (const e of early) { expect(e.name).toBe('a.txt'); break; }
  expect(codeOf(() => early.closeSync())).toBe('Error ERR_DIR_CLOSED');
});

test('a Dir closes with using: Symbol.dispose and Symbol.asyncDispose', async () => {
  const d = fs.opendirSync(dir);
  d[Symbol.dispose]();
  expect(codeOf(() => d.readSync())).toBe('Error ERR_DIR_CLOSED');
  const e = fs.opendirSync(dir);
  await e[Symbol.asyncDispose]();
  expect(codeOf(() => e.readSync())).toBe('Error ERR_DIR_CLOSED');
  await expect(e[Symbol.asyncDispose]()).rejects.toMatchObject({ code: 'ERR_DIR_CLOSED' });
  expect(fs.opendirSync(dir).entries).toBeUndefined();
});

test('opendir callback and fs.promises.opendir', async () => {
  const [err, d] = await call(fs.opendir, dir);
  expect([err, d.readSync().name]).toEqual([null, 'a.txt']);
  d.closeSync();
  const [err2, d2] = await call(fs.opendir, dir, { recursive: true });
  expect(err2).toBeNull();
  const names = [];
  for await (const e of d2) names.push(path.relative(dir, path.join(e.parentPath, e.name)));
  expect(names).toEqual(['a.txt', 'b.txt', 'sub', 'sub/c.txt']);
  const d3 = await fs.promises.opendir(dir);
  expect(d3.readSync().name).toBe('a.txt');
  d3.closeSync();
  const [err3] = await call(fs.opendir, path.join(dir, 'nope'));
  expect([err3.code, err3.syscall]).toEqual(['ENOENT', 'opendir']);
  await expect(fs.promises.opendir(path.join(dir, 'nope'))).rejects.toMatchObject({ code: 'ENOENT' });
});

test('opendirSync errors and options follow Node', () => {
  const missing = path.join(dir, 'nope');
  let error;
  try { fs.opendirSync(missing); } catch (e) { error = e; }
  expect([error.code, error.syscall, error.path, error.errno, error.message]).toEqual(['ENOENT', 'opendir', undefined, -2, 'ENOENT: no such file or directory, opendir']);
  let notDir;
  try { fs.opendirSync(path.join(dir, 'a.txt')); } catch (e) { notDir = e; }
  expect([notDir.code, notDir.syscall, notDir.path, notDir.message]).toEqual(['ENOTDIR', 'opendir', undefined, 'ENOTDIR: not a directory, opendir']);
  expect(codeOf(() => fs.readdirSync(missing))).toBe('Error ENOENT');
  expect(codeOf(() => fs.opendirSync(5))).toBe('TypeError ERR_INVALID_ARG_TYPE');
  expect(codeOf(() => fs.opendirSync(dir, { bufferSize: '1' }))).toBe('TypeError ERR_INVALID_ARG_TYPE');
  expect(codeOf(() => fs.opendirSync(dir, { bufferSize: 0 }))).toBe('RangeError ERR_OUT_OF_RANGE');
  expect(codeOf(() => fs.opendirSync(dir, { bufferSize: 8 }))).toBe('returned');
  expect(codeOf(() => fs.opendirSync(dir, 'utf8'))).toBe('returned');
});

test('linkSync makes a hard link, and fails with Node\'s error', async () => {
  const a = path.join(dir, 'a.txt');
  const b = path.join(dir, 'link.txt');
  fs.linkSync(a, b);
  expect(fs.readFileSync(b, 'utf8')).toBe('hello');
  expect(fs.statSync(a).ino).toBe(fs.statSync(b).ino);
  expect(fs.statSync(a).nlink).toBe(2);
  let error;
  try { fs.linkSync(a, b); } catch (e) { error = e; }
  expect([error.code, error.syscall, error.path, error.dest, error.message]).toEqual(['EEXIST', 'link', a, b, `EEXIST: file already exists, link '${a}' -> '${b}'`]);
  expect(codeOf(() => fs.linkSync(path.join(dir, 'nope'), path.join(dir, 'x')))).toBe('Error ENOENT');
  expect(codeOf(() => fs.linkSync(a))).toBe('TypeError ERR_INVALID_ARG_TYPE');
  expect(codeOf(() => fs.linkSync(5, b))).toBe('TypeError ERR_INVALID_ARG_TYPE');
  expect(await call(fs.link, a, path.join(dir, 'cb.txt'))).toEqual([null]);
  await fs.promises.link(a, path.join(dir, 'p.txt'));
  expect(fs.statSync(a).nlink).toBe(4);
  expect((await call(fs.link, a, b))[0].code).toBe('EEXIST');
});

test('truncateSync shortens, extends with zeros, and clamps a negative length', async () => {
  const a = path.join(dir, 'a.txt');
  fs.truncateSync(a, 2);
  expect(fs.readFileSync(a, 'utf8')).toBe('he');
  fs.truncateSync(a, 4);
  expect(fs.readFileSync(a)).toEqual(Buffer.from([104, 101, 0, 0]));
  fs.truncateSync(a, -3);
  expect(fs.statSync(a).size).toBe(0);
  fs.writeFileSync(a, 'hello');
  fs.truncateSync(a);
  expect(fs.statSync(a).size).toBe(0);
  fs.writeFileSync(a, 'hello');
  const fd = fs.openSync(a, 'r+');
  fs.truncateSync(fd, 1);
  fs.closeSync(fd);
  expect(fs.readFileSync(a, 'utf8')).toBe('h');
});

test('truncate errors, callback and promise forms', async () => {
  const a = path.join(dir, 'a.txt');
  const missing = path.join(dir, 'nope');
  let error;
  try { fs.truncateSync(missing, 1); } catch (e) { error = e; }
  expect([error.code, error.syscall]).toEqual(['ENOENT', 'open']);
  expect(codeOf(() => fs.truncateSync(a, '1'))).toBe('TypeError ERR_INVALID_ARG_TYPE');
  expect(codeOf(() => fs.truncateSync(a, 1.5))).toBe('RangeError ERR_OUT_OF_RANGE');
  expect(codeOf(() => fs.truncateSync({}, 1))).toBe('TypeError ERR_INVALID_ARG_TYPE');
  expect(fs.readFileSync(a, 'utf8')).toBe('hello');
  expect(await call(fs.truncate, a, 3)).toEqual([null]);
  expect(fs.readFileSync(a, 'utf8')).toBe('hel');
  expect(await call(fs.truncate, a)).toEqual([null]);
  expect(fs.statSync(a).size).toBe(0);
  fs.writeFileSync(a, 'hello');
  await fs.promises.truncate(a, 2);
  expect(fs.readFileSync(a, 'utf8')).toBe('he');
  expect((await call(fs.truncate, missing, 1))[0].code).toBe('ENOENT');
});
"#;

const BUILTIN_CASES: &str = r#"
import fs from 'node:fs';
import nodePath from 'node:path';
import os from 'node:os';
import childProcess from 'node:child_process';
const codeOf = (f) => { try { f(); } catch (e) { return e.name + ' ' + e.code; } return 'returned'; };
test('process.getBuiltinModule returns the builtin with or without node:', () => {
  expect(process.getBuiltinModule('node:fs').readFileSync).toBe(fs.readFileSync);
  expect(process.getBuiltinModule('fs')).toBe(fs);
  expect(process.getBuiltinModule('node:path')).toBe(nodePath);
  expect(process.getBuiltinModule('fs/promises')).toBe(fs.promises);
  expect(process.getBuiltinModule('process')).toBe(process);
  // a backend module comes back as require gives it, not as a throwing slot
  expect(process.getBuiltinModule('node:child_process')).toBe(childProcess);
  expect(process.getBuiltinModule('child_process').spawn).toBe(childProcess.spawn);
});
test('process.getBuiltinModule gives undefined for anything else', () => {
  expect(process.getBuiltinModule('no-such-module')).toBeUndefined();
  expect(process.getBuiltinModule('node:no-such-module')).toBeUndefined();
  expect(process.getBuiltinModule('node:node:fs')).toBeUndefined();
  expect(process.getBuiltinModule('toString')).toBeUndefined();
  expect(process.getBuiltinModule('')).toBeUndefined();
  expect(codeOf(() => process.getBuiltinModule(5))).toBe('TypeError ERR_INVALID_ARG_TYPE');
});
test('the node environment has Node\'s navigator', () => {
  expect(typeof navigator).toBe('object');
  expect(navigator.userAgent).toBe('Node.js/' + process.version.slice(1).split('.')[0]);
  expect(navigator.userAgent).toMatch(/^Node\.js\/\d+$/);
  const locale = new Intl.DateTimeFormat().resolvedOptions().locale;
  expect(navigator.language).toBe(locale);
  expect(navigator.languages).toEqual([locale]);
  expect(navigator.hardwareConcurrency).toBe(os.availableParallelism());
  expect(navigator.hardwareConcurrency).toBeGreaterThan(0);
  expect(navigator.platform).toBe({ linux: 'Linux ' + ({ x64: 'x86_64' }[process.arch] || process.arch), darwin: 'MacIntel' }[process.platform]);
  expect(Object.prototype.toString.call(navigator)).toBe('[object Object]');
  expect(navigator).toBeInstanceOf(Navigator);
  expect(codeOf(() => new Navigator())).toBe('TypeError ERR_ILLEGAL_CONSTRUCTOR');
  const descriptor = Object.getOwnPropertyDescriptor(globalThis, 'navigator');
  expect([typeof descriptor.get, descriptor.set, descriptor.enumerable]).toEqual(['function', undefined, true]);
  expect(Object.keys(globalThis)).toContain('navigator');
});
"#;

const DOM_CASE: &str = r#"// @vitest-environment jsdom
import childProcess from 'node:child_process';
test('a DOM environment keeps its own navigator', () => {
  expect(navigator.userAgent).toBe('turbo-test');
  expect(process.getBuiltinModule('node:child_process')).toBe(childProcess);
  expect(navigator.platform).toBe('rust');
});
"#;

/// Run the files in a fresh project and assert how many tests pass (and that none fail).
fn run(name: &str, files: &[(&str, &str)], args: &[&str], env: &[(&str, &str)], passed: u64) {
    let p = Project::new(name);
    p.file("package.json", "{}");
    p.file("vitest.config.js", "export default { test: {} };\n");
    for (file, source) in files {
        p.file(file, source);
    }
    let mut all = vec!["--reporter", "json"];
    all.extend_from_slice(args);
    let result = turbo_test(&p.dir, &all, env);
    let report = json_report(&result);
    let counts = (
        report["numPassedTests"].as_u64(),
        report["numFailedTests"].as_u64(),
    );
    assert_eq!(counts, (Some(passed), Some(0)), "{name}:\n{}", result.all());
}

#[test]
fn fs_dir_link_truncate_match_node() {
    run(
        "fs-dir-link-truncate",
        &[("fs.test.js", FS_CASES)],
        &[],
        &[],
        10,
    );
}

#[test]
fn builtin_module_and_navigator_match_node() {
    run(
        "builtin-navigator",
        &[("builtin.test.js", BUILTIN_CASES)],
        &[],
        &[],
        3,
    );
}

#[test]
fn dom_environment_keeps_its_own_navigator() {
    for reuse in ["0", "1"] {
        let files = [
            ("a_node.test.js", BUILTIN_CASES),
            ("b_dom.test.js", DOM_CASE),
        ];
        let env = [("TURBO_REUSE_ISOLATE", reuse)];
        run(
            &format!("dom-navigator-{reuse}"),
            &files,
            &["--jobs", "1"],
            &env,
            4,
        );
    }
}

/// A run with enough DOM files builds the window snapshot, whose DOM is made before the file's
/// own setup: every file still sees the DOM's navigator, and a node file the node one.
#[test]
fn window_snapshot_dom_keeps_its_own_navigator() {
    let names: Vec<String> = (0..8).map(|i| format!("b_dom{i}.test.js")).collect();
    let mut files = vec![("a_node.test.js", BUILTIN_CASES)];
    files.extend(names.iter().map(|name| (name.as_str(), DOM_CASE)));
    for reuse in ["0", "1"] {
        let env = [("TURBO_REUSE_ISOLATE", reuse)];
        run(
            &format!("window-snapshot-navigator-{reuse}"),
            &files,
            &["--jobs", "1"],
            &env,
            11,
        );
    }
}
