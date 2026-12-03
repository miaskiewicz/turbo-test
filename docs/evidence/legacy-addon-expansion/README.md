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
- Production transport/source harness on macOS: 24/24 (11 Unix-only plus 13 portable), including TCP framing/authentication,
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

## Native Windows consumer evidence

[Run 46512324672, consumer job 142178644980](https://github.com/miaskiewicz/turbo-test/actions/runs/46512324672/job/142178644980)
passed at `91a2098564e878154b020f937f6ea17d2fdfec5a`: verified SDK/source generation,
one-V8 release build, genuine NAN Node oracle 7/7 (including actual ABI mismatch),
and actual turbo-test bridge consumer 4/4. Its production Windows transport job passed 10/10 portable controls; Unix-only tests
are excluded on Windows.
The producer SDK identity and checksum guards were preserved; configuring LF checkout
before source retrieval fixed the initial generated-tree mismatch.

The later Promise observer-release fix is independently validated on macOS above.
[Follow-up run 46514076809](https://github.com/miaskiewicz/turbo-test/actions/runs/46514076809)
passed source `f518ac1`: verified SDK/source generation, one-V8 release build,
genuine NAN oracle 7/7, actual addon consumer 4/4, async Node 8/8, async DOM 8/8,
cross-file reuse 2/2 (reuse only, no retry), and 13/13 Windows-portable controls.
The macOS harness additionally runs 11 Unix-only controls, for 24 total.
The optional real libxmljs2 case was exercised on macOS (9/9 each), not installed
in this Windows fixture (8/8 each).
Linux coverage remains a separate gate; these focused results do not establish its floor.

Final lifecycle review also reproduced a released pending-Promise observer leak.
The fix rejects that observer with ERR_BRIDGE_RELEASED, frees its pending slot,
and preserves independent work and failed-release behavior. Three targeted controls
and the rebuilt Node/DOM suites pass. Portable controls also cover missing Node,
concurrent production workers and unsupported old handshake diagnostics.
