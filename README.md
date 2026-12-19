# turbo-test

A native Rust + V8 test runner for Vitest suites, with experimental Jest support.
Run existing JavaScript, TypeScript, JSX and TSX tests using your project’s config.
DOM tests use [turbo-dom](https://github.com/miaskiewicz/turbo-dom), without a browser.

**v0.8.11 release candidate:** this branch adds 17 explicit plugin compatibility
modes and the turbo-dom 0.8.11 host integration. Defaults stay unchanged. The
package and Cargo versions are 0.8.11; DOM dependencies now use the published
0.8.11 registry packages. See [0.8.11 release notes](docs/RELEASE-NOTES-v0.8.11.md) for all
flags, dependency needs, limits and pending validation. This is not a final release
or a claim that every gate has passed.

See [Vitest support](vitest.compat.md) and [Jest/Node support](docs/JEST-AND-NODE.md)
for current contracts and limits. Older changes live in the [changelog](CHANGELOG.md).

## Install and run

```sh
npm install --save-dev @miaskiewicz/turbo-test
npx turbo-test
npx turbo-test src/button.test.tsx --jobs 4
```

Replace `vitest run` with `turbo-test` in `package.json`. The runner reads supported fields
from `vitest.config.*` / `vite.config.*`, or Jest config when no Vitest config applies.
Config discovery supports static forms by default. The explicit
`TURBO_TS_JEST_COMPAT=1` mode evaluates the selected Jest config in Node; see
[transform compatibility](docs/compat/TRANSFORM-PLUGINS.md) for its scope and limits.
See [configuration and aliases](docs/CONFIGURATION.md).

Use `environment: 'node'` for backend tests and `jsdom`, `happy-dom` or `turbo-dom` for DOM
tests. Per-file environment pragmas work too. No separate DOM package is needed. Node
built-ins are runner implementations, not a complete Node runtime. DOM files activate
supported backend built-ins on first use while retaining their DOM.

Node 18+ is required for the npm launcher. Prebuilt targets are macOS arm64, Linux
x64/arm64 (glibc), and Windows x64. Alpine/musl is not a prebuilt target. Repository
oracle tests use Node 26 and Vitest's own development requirements; the launcher floor
is separate from the oracle floor.

## Release highlights

| Area | Current release-branch scope |
| --- | --- |
| Affected tests | `--changed [ref]`, Git-free `--since-last-run`, transitive/setup/alias inputs and Vite plugin watch-file collection with conservative fallbacks. |
| Jest compatibility | Static config/discovery, failing setup/teardown exits, real-module resets and virtual mock isolation, native ESM mocks, teardown/assertion order and fake jobs. The 0.8.10 audit adds paired JSON, VM, Console, consumers and Agent controls. |
| Node APIs | Loopback TCP/HTTP, Node HTTPS clients, Unix stream sockets and HTTP `socketPath`, stream consumers, Console, supported crypto discovery, callable/async streams and bounded filesystem/process APIs. |
| Imports and VM | Dynamic-import top-level await, hoisted mock import origins, mocked namespace shape, resolver-aware last-run history and mixed Node/DOM VM controls. |
| Native addons | Opt-in NAN bridge with callbacks, Promises, bounded reentry, object/reference operations, package subpaths, ESM selection and Windows transport. Safe Node-API GC finalizers and late-error reporting. |
| DOM and painting | Native document streams, V8 158/Fast API integration and opt-in static DOM-to-PNG capture, included in standard builds. |
| Runtime policy | Background compilation when workers leave spare cores, bounded compiler work and inlining. Latency and CPU tradeoffs depend on the suite. |

Branch inclusion and closed issues do not imply publication or a passing release gate.

## CLI

```sh
npx turbo-test --changed                 # staged, unstaged and untracked changes
npx turbo-test --changed origin/main     # affected tests since the Git merge base
npx turbo-test --since-last-run          # changed dependencies since each recorded run
npx turbo-test --reporter json --outputFile results.json
npx turbo-test --shard 1/4 --jobs 4
npx turbo-test --compat jest --environment node
```

`--since-last-run` reruns new and failed tests too. Only executed files update its history;
it takes precedence when both selection flags are supplied. Missing or incomplete Vite
watch graphs trigger conservative selection. Collection can execute the project’s Vite
plugin hooks; normal test execution stays native.

The [CLI reference](docs/CLI.md#cli) covers selection rules, reporters, discovery and
programmatic use. Vitest/Jest-compatible flags do not imply full runner compatibility.

## Coverage

```sh
npx turbo-test --coverage
npx turbo-test --coverage --coverage-thresholds lines=90,functions=90,branches=80
```

Native V8 coverage supports line/function and derived statement/branch reports, config
thresholds, include/exclude filters and lcov/JSON/text/HTML output. See the
[coverage reference](docs/CLI.md#coverage). This is separate from the Rust source-coverage
release gate.

## Jest compatibility (experimental)

Existing Jest tests can use `jest`, `@jest/globals`, supported Jest config, mocks and
lifecycle hooks. Jest and Vitest retain separate contracts for teardown, fake jobs,
module mocking and error reports. Native ESM mocks use `jest.unstable_mockModule()`.
An explicit `--config` selects hooks, setup, aliases and runtime settings together; global
hooks support dynamic ESM imports and top-level await. Missing function exports, thrown
errors and rejected promises in Jest global hooks fail the run. Static mapper spreads, computed
entries and helper-built values are not evaluated; incomplete mappings emit a warning.

The [0.8.10 Jest/Node audit](docs/evidence/jest-node-parity-v0.8.10.json) records
112 paired probes against Jest 30.5.2 on Node 26.11.0. This covers the named contracts,
not every Jest or Node API. See [Node/Jest support, limits and tested contracts](docs/JEST-AND-NODE.md). It does not claim complete Jest,
Node, database-driver or third-party transformer compatibility.

### Jest `moduleNameMapper` limits

The config reader reads literal string keys and targets from config text. It does not
execute helper calls, object spreads, or computed mapper values. An incomplete mapper
prints a `WARNING: incomplete moduleNameMapper` message. Write every mapping as a literal
entry to apply it. TypeScript `compilerOptions.paths` resolve separately, so a working
TypeScript alias does not prove a computed Jest mapping was applied. See issue #486.

## Native addons

Node-API addons load in the native host; see the [Node-API guide](docs/node-api.md).
Legacy NAN/V8 addons need the experimental bridge and a compatible Node installation:

```sh
TURBO_LEGACY_ADDON_BRIDGE=1 \
TURBO_LEGACY_ADDON_PACKAGES=libxmljs2 npx turbo-test --environment node
```

The selected package runs in a separate Node process. **Bridge calls add overhead and can
slow affected tests. Most backend tests do not need it.** Selection, copied values,
references, callbacks and cancellation have explicit limits. See
[the legacy addon guide](docs/LEGACY-ADDON-BRIDGE.md).

## DOM snapshots as PNG

Raster support is included in standard builds and stays inactive unless
`TURBO_DOM_RASTER=1` is set. Normal tests do no raster capture, layout or paint work.

```js
// @vitest-environment jsdom
import { it, expect } from 'vitest';
import { captureDOM } from '@miaskiewicz/turbo-test/raster';

it('captures a fixture', async () => {
  document.body.innerHTML = '<div>Ready</div>';
  const png = await captureDOM(document, {
    viewport: { width: 240, height: 80 },
    css: 'body{margin:0}div{background:white;color:black}',
  });
  expect(Array.from(png.slice(0, 8))).toEqual([137, 80, 78, 71, 13, 10, 26, 10]);
});
```

Run with `TURBO_DOM_RASTER=1 npx turbo-test`. Capture freezes a restricted static light-DOM
fixture, uses bundled fonts and requires explicit CSS. It is not a browser screenshot API.
See [supported inputs, errors and before/after React capture](docs/DOM-RASTER.md).

## Switches

| Switch | Purpose |
| --- | --- |
| `TURBO_BACKGROUND_JIT=0` / `1` | Disable/force background compilation; automatic spare-core policy otherwise. |
| `TURBO_REUSE_ISOLATE=1` / `TURBO_NO_REUSE=1` | Force isolate reuse/fresh isolation; default follows `test.isolate`. |
| `TURBO_DOM_RASTER=1` | Enable opt-in painting callbacks. |
| `TURBO_VUE=1` | Enable Vue SFC loading through the project’s real compiler. |
| `TURBO_LEGACY_ADDON_BRIDGE=1` | Enable the selected-package Node bridge. |
| `TURBO_ZERO_DELAY_TIMERS=0` | Use Node’s minimum timer delay instead of zero-delay scheduling. |
| `TURBO_CHROME_MEDIA=1`, `TURBO_CSS_TRANSITIONS=1` | Opt into browser-style media/animation behavior. |

[All switches, heap limits, snapshots and configuration](docs/CONFIGURATION.md).
[Vue loading and TypeScript types](docs/CLI.md#vue-3-single-file-components).

## Compatibility notes

The DOM is a native implementation with tested compatibility boundaries. Node networking
has documented TCP/HTTP/HTTPS and Unix-socket limits, including no per-Agent keepalive
pools. Arbitrary Vite transform plugins and all upstream runtime APIs are not supported. CSS imports do not supply raster fixture CSS.
Unsupported static captures fail explicitly.

Read [Node/DOM limits](docs/JEST-AND-NODE.md#compatibility-notes), the
[Vitest guide](vitest.compat.md), and the [current changelog](CHANGELOG.md#0811--opt-in-compatibility-unreleased)
before moving a suite that depends on specialized runtime behavior.

## Validation and performance

[Historical JIT measurements](docs/evidence/jit-followups/README.md) record the
accepted/rejected CPU and memory tradeoffs. They do not measure later source pins.

For new CPU/resource studies, use the [reusable hotspot workflow](docs/PERFORMANCE-PROFILING.md).
Save source-bound compact reports and retain raw captures; diagnostic profiling is separate from A/B timing.

The [selected Jest + TS config comparison](docs/evidence/perf-0810-study/combined-06-jest-tsconfig-62e5.md)
records complete UI DOM and Flux Node/Jest cold/warm blocks on its frozen 62e5 graph.
Those measurements do not transfer to a later producer pin or guarantee other workloads.
Buffer, bytecode and source-LRU experiments are not part of the selected combination.

Vitest run-error policy: unhandled errors exit 1 by default. To retain diagnostics
but allow an otherwise passing run, set
`test.dangerouslyIgnoreUnhandledErrors: true` or pass
`--dangerouslyIgnoreUnhandledErrors`. CLI `=false` overrides config. Assertion,
hook, load, coverage and Jest task failures still fail.

## Build and contribute

The feature-frozen 0.8.11 candidate uses the published turbo-dom family 0.8.11 crates
with their real registry checksums and no local source replacement. See the
[published package receipt](docs/evidence/published-dom-0.8.11.json). V8 stays 158
with explicit verified SDK inputs. See [building and quality gates](docs/BUILDING.md)
and [release procedure](RELEASING.md). The [final-pin build receipt](docs/evidence/final-dom-0.8.11-build.json)
records an ordinary release build and 0.8.11 banner; publication still needs the final
registry, Linux coverage and four-platform gates.
All five root version fields agree at 0.8.11; see [local release readiness](docs/evidence/release-0.8.11-ready.json)
and the [five-app sanity receipt](docs/evidence/final-app-suites-0.8.11.md).
Rust coverage keeps the configured Linux floor at **99.75%** (`tarpaulin.toml`); Rust/JS complexity stays **≤7**.

[Agent workflow](docs/AGENTS.md). [Usage guide](docs/USAGE.md).

## License

MIT
