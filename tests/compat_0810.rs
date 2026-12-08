//! Public Node contracts reported for the 0.8.10 release.
#![cfg(unix)]
mod common;
use common::{json_report, turbo_test, Project};

#[test]
fn node_contracts_and_nested_json() {
    let p = Project::new("node-contracts-0810");
    p.file(
        "jest.config.cjs",
        "module.exports = { testEnvironment: 'node' };",
    );
    p.file(
        "node_modules/vendors/package.json",
        r#"{"main":"index.cjs"}"#,
    );
    p.file("node_modules/vendors/vendors.json", r#"[{"name":"one"}]"#);
    p.file(
        "node_modules/vendors/index.cjs",
        "module.exports = require('./vendors.json').map(v => v.name);",
    );
    p.file("contracts.test.cjs", r#"
const crypto = require('node:crypto');
test('supported crypto names work and arrays are fresh', () => {
 expect(crypto.getHashes()).toEqual(['md5','sha1','sha256']);
 for (const hash of crypto.getHashes()) expect(crypto.createHash(hash).update('test').digest('hex')).toMatch(/^[a-f0-9]+$/);
 expect(crypto.getCiphers()).toEqual(['aes-256-gcm']);
 expect(crypto.getCurves()).toEqual(['prime256v1']);
 const names = crypto.getHashes(); names.pop(); expect(crypto.getHashes()).toHaveLength(3);
});
test.each(['node:http','node:https'])('%s Agent retains options', name => {
 const {Agent} = require(name);
 expect(new Agent({keepAlive:false}).keepAlive).toBe(false);
 expect(new Agent({keepAlive:true}).keepAlive).toBe(true);
 expect(new Agent().keepAlive).toBe(false);
});
test('nested JSON preserves array exports after reset', () => {
 jest.resetModules();
 expect(Array.isArray(require('vendors/vendors.json'))).toBe(true);
 expect(require('vendors')).toEqual(['one']);
});
test('native VM imports resolve and reject from filename', async () => {
 const vm = require('node:vm');
 const load = vm.compileFunction('return import(specifier)', ['specifier'], {filename:__filename, importModuleDynamically:vm.constants.USE_MAIN_CONTEXT_DEFAULT_LOADER});
 expect((await load('./real.mjs')).answer).toBe(42);
 await expect(load('./missing.mjs')).rejects.toThrow();
 expect(vm.compileFunction('return a+b',['a','b'])(2,3)).toBe(5);
 expect(()=>vm.compileFunction('return 1',['invalid)'])).toThrow();
 expect(()=>vm.compileFunction('return 1',[42])).toThrow();
 expect(()=>vm.compileFunction('}')).toThrow();
 expect(()=>vm.compileFunction('return 1',[],{filename:42})).toThrow();
});
test('stream consumers preserve bytes, split UTF8 and failures', async () => {
 const {Readable} = require('node:stream');
 const c = require('node:stream/consumers');
 expect(c).toBe(require('stream/consumers'));
 expect(await c.text(new ReadableStream({start(controller){controller.enqueue(new Uint8Array([111,107]));controller.close();}}))).toBe('ok');
 const source = () => Readable.from([Buffer.from([0xe2]),Buffer.from([0x82,0xac])]);
 expect(await c.text(source())).toBe('€');
 expect([...await c.buffer(source())]).toEqual([0xe2,0x82,0xac]);
 expect([...new Uint8Array(await c.arrayBuffer(source()))]).toEqual([0xe2,0x82,0xac]);
 expect(await (await c.blob(source())).text()).toBe('€');
 expect(await c.json(Readable.from(['{"a":', '42}']))).toEqual({a:42});
 await expect(c.json(Readable.from(['bad']))).rejects.toThrow();
 async function* bad() { yield Buffer.from('ok'); throw new Error('stream boom'); }
 await expect(c.text(bad())).rejects.toThrow('stream boom');
});
test('Console writes formatted output to supplied streams', () => {
 const {Writable} = require('node:stream');
 const mod = require('node:console');
 expect(mod).toBe(require('console'));
 const out=[], err=[];
 const stream = chunks => new Writable({write(chunk,enc,done){chunks.push(chunk.toString());done();}});
 const c = new mod.Console(stream(out), stream(err));
 c.log('hi %s', 'there'); c.error('bad');
 expect(out.join('')).toBe('hi there\n'); expect(err.join('')).toBe('bad\n');
});
"#);
    p.file("real.mjs", "export const answer = 42;");
    let run = turbo_test(&p.dir, &["--jobs", "1", "--reporter", "json"], &[]);
    assert_eq!(run.code, Some(0), "{}", run.all());
    assert_eq!(json_report(&run)["numPassedTests"], 7, "{}", run.all());
}

#[test]
fn global_hook_failures_exit_nonzero() {
    for hook in ["globalSetup", "globalTeardown"] {
        for body in [
            "throw new Error('hook boom')",
            "return Promise.reject(new Error('hook boom'))",
        ] {
            let p = Project::new("global-failure-0810");
            p.file(
                "jest.config.cjs",
                &format!("module.exports = {{testEnvironment:'node', {hook}:'./hook.cjs'}};"),
            );
            p.file(
                "hook.cjs",
                &format!("module.exports = () => {{ {body}; }};"),
            );
            p.file(
                "body.test.cjs",
                "test('body',()=>require('node:fs').writeFileSync(__dirname+'/ran','yes'));",
            );
            let run = turbo_test(&p.dir, &["--jobs", "1"], &[]);
            assert_eq!(run.code, Some(1), "{hook}: {}", run.all());
            assert!(run.all().contains("hook boom"), "{}", run.all());
            assert_eq!(p.path("ran").exists(), hook == "globalTeardown");
        }
    }
}

#[test]
fn real_ci_info_and_file_type_dependencies() {
    let p = Project::new("real-deps-0810");
    p.file(
        "jest.config.cjs",
        "module.exports = {testEnvironment:'node'};",
    );
    std::os::unix::fs::symlink(
        common::repo_root().join("node_modules"),
        p.path("node_modules"),
    )
    .unwrap();
    p.file(
        "real.test.cjs",
        r#"
test('ci-info uses its nested vendors JSON after reset', () => {
 jest.resetModules();
 expect(Array.isArray(require('ci-info/vendors.json'))).toBe(true);
 expect(() => require('ci-info')).not.toThrow();
 expect(Array.isArray(require('ci-info')._vendors)).toBe(true);
});
test('native VM loader runs real file-type and rejects a missing package', async () => {
 const {compileFunction,constants} = require('node:vm');
 const nativeImport = compileFunction('return import(specifier)', ['specifier'], {
  importModuleDynamically:constants.USE_MAIN_CONTEXT_DEFAULT_LOADER,filename:__filename
 });
 const {fileTypeFromBuffer} = await nativeImport('file-type');
 const bytes = Buffer.concat([Buffer.from('%PDF-1.7\n'),Buffer.alloc(1024)]);
 expect(await fileTypeFromBuffer(bytes)).toEqual({ext:'pdf',mime:'application/pdf'});
 await expect(nativeImport('missing-package-0810')).rejects.toThrow();
});
"#,
    );
    let run = turbo_test(&p.dir, &["--jobs", "1", "--reporter", "json"], &[]);
    assert_eq!(run.code, Some(0), "{}", run.all());
    assert_eq!(json_report(&run)["numPassedTests"], 2, "{}", run.all());
}

#[test]
fn unix_stream_paths_connect_exchange_half_close_and_cleanup() {
    let p = Project::new("unix-0810");
    p.file(
        "jest.config.cjs",
        "module.exports = {testEnvironment:'node'};",
    );
    p.file("unix.test.cjs", r#"
const net = require('node:net');
const fs = require('node:fs');
test.each([false,true])('Unix stream path option %s', async object => {
 const path = '/tmp/tt-0810-' + process.pid + '-' + Number(object) + '.sock';
 const server = net.createServer(socket => {
  socket.setNoDelay(true); socket.setKeepAlive(true);
  socket.on('data', data => socket.write(Buffer.from(data.toString().toUpperCase())));
  socket.on('end', () => socket.end());
 });
 try {
  await new Promise((resolve,reject) => {server.once('error',reject); server.listen(path,resolve);});
  expect(server.address()).toBe(path);
  const received = await new Promise((resolve,reject) => {
   const socket = net.connect(object ? {path} : path);
   const chunks=[];
   socket.on('connect', () => socket.end('hello'));
   socket.on('data', data => chunks.push(data));
   socket.on('error',reject);
   socket.on('end',()=>resolve(Buffer.concat(chunks).toString()));
  });
  expect(received).toBe('HELLO');
 } finally { await new Promise(resolve => server.close(resolve)); }
 expect(fs.existsSync(path)).toBe(false);
});
test('missing Unix path emits ENOENT', async () => {
 const error = await new Promise(resolve => net.connect('/tmp/tt-missing-0810.sock').on('error',resolve));
 expect(error.code).toBe('ENOENT');
});
"#);
    let run = turbo_test(&p.dir, &["--jobs", "1", "--reporter", "json"], &[]);
    assert_eq!(run.code, Some(0), "{}", run.all());
    assert_eq!(json_report(&run)["numPassedTests"], 3, "{}", run.all());
}

#[test]
fn byte_fast_paths_and_fallbacks_preserve_node_contracts() {
    let p = Project::new("fast-bytes-0810");
    p.file(
        "jest.config.cjs",
        "module.exports = {testEnvironment:'node'};",
    );
    p.file("bytes.test.cjs", r#"
test('hot integer reads and writes preserve endian and signed values', () => {
 const b = Buffer.from(new ArrayBuffer(16));
 for (let i=0;i<40000;i++) {
  b.writeUInt32LE(i,1); expect(b.readUInt32LE(1)).toBe(i);
  b.writeInt32BE(-i,5); expect(b.readInt32BE(5)).toBe(-i || 0);
 }
 for (const size of [1,2,3,4,5,6]) {
  const value = 2 ** (8*size) - 1;
  b.writeUIntLE(value,0,size); expect(b.readUIntLE(0,size)).toBe(value);
  b.writeUIntBE(value,0,size); expect(b.readUIntBE(0,size)).toBe(value);
 }
 const small=Buffer.alloc(4); small.writeInt32LE(-123); expect(small.readInt32LE()).toBe(-123);
 expect(()=>b.readUInt32LE(14)).toThrow(); expect(()=>b.writeUInt32LE(-1)).toThrow();
 b.writeUInt32LE(NaN,0); expect(b.readUInt32LE(0)).toBe(0);
});
test('hot compare, equals, ranged compare and deep equality', () => {
 const a=Buffer.from(new ArrayBuffer(128)), b=Buffer.from(new ArrayBuffer(128));
 a.fill(7); b.fill(7);
 expect(require('node:util').isDeepStrictEqual(a,b)).toBe(true);
 for(let i=0;i<40000;i++) { expect(Buffer.compare(a,b)).toBe(0); expect(a.equals(b)).toBe(true); }
 b[127]=8; expect(require('node:util').isDeepStrictEqual(a,b)).toBe(false); expect(Buffer.compare(a,b)).toBe(-1); expect(Buffer.compare(b,a)).toBe(1);
 expect(a.compare(b,0,20,0,20)).toBe(0); expect(a.subarray(5,9)).toEqual(b.subarray(5,9));
 expect(new Float64Array([NaN,-0])).toStrictEqual(new Float64Array([NaN,-0]));
 expect(new Float64Array([0])).not.toStrictEqual(new Float64Array([-0]));
 const shared=Buffer.from(new SharedArrayBuffer(8)); shared.writeUInt32LE(42); expect(shared.readUInt32LE()).toBe(42);
 expect(shared.equals(Buffer.from(shared))).toBe(true);
 expect(Buffer.alloc(0).equals(Buffer.alloc(0))).toBe(true);
});
test('ASCII encodeInto and Unicode, short and on-heap fallbacks', () => {
 const encoder=new TextEncoder(), out=new Uint8Array(new ArrayBuffer(32));
 for(let i=0;i<40000;i++) expect(encoder.encodeInto('hello',out)).toEqual({read:5,written:5});
 expect([...out.subarray(0,5)]).toEqual([104,101,108,108,111]);
 for(const source of ['é','€','😀','a😀b','\ud800']) {
  const dest=new Uint8Array(32); const result=encoder.encodeInto(source,dest);
  expect([...dest.subarray(0,result.written)]).toEqual([...encoder.encode(source)]);
 }
 expect(encoder.encodeInto('hello',new Uint8Array(2))).toEqual({read:2,written:2});
 expect(encoder.encodeInto('€',new Uint8Array(2))).toEqual({read:0,written:0});
 expect(encoder.encodeInto('abc',new Uint8Array(8))).toEqual({read:3,written:3});
});
"#);
    for enabled in ["0", "1"] {
        let run = turbo_test(
            &p.dir,
            &["--jobs", "1", "--reporter", "json"],
            &[("TURBO_FAST_BYTES", enabled)],
        );
        assert_eq!(run.code, Some(0), "fast={enabled}: {}", run.all());
        assert_eq!(json_report(&run)["numPassedTests"], 3, "{}", run.all());
    }
}

#[test]
fn computed_mapper_warns_and_literal_entries_still_resolve() {
    let p = Project::new("mapper-0810");
    p.file("jest.config.cjs", "module.exports = {testEnvironment:'node',moduleNameMapper:{'^mapped$':'<rootDir>/value.cjs', ...more}};");
    p.file("value.cjs", "module.exports = 42;");
    p.file(
        "mapper.test.cjs",
        "test('literal mapping',()=>expect(require('mapped')).toBe(42));",
    );
    let run = turbo_test(&p.dir, &["--jobs", "1"], &[]);
    assert_eq!(run.code, Some(0), "{}", run.all());
    assert!(
        run.stderr.contains("WARNING: incomplete moduleNameMapper"),
        "{}",
        run.all()
    );
}

#[test]
fn http_socket_path_matches_a_real_node_client() {
    use std::io::{Read, Write};
    use std::os::unix::net::UnixListener;
    use std::time::{Duration, Instant};
    let p = Project::new("http-unix-0810");
    let socket_path = format!("/tmp/tt-http-0810-{}.sock", std::process::id());
    let listener = UnixListener::bind(&socket_path).unwrap();
    listener.set_nonblocking(true).unwrap();
    let server = std::thread::spawn(move || {
        let mut requests = Vec::new();
        let deadline = Instant::now() + Duration::from_secs(10);
        while requests.len() < 2 && Instant::now() < deadline {
            match listener.accept() {
                Ok((mut socket, _)) => {
                    socket.set_nonblocking(false).unwrap();
                    socket
                        .set_read_timeout(Some(Duration::from_secs(2)))
                        .unwrap();
                    let mut request = Vec::new();
                    let mut bytes = [0u8; 1024];
                    while !request.windows(4).any(|window| window == b"\r\n\r\n") {
                        let count = socket.read(&mut bytes).unwrap();
                        assert!(count > 0);
                        request.extend_from_slice(&bytes[..count]);
                    }
                    socket
                        .write_all(
                            b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok",
                        )
                        .unwrap();
                    requests.push(String::from_utf8(request).unwrap());
                }
                Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                    std::thread::sleep(Duration::from_millis(2))
                }
                Err(error) => panic!("Unix listener: {error}"),
            }
        }
        requests
    });
    p.file(
        "jest.config.cjs",
        "module.exports = {testEnvironment:'node'};",
    );
    p.file(
        "client.cjs",
        &format!(
            r#"
module.exports = () => new Promise((resolve,reject) => {{
 const request = require('node:http').get({{socketPath:{},path:'/ping'}}, response => {{
  const chunks=[]; response.on('data',chunk=>chunks.push(chunk));
  response.on('end',()=>resolve(Buffer.concat(chunks).toString())); response.on('error',reject);
 }});
 request.on('error',reject);
}});
"#,
            serde_json::to_string(&socket_path).unwrap()
        ),
    );
    p.file(
        "http.test.cjs",
        "test('HTTP Unix socket',async()=>expect(await require('./client.cjs')()).toBe('ok'));",
    );
    let node = common::run_exe("node", &p.dir, &["-e", "require('./client.cjs')().then(value=>require('node:assert/strict').equal(value,'ok'))"], &[]);
    let run = turbo_test(&p.dir, &["--jobs", "1"], &[]);
    let requests = server.join();
    std::fs::remove_file(socket_path).unwrap();
    let requests =
        requests.unwrap_or_else(|_| panic!("Node: {}\nTurbo: {}", node.all(), run.all()));
    assert_eq!(node.code, Some(0), "{}", node.all());
    assert_eq!(run.code, Some(0), "{}", run.all());
    assert_eq!(requests.len(), 2);
    for request in requests {
        assert!(request.starts_with("GET /ping HTTP/1.1\r\n"), "{request}");
    }
}

#[test]
fn native_profile_console_and_json_use_native_process_and_parser() {
    let p = Project::new("native-console-json-audit");
    p.file("value.json", "{\"ok\":true}");
    p.file("one.test.cjs", r#"
const {Console}=require('node:console');
const {Writable}=require('node:stream');
test('native Console uses live process hooks',()=>{
 const out=[],warnings=[];const stream=new Writable({write(c,e,cb){out.push(c.toString());cb();}});stream.isTTY=true;
 const c=new Console(stream);const previous=process.emitWarning,term=process.env.TERM;
 try{process.emitWarning=x=>warnings.push(x);c.countReset();c.timeLog();c.timeEnd();c.time();c.time();c.timeEnd();process.env.TERM='dumb';c.clear();process.env.TERM='xterm';c.clear();}
 finally{process.emitWarning=previous;if(term===undefined)delete process.env.TERM;else process.env.TERM=term;}
 expect(warnings.length).toBe(4);expect(out.join('')).toContain('\x1b[1;1H\x1b[0J');
});
test('VM rejects invalid extension entries without a V8 abort',()=>{
 const vm=require('node:vm');
 for(const value of [null,42,'text']) expect(()=>vm.compileFunction('return 42',[],{contextExtensions:[value]})).toThrow(TypeError);
});
test('native JSON parser is not a guest spy',()=>{
 const parse=JSON.parse;let data;
 try{JSON.parse=()=>{throw new Error('guest parser');};data=require('./value.json');}
 finally{JSON.parse=parse;}
 expect(data).toEqual({ok:true});
});
"#);
    let run = turbo_test(&p.dir, &["--jobs", "1", "--reporter", "json"], &[]);
    assert_eq!(run.code, Some(0), "{}", run.all());
    assert_eq!(json_report(&run)["numPassedTests"], 3, "{}", run.all());
}
