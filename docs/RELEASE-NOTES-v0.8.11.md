# v0.8.11 release notes — unreleased candidate

**Feature-frozen release candidate.** All public manifest/lock roots are 0.8.11.
Local builds and all five app suites pass. No further features are planned here.
DOM 0.8.11 is published. Its actual crate bytes and registry checksums are verified;
clean registry build acceptance and required release CI/platform gates remain. See [local readiness](evidence/release-0.8.11-ready.json).

This branch adds explicit compatibility modes for issues #489–#505 and adopts the
turbo-dom 0.8.11 host contract. These notes describe local release work, not a
published package. The package, Cargo and root lock versions are **0.8.11**. Existing defaults stay in place; finding an
installed plugin never turns on a new compatibility mode.

## Choose only the modes your suite needs

| Issue | Explicit opt-in | Scope and detailed guide |
| --- | --- | --- |
| #489 | `TURBO_JEST_DOM=1` | Pinned real jest-dom 8.0.0 matchers; [matchers](PLUGIN-MATCHERS.md). |
| #490 | `TURBO_JEST_EXTENDED=1` | Pinned real jest-extended 7.0.0 matchers; [matchers](PLUGIN-MATCHERS.md). |
| #491 | `TURBO_REPORTER_COMPAT=1` | Native Jest-compatible JUnit output via `--reporter junit` or `jest-junit`; [reporters](PLUGIN-REPORTERS.md). |
| #492 | `TURBO_TS_JEST_COMPAT=1` | Selected Jest config evaluation and real installed ts-jest path helper; [transforms](compat/TRANSFORM-PLUGINS.md). |
| #493 | `TURBO_FETCH_MOCK=1` | Missing-package real fetch mock bundles and strict Node Response construction; [mock adapters](PLUGIN-MOCKS.md). |
| #494 | `TURBO_CANVAS_MOCK=1` | Canvas spies and event/path records over the real SDK context; [canvas](PLUGIN-CANVAS-MOCK.md). |
| #495 | `TURBO_STORAGE_MOCK=1` | Missing-package jest-localstorage-mock 2.4.26 bundle; [mock adapters](PLUGIN-MOCKS.md). |
| #496 | `TURBO_DATE_MOCK=1` | Missing-package jest-date-mock 1.0.10 bundle; [mock adapters](PLUGIN-MOCKS.md). |
| #497 | `TURBO_AXE=1` | jest-axe/vitest-axe adapters using a genuine installed axe-core engine; [accessibility](PLUGIN-AXE.md). |
| #498 | `TURBO_EMOTION=1` | Real Emotion 11.14.2 matchers; `TURBO_EMOTION_SNAPSHOTS=1` also adds its automatic serializer; [matchers](PLUGIN-MATCHERS.md). |
| #499 | `TURBO_REPORTER_COMPAT=1` | `--reporter html`/`jest-html-reporters` or `silent`/`jest-silent-reporter`; [reporters](PLUGIN-REPORTERS.md). |
| #500 | `TURBO_SERIALIZER_COMPAT=html,react,vue` | Selected real installed HTML, React and Vue serializers; [serializers](PLUGIN-VUE-SERIALIZERS.md). |
| #501 | `TURBO_VITE_COMPAT=1` | Explicit React JSX options and TypeScript project paths; [transforms](compat/TRANSFORM-PLUGINS.md). |
| #502 | `TURBO_VUE=1 TURBO_VUE_COMPAT=1` | Real Vue compiler, external blocks, preprocessors and CSS modules; [Vue](PLUGIN-VUE-SERIALIZERS.md). |
| #503 | `TURBO_SVGR=1` | Real installed SVGR transform with validated `TURBO_SVGR_OPTIONS`; [SVGR](SVGR-COMPAT.md). |
| #504 | `TURBO_MOCK_EXTENDED=1` | Missing-package vitest-mock-extended 6.0.1 bundle and shipped adapted types; [deep mocks](PLUGIN-DEEP-WEBSOCKET.md). |
| #505 | `TURBO_WEBSOCKET_MOCK=1` | Missing-package vitest-websocket-mock 0.8.0 and mock-socket bundle; [WebSocket mocks](PLUGIN-DEEP-WEBSOCKET.md). |

For example, run a DOM suite with real upstream matchers, or select a native HTML
report without loading an external reporter class:

```sh
TURBO_JEST_DOM=1 TURBO_JEST_EXTENDED=1 npx turbo-test --environment turbo-dom
TURBO_REPORTER_COMPAT=1 npx turbo-test --reporter html --outputFile reports/tests.html
TURBO_VITE_COMPAT=1 TURBO_REACT_OPTIONS='{"jsxRuntime":"classic","jsxFactory":"h","jsxFragment":"Fragment"}' npx turbo-test
```

Missing-package bundles preserve normal installed-package and alias priority.
They are pinned upstream implementations, not success stubs. The fetch bundles
pin jest-fetch-mock 4.2.0, vitest-fetch-mock 0.4.5 and @fetch-mock/vitest 0.2.18.
Matcher flags explicitly install pinned matchers even when no project package is
installed; setup files can replace them afterward. Reporters and transform modes
are bounded native equivalents, not arbitrary plugin execution. Serializers,
SVGR, Vue compilers/preprocessors, TypeScript and axe-core need the real project
dependencies described in their guides.

Read each flag's accepted values and option list. Unsupported options fail clearly
within the enabled mode. No full Babel/SWC checker pipeline, Vite hook lifecycle,
reporter class loader, browser canvas rasterizer or real WebSocket transport is
added. Date mocks do not advance timers. Reused isolates share imported mock state;
use upstream cleanup/reset calls. Storage mock quirks, including reserved `key`
errors, follow upstream rather than browser Storage. Do not combine automatic
Emotion snapshots with manually registering the same serializer.

## turbo-dom host integration

The runner now keeps Node `node:worker_threads` MessageChannel/MessagePort classes
separate from browser globals. It activates the owning DOM isolate state at JS
execution/poll boundaries, including fresh retries alongside a reused isolate.
It also sets the test URL before guest code runs; turbo-dom itself now starts at
`about:blank`. These are runner host-contract fixes, not DOM behavior shims.

The release graph now uses the four published DOM-family 0.8.11 crates, including
the Screen fix used by real axe integration and the later canvas/touch corrections.
The [published registry receipt](evidence/published-dom-0.8.11.json) records actual
downloaded archive bytes, checksums and VCS identities. It replaces the earlier
private archive-source graph without changing dependency names or versions.
The single V8 158 graph and verified SDK remain required. Earlier local evidence
keeps producer `4ad6519a211d9ac2b7e0b31e2d207eead64fe99d` and its original hashes.

## Verification status and release gates

The final Rust package pin `4ad6519a211d9ac2b7e0b31e2d207eead64fe99d` passes
an ordinary locked release build with two jobs and the verified V8 SDK. The new
binary reports `turbo-test/0.8.11`. The [build-only receipt](evidence/final-dom-0.8.11-build.json)
records all six actual archive hashes, source identity, command, SDK and binary
hashes. No suites or coverage were rerun for this repin; the earlier checks below
retain their recorded producer/source identities. This build does not claim final
producer CI, registry publication or complete platform acceptance. The old 811
ordinary/staged binary bytes remain saved; the previous1729binary and
[build receipt](evidence/final-dom-0.8.11-1729-build.json) are retained too. Perf assets are unchanged.

A separate follow-up on the final `4ad6519a2` pin runs all five kept app suites with
the actual new binary: **95,375 passed, zero failures, six unchanged skips**,
across 5,045 files. All test processes exit 0; no app assertions or input source
changed. The retained Flux historical-title flag is reviewed separately (calendar
values/internal stack offsets only). See the [app correctness receipt](evidence/final-app-suites-0.8.11.md).
This does not repeat the native runner Rust suite or coverage gate.

The earlier 811 archive candidate passed a fresh ordinary release build and
normalized Cargo package verification against the verified local packages.
The complete locked Rust run covered 234 target summaries: 1,910 tests passed;
its only failure was the real-jsdom FileReader oracle reading state after a fixed
30ms delay. The fixture now waits for `loadend` with a bounded watchdog, and its
recompiled focused harness passes. Codec/state assertions are unchanged.

Fresh local Node checks pass 249 primary tests and 52 legacy tests, with two known
legacy skips. The nine native DOM fixtures pass all 52 tests; native Vue checks
pass 38. Four genuine axe runs pass installed/fallback Jest and Vitest paths,
without screen injection or engine substitution. All nine pinned plugin oracle
commands and the real Vue oracle pass. Clean npm 10/11 lock installs, formatting,
Clippy with warnings denied, both complexity limits of 7 and the one-V8 guard pass.
The npm payload includes the adapted types and full bundled license notices.

The [local release receipt](evidence/release-0.8.11-local.json) keeps exact archive,
SDK, source, binary and command identities, including the original red runs.
At the time of that historical receipt, all four DOM 0.8.11 API requests returned
404. They are now published and downloaded checksum verification passes. Registry
builds, four-platform artifacts, the strict npm pack check and Linux 99.75%
whole-project coverage remain separate final release gates. The earlier local
checks did not start remote CI, a PR, a tag or publication.

Changed Rust production coverage records **1,723/1,723 executable lines**,
**360/360 compiler-mapped branch outcomes**, and **1,964/1,964 executable regions**.
The [compact coverage receipt](evidence/opt-in-0811-coverage.json) records exact
source hashes, selected files and spans, test/profile provenance and limitations.
It combines unit and integration checks; it is not a unit-only or whole-project
coverage claim. Rust does not map every match, loop or `?` into a branch record;
fully hit executable regions supplement the compiler branch map. Historical red
runs remain evidence, not the current denominator.

Astra's scoped review also found and fixed nested Jest config evaluation changing
`process.cwd()`. Config code now keeps the invocation directory while imports
and `rootDir` retain config-relative resolution. Real Jest/ts-jest red evidence
and a native regression test cover the correction.

The bounded whole-codebase follow-up also fixes an older error-snapshot false
green. Callbacks that return normally and non-function direct inputs now fail
before creating or updating snapshots. Four invalid native cases produce no
snapshot writes; six valid promise/falsy-throw controls retain pinned Vitest
behavior. The final library and matcher targets pass 968 and 21 tests. Existing
Jest error serialization and primitive-value differences are not expanded into
full Jest snapshot parity by this repair.

The earlier local Rust package pin retains its build-only receipt separately
from test and coverage receipts. The published registry graph has its own receipt;
no whole-project runner CI result is inferred from producer publication. Whole-project
release acceptance remains separate; this local
macOS changed-code gate does not replace the Linux Rust 99.75% project gate,
platform CI or published-registry validation. No complete plugin parity
or published release is claimed.

The earlier 80 valid balanced cold/warm A/B samples compared DOM source
`d4d16b9f0` with 0.8.10 before these 17 feature changes. The accepted result was a
wash. It is historical evidence, not a performance claim for this branch or final
producer pin. Final source/graph receipts must accompany release acceptance.

Install pinned oracle fixtures without changing the root dependency lock:

```sh
npm ci
npm run plugin-fixtures:install -- --all
TURBO_TEST_BIN=/absolute/path/to/fresh/turbo-test npm run test:plugin-vue
```

Direct native checks also need `TURBO_CHAI` and `TURBO_ESBUILD` as described in
[building](BUILDING.md). The Vue command runs helper units, map checks, real
serializers and native tests once each.

The default fixture install omits the optional matcher/mock/reporter fixture group;
`--all` includes it. Individual guides list real upstream oracle commands and
native integration targets. A fixture oracle pass is not a native runner pass.
Use a fresh source-specific Cargo target and stage Cargo's actual executable before
launching tests. [Release checks](../RELEASING.md) still require the unchanged
Linux Rust coverage floor of 99.75%, complexity limits of 7, one-V8, package,
platform, lint and test gates. Registry publication and tagging remain separate
release steps; the coordinated root version bump is already 0.8.11.
