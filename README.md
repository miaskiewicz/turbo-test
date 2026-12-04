# turbo-test

A native Rust + V8 test runner for Vitest suites, with experimental Jest support.
Run existing JavaScript, TypeScript, JSX and TSX tests using your project’s config.
DOM tests use [turbo-dom](https://github.com/miaskiewicz/turbo-dom), without a browser.

**Version 0.8.8** adds affected-test selection, broader Jest/Node support, an opt-in
legacy addon bridge, and opt-in DOM capture. See the [changelog](CHANGELOG.md) and
[release notes](docs/RELEASE-NOTES-v0.8.8.md) for features and limits.

Development on **0.8.9** bumps the turbo-dom family to 0.8.9 (DOM-env drag, mouse
offset/layer coords, trusted text-control editing, keyboard selection and focus
navigation, and a faster layout shape cache), fixes ZIP stream cancellation and
decorator coverage, and adds Node-only HTTPS clients. See the
[unreleased notes](docs/RELEASE-NOTES-v0.8.9.md) for scope and limits. The published
release above remains 0.8.8.

## Install and run

```sh
npm install --save-dev @miaskiewicz/turbo-test
npx turbo-test
npx turbo-test src/button.test.tsx --jobs 4
```

Replace `vitest run` with `turbo-test` in `package.json`. The runner reads supported fields
from `vitest.config.*` / `vite.config.*`, or Jest config when no Vitest config applies.
Config discovery supports static forms; it does not evaluate arbitrary config expressions.
See [configuration and aliases](docs/CONFIGURATION.md).

Use `environment: 'node'` for backend tests and `jsdom`, `happy-dom` or `turbo-dom` for DOM
tests. Per-file environment pragmas work too. No separate DOM package is needed. Node
built-ins are runner implementations, not a complete Node runtime. DOM files activate
supported backend built-ins on first use while retaining their DOM.

Node 18+ is required for the npm launcher. Prebuilt targets are macOS arm64, Linux
x64/arm64 (glibc), and Windows x64. Alpine/musl is not a prebuilt target.

## New in 0.8.8

| Area | Release-branch changes |
| --- | --- |
| Affected tests | `--changed [ref]`, Git-free `--since-last-run`, transitive/setup/alias inputs and Vite plugin watch-file collection with conservative fallbacks. |
| Jest compatibility | Explicit configs, Jest regex/root file discovery and async ESM global hooks, mock/virtual-module identity, ESM mocks, teardown/assertion order, fake jobs, async errors and source locations. Vitest retains its own contracts. |
| Node APIs | Loopback HTTP and Request bodies, MD5/HMAC/bounded PBKDF2, EC keys, callable/async streams, shell `exec`, URL and filesystem APIs. |
| Imports and VM | Dynamic-import top-level await, hoisted mock import origins, mocked namespace shape, resolver-aware last-run history and mixed Node/DOM VM controls. |
| Native addons | Opt-in NAN bridge with callbacks, Promises, bounded reentry, object/reference operations, package subpaths, ESM selection and Windows transport. Safe Node-API GC finalizers and late-error reporting. |
| DOM and painting | Native document streams, V8 158/Fast API integration and opt-in static DOM-to-PNG capture, included in standard builds. |
| Runtime policy | Background compilation when workers leave spare cores, bounded compiler work and inlining. Latency and CPU tradeoffs depend on the suite. |

See the [release scope by commit and issue](docs/RELEASE-SCOPE-v0.8.8.md) for the source
cross-check. Branch inclusion and closed issues do not imply publication or a passing
release gate.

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
hooks support dynamic ESM imports and top-level await.

See [tested Jest contracts](docs/JEST-PARITY-v0.8.8.md) and
[Node/Jest support and limits](docs/JEST-AND-NODE.md). Neither guide claims complete Jest,
Node, database-driver or third-party transformer compatibility.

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
[setup](docs/LEGACY-ADDON-BRIDGE.md), [objects](docs/LEGACY-ADDON-OBJECTS.md) and
[async/lifetime rules](docs/LEGACY-ADDON-ASYNC.md).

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
is bounded to the documented loopback transports. Arbitrary Vite transform plugins and
all upstream runtime APIs are not supported. CSS imports do not supply raster fixture CSS.
Unsupported static captures fail explicitly.

Read [Node/DOM limits](docs/JEST-AND-NODE.md#compatibility-notes), the
[API matrix](vitest.compat.md), and the [release notes](docs/RELEASE-NOTES-v0.8.8.md)
before moving a suite that depends on specialized runtime behavior.

## Validation and performance

[Five-consumer acceptance](docs/FIVE-REPO-ACCEPTANCE-v0.8.8.md) and the
[backend Jest comparison](docs/BENCHMARK-FLUX-APIS-JEST-v0.8.8.md) record exact builds,
inventories and caveats. They are historical receipts, not proof for every later pin.
[JIT measurements](docs/BENCHMARK-v0.8.8-JIT-FOLLOWUPS.md) describe CPU/latency tradeoffs.
[Older benchmarks](docs/BENCHMARKS-history.md) stay labeled by version and workload.

Vitest run-error policy: unhandled errors exit 1 by default. To retain diagnostics
but allow an otherwise passing run, set
`test.dangerouslyIgnoreUnhandledErrors: true` or pass
`--dangerouslyIgnoreUnhandledErrors`. CLI `=false` overrides config. Assertion,
hook, load, coverage and Jest task failures still fail.

## Build and contribute

The release candidate uses published turbo-dom 0.8.8 crates and V8 158. Source builds
use the matching verified SDK; no producer checkout or local crate patch is required. See [building and quality gates](docs/BUILDING.md),
[release checklist](docs/RELEASE-CHECKLIST-v0.8.8.md) and [release procedure](RELEASING.md).
Rust coverage remains a Linux gate at **99.80%**; Rust/JS complexity stays **≤7**.

[Agent workflow](docs/AGENTS.md). [Usage guide](docs/USAGE.md).

## License

MIT
