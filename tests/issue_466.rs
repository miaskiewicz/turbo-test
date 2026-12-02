#![cfg(unix)]
mod common;
use common::{json_report, turbo_test, Project};

#[test]
fn dynamically_imports_file_url_with_nested_top_level_await() {
    let p = Project::new("466-dynamic-import-tla");
    p.with_esbuild();
    p.file("package.json", "{\"name\":\"issue-466\"}");
    p.file(
        "scripts/tla.mjs",
        "export const value = 42; if (true) { await Promise.resolve(); }",
    );
    p.file(
        "scripts/direct.mjs",
        "await Promise.resolve(); export const value = 7;",
    );
    p.file(
        "case.test.ts",
        r#"
import { pathToFileURL } from 'node:url';
import { join } from 'node:path';
test('dynamic file URL with top-level await', async () => {
 const module = await import(pathToFileURL(join(__dirname, 'scripts/tla.mjs')).href);
 expect(module.value).toBe(42);
 expect((await import('./scripts/direct.mjs')).value).toBe(7);
});
"#,
    );
    let run = turbo_test(
        &p.dir,
        &["--reporter", "json", "--environment", "node"],
        &[],
    );
    let report = json_report(&run);
    assert_eq!(report["numFailedTests"], 0, "{}", run.all());
    assert_eq!(report["numPassedTests"], 1, "{}", run.all());
}

#[test]
fn promisified_exec_runs_shell_pipeline() {
    check(
        "466-exec",
        r#"
const {exec} = require('node:child_process');
const {promisify} = require('node:util');
test('exec pipeline', async () => {
 expect(promisify.custom).toBe(Symbol.for('nodejs.util.promisify.custom'));
 const result = await promisify(exec)('printf abc | cat', {shell:'/bin/sh'});
 expect(result.stdout).toBe('abc'); expect(result.stderr).toBe('');
 const promise = promisify(exec)('printf err >&2; exit 7');
 expect(promise.child.pid).toBeGreaterThan(0);
 try { await promise; throw Error('expected failure'); }
 catch (error) { expect(error.code).toBe(7); expect(error.stdout).toBe(''); expect(error.stderr).toBe('err'); }
 const binary = await promisify(exec)('printf abc', {encoding:'buffer'});
 expect(Buffer.isBuffer(binary.stdout)).toBe(true); expect(binary.stdout.toString()).toBe('abc');
 try { await promisify(exec)('printf 123456789', {maxBuffer:4}); throw Error('expected maxBuffer failure'); }
 catch (error) { expect(error.code).toBe('ERR_CHILD_PROCESS_STDIO_MAXBUFFER'); expect(error.stdout).toBe('1234'); }
 let calls = 0;
 await new Promise(resolve => exec('echo hi', {shell:'/missing/shell'}, error => {
  calls++; expect(error.code).toBe('ENOENT'); resolve();
 }));
 expect(calls).toBe(1);
 await new Promise((resolve, reject) => exec('printf callback', (error, stdout, stderr) => {
  if (error) return reject(error);
  try { expect(stdout).toBe('callback'); expect(stderr).toBe(''); resolve(); } catch (error) { reject(error); }
 }));
});
"#,
        "node",
    );
}

#[test]
fn local_http_serves_large_response_to_child() {
    check(
        "466-large-http",
        r#"
const {createServer} = require('node:http');
const {spawn} = require('node:child_process');
test('large local response', async () => {
 const server = createServer((_req, res) => res.end('y'.repeat(9000000)));
 await new Promise(resolve => server.listen(0, '127.0.0.1', resolve));
 const port = server.address().port;
 const child = spawn(process.execPath, ['-e', `fetch('http://127.0.0.1:${port}/').then(r=>r.text()).then(t=>process.stdout.write(String(t.length)+':'+String(t==='y'.repeat(9000000))))`], {stdio:['ignore','pipe','inherit']});
 let output = ''; child.stdout.on('data', chunk => output += chunk);
 const timer = setTimeout(() => child.kill(), 12000);
 try {
  const code = await new Promise((resolve, reject) => { child.on('error', reject); child.on('close', resolve); });
  expect(code).toBe(0); expect(output).toBe('9000000:true');
 } finally { clearTimeout(timer); server.close(); }
}, 20000);
"#,
        "node",
    );
}

#[test]
fn response_json_uses_its_serialized_body_for_all_readers() {
    check(
        "466-response-json",
        r#"
test('Response.json serializes the actual body', async () => {
 const value = {x: 1};
 expect(await Response.json(value).text()).toBe('{"x":1}');
 expect(new TextDecoder().decode(await Response.json(value).arrayBuffer())).toBe('{"x":1}');
 expect(await Response.json(value).json()).toEqual(value);
 expect(Response.json(value, {headers:{'content-type':'application/custom'}}).headers.get('content-type')).toBe('application/custom');
 expect(() => Response.json(undefined)).toThrow(TypeError);
});
"#,
        "node",
    );
}

fn check(name: &str, code: &str, environment: &str) {
    let p = Project::new(name);
    p.with_esbuild();
    p.file("package.json", "{\"name\":\"issue-466\"}");
    p.file("case.test.cjs", code);
    let run = turbo_test(
        &p.dir,
        &["--reporter", "json", "--environment", environment],
        &[],
    );
    let report = json_report(&run);
    assert_eq!(report["numFailedTests"], 0, "{}", run.all());
    assert_eq!(report["numPassedTests"], 1, "{}", run.all());
}

#[test]
fn fetches_from_a_local_http_server() {
    check(
        "466-fetch",
        r#"
const http = require('node:http');
test('fetch loopback', async () => {
  const server = http.createServer((req, res) => { let body = ''; req.on('data', b => body += b); req.on('end', () => { res.writeHead(201, {'x-test': 'ok'}); res.end(req.method === 'POST' ? body : 'hello'); }); });
  await new Promise(resolve => server.listen(0, '127.0.0.1', resolve));
  try {
    const response = await fetch(`http://127.0.0.1:${server.address().port}/`);
    expect(response.status).toBe(201); expect(response.headers.get('x-test')).toBe('ok');
    expect(await response.text()).toBe('hello'); const post = await fetch(`http://127.0.0.1:${server.address().port}/`, {method:'POST', body:'posted'}); expect(await post.text()).toBe('posted'); const request = new Request(`http://127.0.0.1:${server.address().port}/`, {method:'POST', body:'from-request'}); expect(await (await fetch(request)).text()).toBe('from-request');
  } finally { await new Promise(resolve => server.close(resolve)); }
});
"#,
        "node",
    );
}

#[test]
fn fetches_from_a_local_http_server_in_dom_environment() {
    check(
        "466-fetch-dom",
        r#"
const http = require('node:http');
test('fetch loopback in DOM', async () => {
 const server = http.createServer((_req, res) => res.end('ok'));
 await new Promise(resolve => server.listen(0, '127.0.0.1', resolve));
 try { expect(await (await fetch(`http://127.0.0.1:${server.address().port}/`)).text()).toBe('ok'); }
 finally { await new Promise(resolve => server.close(resolve)); }
});
"#,
        "jsdom",
    );
}

#[test]
fn spawn_sync_supports_ignored_stdio() {
    check(
        "466-spawn-ignore",
        r#"
const {spawnSync} = require('node:child_process');
test('ignore stdio', () => {
 const result = spawnSync('/bin/sh', ['-c', 'printf hello; printf err >&2'], {stdio:'ignore'});
 expect(result.status).toBe(0); expect(result.stdout).toBeNull(); expect(result.stderr).toBeNull(); expect(result.output).toEqual([null, null, null]); const noisy = spawnSync('/bin/sh', ['-c', 'printf 123456789'], {stdio:'ignore', maxBuffer:1}); expect(noisy.status).toBe(0); expect(noisy.error).toBeUndefined();
});
"#,
        "node",
    );
}

#[test]
fn accepts_p256_curve_alias() {
    check(
        "466-ec-alias",
        r#"
const {generateKeyPairSync, sign, verify} = require('node:crypto');
test('P-256 alias', () => {
 const {privateKey, publicKey} = generateKeyPairSync('ec', {namedCurve:'P-256'});
 const message = Buffer.from('hello'); const signature = sign('sha256', message, privateKey);
 expect(verify('sha256', message, publicKey, signature)).toBe(true);
});
"#,
        "node",
    );
}

#[test]
fn rejects_special_urls_without_a_host() {
    check(
        "466-url",
        r#"
test('invalid special URLs', () => {
 for (const value of ['https://','http://','https://:443']) { try { new URL(value); throw Error('expected failure'); } catch (error) { expect(error.code).toBe('ERR_INVALID_URL'); } }
 expect(new URL('file:///tmp').hostname).toBe('');
});
"#,
        "node",
    );
}

#[test]
fn response_array_buffer_preserves_binary() {
    check(
        "466-response",
        r#"
test('response bytes', async () => {
 const body = new Uint8Array([0, 127, 128, 255]);
 const response = new Response(body); expect(response.bodyUsed).toBe(false); expect(Array.from(new Uint8Array(await response.arrayBuffer()))).toEqual([0, 127, 128, 255]); expect(response.bodyUsed).toBe(true); await expect(response.arrayBuffer()).rejects.toThrow(); const empty = new Response(null); await empty.arrayBuffer(); expect(empty.bodyUsed).toBe(false); await empty.arrayBuffer();
});
"#,
        "node",
    );
}

#[test]
fn process_chdir_changes_working_directory() {
    check(
        "466-chdir",
        r#"
const fs = require('node:fs'); const path = require('node:path');
test('chdir', () => {
 const before = process.cwd(); fs.mkdirSync('child');
 try { process.chdir('child'); expect(process.cwd()).toBe(path.join(before, 'child')); fs.writeFileSync('inside.txt', 'ok'); expect(fs.readFileSync('inside.txt', 'utf8')).toBe('ok'); expect(fs.existsSync(path.join(before, 'inside.txt'))).toBe(false); expect(() => process.chdir('missing')).toThrow(); }
 finally { process.chdir(before); }
});
"#,
        "node",
    );
}

#[test]
fn filesystem_copy_and_glob() {
    check(
        "466-fs",
        r#"
const fs = require('node:fs');
test('recursive copy and glob', () => {
 fs.mkdirSync('source'); fs.writeFileSync('source/a.txt', 'hello'); fs.symlinkSync('a.txt', 'source/link');
 fs.cpSync('source', 'copy', {recursive:true});
 expect(fs.readFileSync('copy/a.txt', 'utf8')).toBe('hello'); expect(fs.lstatSync('copy/link').isSymbolicLink()).toBe(true); expect(fs.readFileSync('copy/link', 'utf8')).toBe('hello');
 expect(fs.globSync('copy/*.txt')).toEqual(['copy/a.txt']); expect(() => fs.cpSync('source', 'source/nested', {recursive:true})).toThrow();
});
"#,
        "node",
    );
}

#[test]
fn filesystem_copy_replaces_destination_symlink_without_modifying_target() {
    check(
        "466-copy-destination-symlink",
        r#"
const fs = require('node:fs');
test('copy over symlink', () => {
 fs.writeFileSync('source', 'fresh'); fs.writeFileSync('target', 'original');
 fs.symlinkSync('target', 'destination');
 fs.cpSync('source', 'destination', {force:false});
 expect(fs.lstatSync('destination').isSymbolicLink()).toBe(true);
 expect(fs.readFileSync('target', 'utf8')).toBe('original');
 fs.cpSync('source', 'destination');
 expect(fs.lstatSync('destination').isSymbolicLink()).toBe(false);
 expect(fs.readFileSync('destination', 'utf8')).toBe('fresh');
 expect(fs.readFileSync('target', 'utf8')).toBe('original');
 fs.symlinkSync('source', 'self-link');
 expect(() => fs.cpSync('source', 'self-link')).toThrow();
 expect(() => fs.cpSync('source', 'self-link', {force:false})).toThrow();
 expect(fs.lstatSync('self-link').isSymbolicLink()).toBe(true);
 expect(fs.readFileSync('source', 'utf8')).toBe('fresh');
 fs.symlinkSync('target', 'source-link'); fs.writeFileSync('existing', 'safe');
 expect(() => fs.cpSync('source-link', 'existing')).toThrow();
 expect(() => fs.cpSync('source-link', 'existing', {force:false})).toThrow();
 expect(fs.readFileSync('existing', 'utf8')).toBe('safe');
 fs.symlinkSync('target', 'same-target-link');
 expect(() => fs.cpSync('source-link', 'same-target-link')).toThrow();
 expect(fs.lstatSync('same-target-link').isSymbolicLink()).toBe(true);
 fs.symlinkSync('source', 'other-link');
 fs.cpSync('source-link', 'other-link', {force:false, errorOnExist:true});
 expect(fs.readFileSync('other-link', 'utf8')).toBe('original');
 fs.mkdirSync('directory');
 try { fs.cpSync('source', 'directory', {force:false}); throw Error('expected failure'); }
 catch (error) { expect(error.code).toBe('ERR_FS_CP_NON_DIR_TO_DIR'); }
});
"#,
        "node",
    );
}

#[test]
fn document_open_exists_on_created_documents() {
    check(
        "466-document-open",
        r#"
test('document.open', () => {
 const doc = document.implementation.createHTMLDocument('');
 expect(typeof doc.open).toBe('function');
 expect(doc.open()).toBe(doc);
 doc.write('<main id="result">hello');
 const retained = doc.getElementById('result');
 doc.writeln(' world</main>');
 doc.close();
 expect(doc.getElementById('result')).toBe(retained);
 expect(retained.textContent).toContain('hello world');
});
"#,
        "jsdom",
    );
}

#[test]
fn document_streams_work_in_iframe_documents() {
    check(
        "466-iframe-document-stream",
        r#"
test('iframe document stream', () => {
 const frame = document.createElement('iframe');
 document.body.appendChild(frame);
 const doc = frame.contentDocument;
 expect(doc).toBe(frame.contentWindow.document);
 expect(doc.open()).toBe(doc);
 doc.write('<p id="frame-result">iframe</p>');
 doc.close();
 expect(doc.getElementById('frame-result').textContent).toBe('iframe');
 expect(frame.contentDocument).toBe(doc);
 doc.open();
 expect(doc.getElementById('frame-result')).toBeNull();
 expect(() => doc.write('<script>window.injected = true</script>')).toThrow();
 expect(frame.contentWindow.injected).toBeUndefined();
 frame.remove();
});
"#,
        "jsdom",
    );
}

#[test]
fn filesystem_glob_supports_recursive_patterns() {
    check(
        "466-glob",
        r#"
const fs = require('node:fs');
test('glob nested files', () => {
 fs.mkdirSync('src/deep', {recursive:true}); fs.writeFileSync('src/deep/a.js', ''); fs.writeFileSync('src/b.js', ''); fs.writeFileSync('src/.hidden.js', '');
 expect(fs.globSync('src/**/*.js').sort()).toEqual(['src/b.js', 'src/deep/a.js']); expect(fs.globSync('src/[ab].js')).toEqual(['src/b.js']);
});
"#,
        "node",
    );
}

#[test]
fn filesystem_watch_observes_changes_and_can_close() {
    check(
        "466-watch",
        r#"
const fs = require('node:fs');
test('watch file', async () => {
 fs.writeFileSync('watch.txt', 'first');
 await new Promise((resolve, reject) => {
   const timer = setTimeout(() => { watcher.close(); reject(new Error('watch timed out')); }, 500);
   const watcher = fs.watch('watch.txt', (event, name) => {
     try { expect(['change', 'rename']).toContain(event); expect(String(name)).toBe('watch.txt'); }
     catch (error) { clearTimeout(timer); watcher.close(); reject(error); return; }
     clearTimeout(timer); watcher.close(); resolve();
   });
   fs.writeFileSync('watch.txt', 'second');
 });
});
"#,
        "node",
    );
}

#[test]
fn filesystem_watch_directory_reports_the_changed_name() {
    check(
        "466-watch-directory",
        r#"
const fs = require('node:fs');
test('watch directory', async () => {
 fs.mkdirSync('watched');
 await new Promise((resolve, reject) => {
  const timer = setTimeout(() => { watcher.close(); reject(new Error('watch timed out')); }, 1000);
  const watcher = fs.watch('watched', (event, name) => {
   if (name === null) return;
   try { expect(['rename', 'change']).toContain(event); expect(String(name)).toBe('new.txt'); }
   catch (error) { clearTimeout(timer); watcher.close(); reject(error); return; }
   clearTimeout(timer); watcher.close(); resolve();
  });
  fs.writeFileSync('watched/new.txt', 'created');
 });
});
"#,
        "node",
    );
}

#[test]
fn chdir_is_isolated_between_parallel_workers() {
    let p = Project::new("466-chdir-parallel");
    p.with_esbuild();
    p.file("package.json", "{\"name\":\"issue-466-parallel\"}");
    for name in ["a", "b"] {
        p.file(
            &format!("{name}.test.cjs"),
            &format!(
                r#"
const fs = require('node:fs');
test('worker {name}', async () => {{
 const before = process.cwd(); fs.mkdirSync('{name}'); process.chdir('{name}');
 await new Promise(resolve => setTimeout(resolve, 10));
 fs.writeFileSync('result.txt', '{name}');
 expect(fs.readFileSync('result.txt', 'utf8')).toBe('{name}');
 process.chdir(before);
}});
"#
            ),
        );
    }
    let run = turbo_test(
        &p.dir,
        &["--reporter", "json", "--environment", "node", "--jobs", "2"],
        &[],
    );
    let report = json_report(&run);
    assert_eq!(report["numPassedTests"], 2, "{}", run.all());
    assert_eq!(
        std::fs::read_to_string(p.path("a/result.txt")).unwrap(),
        "a"
    );
    assert_eq!(
        std::fs::read_to_string(p.path("b/result.txt")).unwrap(),
        "b"
    );
}

#[test]
fn vm_contexts_work_in_a_mixed_dom_project() {
    let p = Project::new("466-mixed-vm");
    p.with_esbuild();
    p.file("package.json", "{\"name\":\"issue-466-mixed\"}");
    for index in 0..8 {
        p.file(
            &format!("dom{index}.test.js"),
            "test('dom', () => expect(typeof document).toBe('object'));",
        );
    }
    p.file("node.test.cjs", "// @vitest-environment node\nconst vm = require('node:vm'); test('vm', () => expect(vm.runInNewContext('value + 1', { value: 2 })).toBe(3));");
    let run = turbo_test(&p.dir, &["--reporter", "json", "--jobs", "2"], &[]);
    let report = json_report(&run);
    assert_eq!(report["numPassedTests"], 9, "{}", run.all());
    assert_eq!(report["numFailedTests"], 0, "{}", run.all());
}

#[test]
fn glob_does_not_descend_into_unmatched_directories() {
    check(
        "466-glob-pruning",
        r#"
const fs = require('node:fs');
test('nonrecursive glob', () => {
 fs.mkdirSync('hidden-dir'); fs.chmodSync('hidden-dir', 0);
 try { expect(fs.globSync('*')).toContain('hidden-dir'); }
 finally { fs.chmodSync('hidden-dir', 0o700); }
});
"#,
        "node",
    );
}

#[test]
fn recursive_copy_rejects_dereferenced_symlink_cycles() {
    check(
        "466-copy-cycle",
        r#"
const fs = require('node:fs');
test('recursive copy detects cycles', () => {
 fs.mkdirSync('source'); fs.symlinkSync('.', 'source/loop');
 try { fs.cpSync('source', 'copy', {recursive:true, dereference:true}); throw Error('expected error'); }
 catch (error) { expect(error.code).toBe('ERR_FS_CP_EINVAL'); }
});
"#,
        "node",
    );
}

#[test]
fn recursive_watch_detects_nested_changes_and_abort_closes_it() {
    check(
        "466-watch-recursive",
        r#"
const fs = require('node:fs');
test('recursive watch and abort', async () => {
 fs.mkdirSync('watched/nested', {recursive:true});
 const controller = new AbortController();
 await new Promise((resolve, reject) => {
  const timer = setTimeout(() => { watcher.close(); reject(new Error('watch timed out')); }, 2000);
  const watcher = fs.watch('watched', {recursive:true, signal:controller.signal}, (event, name) => {
   if (name === null || String(name) !== 'nested/new.txt') return;
   try { expect(String(name)).toBe('nested/new.txt'); expect(['rename', 'change']).toContain(event); }
   catch (error) { clearTimeout(timer); watcher.close(); reject(error); return; }
   watcher.on('close', () => { clearTimeout(timer); resolve(); });
   controller.abort();
  });
  fs.writeFileSync('watched/nested/new.txt', 'created');
 });
});
"#,
        "node",
    );
}

#[test]
fn filesystem_watch_paces_os_deadlines_in_node_and_dom() {
    for framework in ["jest", "vitest"] {
        for environment in ["node", "jsdom"] {
            let p = Project::new(&format!("watch-pacing-{framework}-{environment}"));
            p.with_esbuild();
            p.file("package.json", "{}");
            p.file(&format!("{framework}.config.cjs"), "module.exports = {};");
            p.file(
                "watch.test.cjs",
                include_str!("data/compat-084/fs-watch-pacing.cjs"),
            );
            let run = turbo_test(
                &p.dir,
                &["--reporter", "json", "--environment", environment],
                &[],
            );
            let report = json_report(&run);
            assert_eq!(
                report["numPassedTests"],
                1,
                "{framework}/{environment}: {}",
                run.all()
            );
            assert_eq!(
                report["numFailedTests"],
                0,
                "{framework}/{environment}: {}",
                run.all()
            );
        }
    }
}
