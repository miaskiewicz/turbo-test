#![cfg(unix)]
mod common;
use common::{json_report, turbo_test, Project};

#[test]
fn fallback_deep_and_socket_reset_in_two_reused_files() {
    let p = Project::new("plugin-deep-ws-reuse");
    p.file("package.json", r#"{"type":"module"}"#);
    p.file(
        "vitest.config.js",
        "export default {test:{environment:'node',isolate:false}};",
    );
    for name in ["first", "second"] {
        p.file(
            &format!("{name}.test.js"),
            r#"
import {expect, test} from 'vitest';
import {mockDeep, mockReset, anyString} from 'vitest-mock-extended';
import WS from 'vitest-websocket-mock';
test('deep fallback async arguments and reset', async()=>{
 const m=mockDeep();m.nested.load.calledWith(anyString()).mockResolvedValue(7);
 expect(await m.nested.load('x')).toBe(7);
 expect(m.nested.load(42)).toBeUndefined();
 mockReset(m);expect(m.nested.load('x')).toBeUndefined();
 expect(m.nested.load).toHaveBeenCalledTimes(1);
});
test('socket fallback clean and reconnect',async()=>{
 const s=new WS('ws://localhost:17465');
 try {
  const c=new WebSocket('ws://localhost:17465');await s.connected;
  c.send('hello');await expect(s).toReceiveMessage('hello');
  c.close();await s.closed;
 } finally {WS.clean();}
});
"#,
        );
    }
    let run = turbo_test(
        &p.dir,
        &["--reporter", "json", "--jobs", "1"],
        &[
            ("TURBO_MOCK_EXTENDED", "1"),
            ("TURBO_WEBSOCKET_MOCK", "1"),
            ("TURBO_REUSE_ISOLATE", "1"),
        ],
    );
    let report = json_report(&run);
    assert_eq!(run.code, Some(0), "{}", run.all());
    assert_eq!(report["numPassedTests"], 4, "{}", run.all());
}
