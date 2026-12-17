# v0.8.11 release notes — unreleased candidate

This branch adds explicit compatibility modes for issues #489–#505 and adopts the
turbo-dom 0.8.11 host contract. These notes describe local release work, not a
published package. The package and Cargo manifests still say **0.8.10** pending
the coordinated release version bump. Existing defaults stay in place; finding an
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

The local candidate uses real packaged DOM-family 0.8.11 archives from producer
`d8ded834bfb8b4070e8b0e0b3f8aed0ebc78d259`, including the Screen fix used by real
axe integration. The receipt is `local-rc-0.8.11-d8ded834b-20261217T050821Z/CANDIDATE.json`
in the producer evidence directory. This is an unpublished local candidate, not
proof of a final registry release. The single V8 158 graph and verified SDK remain
required. [Build guidance](BUILDING.md) separates published builds from local candidates.

## Verification status and release gates

Source-bound real axe evidence covers installed Jest/Vitest and missing-package
adapter paths against the d8 candidate. Focused native Vue, serializer, source-map,
mock, matcher, reporter and transform checks are retained in each feature guide.
The initial SFC mapping failures and review findings have corrective commits;
one bounded adversarial review/fix round is complete. Final producer-pin and
whole-project release acceptance remain separate required checks.

Current local JavaScript checks report 249 primary passes, 52 legacy passes and
two known skips. Strict authored-JavaScript coverage records 126 tests with
586/586 branch outcomes, 675/675 lines, 880/880 statements and 199/199 functions.
The final Rust library run passes 968 tests; the transform target passes 17,
with the eight-case Vue and eight-case canvas targets also passing their latest
focused runs. The documented Vue local-CI command passes all 38 checks with the
required native Chai/esbuild paths supplied. The ordinary release build, Clippy
with warnings denied, formatting, and complexity checks pass locally.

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

The producer pin remains an unpublished local candidate. Final producer-pin
validation and whole-project release acceptance remain separate; this local
macOS changed-code gate does not replace the Linux Rust 99.75% project gate,
platform CI or a coordinated release version bump. No complete plugin parity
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
platform, lint and test gates. Final version bump, registry publication and tagging
remain separate release steps.
