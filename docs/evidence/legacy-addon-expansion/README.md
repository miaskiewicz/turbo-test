# Expanded legacy-addon acceptance (v0.8.8 candidate)

The bridge remains opt-in. The native runner was built with Rust 1.99, one V8 158,
and the existing turbo-dom 9e34ed08 graph. These are correctness results, not timings
or a claim that arbitrary native addons are supported.

## Executed on macOS ARM64

- Actual rebuilt runner: async acceptance 9/9 Node and 9/9 DOM, including real
  libxmljs2 SAX callbacks, reentry, Promise returns, primitive errors, fake timers,
  cancellation isolation, worker death and recovery.
- Reused isolate: 2/2 across files, with no retry. A pending Promise from the first
  file settles after the next file resets guest timers.
- Actual object acceptance: 16/16 Node/DOM; 4,100 register/release cycles pass.
  The earlier runner failed after 4,096: invalidation retained inactive map slots.
- Genuine NAN C++ addon (not Node-API): 4/4 through the final rebuilt runner.
- Production transport/source harness: 24/24, including TCP framing/authentication,
  private temporary source cleanup and guest source parsing.
- Launcher regression suite against the rebuilt binary: 101/101.
- Combined helper regressions: 45 passed, two optional native-fixture cases skipped;
  the object agent separately ran all 25 object controls with both native fixtures.
- Full Rust library suite: 744/744.
- Committed Rust runner integration tests: 7/7 (bridge 2, objects 2, module selection 3).
- Strict release Clippy, formatting and Rust/JS cyclomatic complexity <= 7 passed.

The Unix worker-exit regression failed with a blocking fs.read on its protocol pipe.
Using a pollable socket reader fixes Node worker-thread teardown: the actual crash
case now completes in about 80 ms, rather than its ten-second request deadline.

Reproduce the portable controls with `npm test` and
`cargo test --locked --manifest-path tests/legacy-addon-platform/Cargo.toml`.
The real NAN fixture and its build/oracle/consumer commands live in
`tests/data/legacy_native_fixture`. `tests/legacy_addon_async_runner.cjs` accepts
an absolute runner path and Chai path; `TT_ASYNC_ENV=jsdom` selects DOM mode,
`TT_ASYNC_LIBXML` supplies an installed real libxmljs2 package, and
`TT_ASYNC_REUSE=1 TURBO_REUSE_ISOLATE=1` selects cross-file reuse.

Windows producer SDK evidence does not establish consumer acceptance. The dedicated
Windows consumer workflow must build this runner and pass the genuine addon tests
before #470 can be declared complete. Linux coverage and the broader Rust gates
remain separate checks; the focused results above do not establish their coverage.

Final lifecycle review also reproduced a released pending-Promise observer leak.
The fix rejects that observer with ERR_BRIDGE_RELEASED, frees its pending slot,
and preserves independent work and failed-release behavior. Three targeted controls
and the rebuilt Node/DOM suites pass. Portable controls also cover missing Node,
concurrent production workers and unsupported old handshake diagnostics.
