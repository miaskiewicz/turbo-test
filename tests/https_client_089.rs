//! Native Node-only TLS client controls against a real Node TLS server.
#![cfg(unix)]
mod common;
use common::{json_report, turbo_test, Project};
use std::io::{BufRead, BufReader};
use std::process::{Child, Command, Stdio};
struct Server(Child, std::path::PathBuf);
impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
        let _ = std::fs::remove_dir_all(&self.1);
    }
}
fn server() -> (Server, String) {
    server_with_protocol("TLSv1.3")
}
fn server_with_protocol(protocol: &str) -> (Server, String) {
    let script = common::repo_root().join("tests/data/https-089/server.cjs");
    let directory = fixture_directory(
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos(),
    );
    let mut child = Command::new("node")
        .env("TT_HTTPS_FIXTURE_DIR", &directory)
        .env("TT_HTTPS_FIXTURE_PROTOCOL", protocol)
        .arg(script)
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut port = String::new();
    BufReader::new(child.stdout.take().unwrap())
        .read_line(&mut port)
        .unwrap();
    assert!(port.trim().parse::<u16>().unwrap() > 0);
    (Server(child, directory), port.trim().to_owned())
}
fn fixture_directory(timestamp: u128) -> std::path::PathBuf {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static SEQUENCE: AtomicUsize = AtomicUsize::new(0);
    let sequence = SEQUENCE.fetch_add(1, Ordering::Relaxed);
    std::env::temp_dir().join(format!(
        "tt-tls-{}-{timestamp}-{sequence}",
        std::process::id()
    ))
}
#[test]
fn tls_server_directories_stay_unique_when_the_wall_clock_does_not_move() {
    let names: std::collections::HashSet<_> = (0..128).map(|_| fixture_directory(17)).collect();
    assert_eq!(names.len(), 128);
}
#[test]
fn tls12_verifies_handshake_signatures_when_certificate_checks_are_opted_out() {
    let (_server, port) = server_with_protocol("TLSv1.2");
    let p = Project::new("https-tls12-signature");
    p.file(
        "jest.config.cjs",
        "module.exports = { testEnvironment: 'node' };",
    );
    p.file(
        "signature.test.cjs",
        r#"const https = require('node:https');
        test('TLS 1.2 still verifies the signed handshake', async () => {
          const result = await new Promise((resolve, reject) => {
            https.get('https://localhost:' + process.env.TEST_HTTPS_PORT + '/stream',
              {ca:[], rejectUnauthorized:false}, response => {
                const chunks=[];
                response.on('data', chunk => chunks.push(chunk));
                response.on('error', reject);
                response.on('end', () => resolve({status:response.statusCode,
                  encrypted:response.socket.encrypted, body:Buffer.concat(chunks).toString()}));
              }).on('error', reject);
          });
          expect(result).toEqual({status:201, encrypted:true, body:'hello:secure'});
        });"#,
    );
    let run = turbo_test(
        &p.dir,
        &["--jobs", "1", "--reporter", "json"],
        &[("TEST_HTTPS_PORT", &port)],
    );
    assert_eq!(run.code, Some(0), "{}", run.all());
    assert_eq!(json_report(&run)["numPassedTests"], 1, "{}", run.all());
}
#[test]
fn node_https_verified_streaming_and_errors() {
    let (_server, port) = server();
    let p = Project::new("https-089");
    p.file(
        "jest.config.cjs",
        "module.exports = { testEnvironment: 'node' };",
    );
    p.file("https.test.cjs", include_str!("data/https-089/client.cjs"));
    let ca = _server.1.join("ca.pem");
    let run = turbo_test(
        &p.dir,
        &["--jobs", "1", "--reporter", "json"],
        &[
            ("TEST_HTTPS_PORT", &port),
            ("TEST_HTTPS_CA", ca.to_str().unwrap()),
        ],
    );
    assert_eq!(run.code, Some(0), "{}", run.all());
    assert_eq!(json_report(&run)["numPassedTests"], 9, "{}", run.all());
}
#[test]
fn dom_environment_cannot_start_an_https_client() {
    let p = Project::new("https-dom-boundary-089");
    p.file(
        "vitest.config.cjs",
        "module.exports = { test: { environment: 'jsdom' } };",
    );
    p.file("boundary.test.cjs","test('node only',()=>{expect(()=>require('node:https').get('https://localhost')).toThrow(/Node.*environment/);globalThis.__ttEnvName='node';expect(JSON.parse(globalThis.__ttHttp('connect',JSON.stringify({tls:true,host:'localhost',port:443}))).error.code).toBe('ERR_HTTPS_NODE_ENV_ONLY')});");
    let run = turbo_test(&p.dir, &["--reporter", "json"], &[]);
    assert_eq!(run.code, Some(0), "{}", run.all());
}

#[test]
fn legacy_url_format_matches_node_redirect_options() {
    let p = Project::new("url-format-089");
    p.file(
        "jest.config.cjs",
        "module.exports = { testEnvironment: 'node' };",
    );
    p.file(
        "format.test.cjs",
        include_str!("data/https-089/url-format.cjs"),
    );
    let run = turbo_test(&p.dir, &["--reporter", "json"], &[]);
    assert_eq!(run.code, Some(0), "{}", run.all());
    assert_eq!(json_report(&run)["numPassedTests"], 3, "{}", run.all());
}

#[test]
fn real_mongo_downloader_streams_fresh_archive_and_checks_md5_over_tls() {
    let (_server, port) = server();
    let p = Project::new("mongo-https-download-089");
    p.with_esbuild();
    p.file(
        "jest.config.cjs",
        "module.exports = { testEnvironment: 'node' };",
    );
    p.file(
        "download.test.cjs",
        include_str!("data/https-089/download.cjs"),
    );
    let ca = _server.1.join("ca.pem");
    let module = common::repo_root()
        .join("node_modules/mongodb-memory-server-core/lib/util/MongoBinaryDownload.js");
    let redirect = common::repo_root().join("node_modules/follow-redirects");
    let run = turbo_test(
        &p.dir,
        &["--jobs", "1", "--reporter", "json"],
        &[
            ("TEST_HTTPS_PORT", &port),
            ("NODE_EXTRA_CA_CERTS", ca.to_str().unwrap()),
            ("TEST_HTTPS_CA", ca.to_str().unwrap()),
            ("TEST_MONGODB_DOWNLOAD_MODULE", module.to_str().unwrap()),
            ("TEST_REDIRECT_MODULE", redirect.to_str().unwrap()),
            ("npm_config_strict_ssl", "true"),
        ],
    );
    assert_eq!(run.code, Some(0), "{}", run.all());
    assert_eq!(json_report(&run)["numPassedTests"], 2, "{}", run.all());
}

#[test]
fn unsupported_node_tls_options_fail_before_creating_a_connection() {
    let p = Project::new("https-options-089");
    p.file(
        "jest.config.cjs",
        "module.exports = { testEnvironment: 'node' };",
    );
    p.file("options.test.cjs", r#"const https=require('node:https');
      test('unsupported client credentials fail explicitly',()=>{
        expect(()=>https.request('https://localhost',{cert:'not-a-client-certificate'})).toThrow(/cert.*not supported/);
        expect(()=>https.get('https://localhost',{ca:[42]})).toThrow(TypeError);
      });"#);
    let run = turbo_test(&p.dir, &["--reporter", "json"], &[]);
    assert_eq!(run.code, Some(0), "{}", run.all());
}

#[test]
fn https_urls_without_a_port_connect_to_443_and_omit_it_from_host() {
    let p = Project::new("https-default-port-089");
    p.file(
        "jest.config.cjs",
        "module.exports = { testEnvironment: 'node' };",
    );
    p.file("port.test.cjs", r#"const https=require('node:https');
    test('HTTPS default port',async()=>{
      const original=globalThis.__ttHttp;let connect;
      globalThis.__ttHttp=(operation,args)=>{
        if(operation==='connect'){connect=JSON.parse(args);return JSON.stringify({error:{code:'PROBE_CONNECT',message:'probe'}});}
        return original(operation,args);
      };
      try {
        await new Promise(resolve=>{
          const request=https.request('https://localhost');
          expect(request.getHeader('host')).toBe('localhost');
          request.on('error',error=>{expect(error.code).toBe('PROBE_CONNECT');resolve();});
          request.end();
        });
        expect(connect.port).toBe(443);expect(connect.tls).toBe(true);
        const http=require('node:http');
        const cases=[
          [https,'https://[::1]','[::1]',443,'[::1]',true],
          [https,'https://[::1]:8443','[::1]:8443',8443,'[::1]',true],
          [https,{hostname:'::1',port:443},'[::1]',443,'::1',true],
          [http,'http://[::1]','[::1]',80,'[::1]',false],
          [http,'http://[::1]:8080','[::1]:8080',8080,'[::1]',false],
        ];
        for(const [client,input,host,port,hostname,tls] of cases){
          await new Promise(resolve=>{
            const request=client.request(input);
            expect(request.getHeader('host')).toBe(host);
            request.on('error',error=>{expect(error.code).toBe('PROBE_CONNECT');resolve();});
            request.end();
          });
          expect(connect.port).toBe(port);expect(connect.tls===true).toBe(tls);
          expect(connect.host).toBe(hostname);
        }
      } finally {globalThis.__ttHttp=original;}
    });"#);
    let run = turbo_test(&p.dir, &["--reporter", "json"], &[]);
    assert_eq!(run.code, Some(0), "{}", run.all());
}

#[test]
fn large_https_responses_yield_to_guest_callbacks_between_read_batches() {
    let (_server, port) = server();
    let p = Project::new("https-read-budget-089");
    p.file(
        "jest.config.cjs",
        "module.exports = { testEnvironment: 'node' };",
    );
    p.file("budget.test.cjs", include_str!("data/https-089/budget.cjs"));
    let ca = _server.1.join("ca.pem");
    let run = turbo_test(
        &p.dir,
        &["--jobs", "1", "--reporter", "json"],
        &[
            ("TEST_HTTPS_PORT", &port),
            ("TEST_HTTPS_CA", ca.to_str().unwrap()),
        ],
    );
    assert_eq!(run.code, Some(0), "{}", run.all());
}
