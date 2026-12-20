# Optional mock package adapters

Existing installed mock packages work without new flags. The representative pinned package
suite passes unchanged in turbo-test's Node mode, Jest, and Vitest. New flags only make the
following real implementations available when normal package resolution finds no package:

| Flag | Missing package adapter |
| --- | --- |
| `TURBO_DATE_MOCK=1` | `jest-date-mock@1.0.10` |
| `TURBO_STORAGE_MOCK=1` | `jest-localstorage-mock@2.4.26` |
| `TURBO_FETCH_MOCK=1` | `jest-fetch-mock@4.2.0`, `vitest-fetch-mock@0.4.5`, `@fetch-mock/vitest@0.2.18` |

`true` also enables a flag. Unset, `0`, and `false` keep existing resolution and defaults.
Importing a package still controls its normal side effects. Package discovery alone never
activates adapters. An installed package, aliases, and ordinary resolution take precedence.
Only the package names listed above are supplied; package subpaths are not emulated.

```sh
TURBO_DATE_MOCK=1 TURBO_STORAGE_MOCK=1 TURBO_FETCH_MOCK=1 turbo-test --environment node
```

```js
import {advanceTo, advanceBy, clear} from 'jest-date-mock';
advanceTo(1000);
advanceBy(20);
clear(); // real clock resumes; Date wrapper remains, as in the real package
```

The date adapter changes Date only, not timers. Use the runner's existing fake timers when
scheduled callbacks must advance too. Normal imported package state persists within a file;
call its clear/reset/restore methods explicitly as in Jest/Vitest. Fresh isolates have independent clock and storage state. Explicit isolate reuse shares package
state, as real Vitest `isolate: false` does. Use `afterEach` cleanup (`clear()` and storage
`clear()`) before expecting a clean clock or storage in the next reused file.

`jest-localstorage-mock` replaces storage with method spies and `__STORE__`. Its empty-string
read returns null (an upstream mock quirk), unlike ordinary browser Storage. With the flag off,
normal turbo-dom storage stays unchanged. `jest.clearAllMocks` clears spy history; storage
contents need `localStorage.clear()` and `sessionStorage.clear()`.

Fetch mocks retain upstream matchers, response/error handling, call history, and restoration.
They use turbo-test's real fetch/Request/Response/Headers. With `TURBO_FETCH_MOCK=1|true`,
the runner-owned Node Response shim also validates constructor status conversion/range and
null-body statuses against real Node. This fixes invalid mock response diagnostics for both
installed and bundled packages under that explicit mode. The flag leaves a preexisting DOM
Response implementation alone. With the flag off, the existing Response behavior stays. The optional cross-fetch fallback
is external: deliberately deleting these native primitives requires installing cross-fetch.
There is no fabricated network response or hand-written accessibility-style success shortcut.
Actual requests still need ordinary network access. The flag does not enable mocks globally;
call `enableMocks()` or `mockGlobal()` as required by that package.

Bundles come from pinned upstream sources, not partial API imitations. Unsupported upstream
options and error paths retain the upstream implementation's diagnostics; this is not a claim
that every option was exhaustively tested. Jest packages use the runner's Jest mock API;
Vitest packages use its Vitest API. No arbitrary package version parity is promised.

Rebuild with `npm ci --prefix fixtures/plugin-mocks` then `node scripts/bundle-plugin-mocks.mjs`.
The fixture lock pins transitive packages and esbuild. Bundle hashes, dependency versions, and
license notices live in `vendor/plugin-mocks/`. Raw representative oracles live in
`docs/evidence/plugin-mocks-0811/`. Native enabled/disabled/installed/isolation regressions are
`tests/plugin_mocks_0811.rs`.

Storage names matching immutable methods (such as `key`) cannot hold values in the upstream
mock. `setItem('key', 'value')` throws; it does not replace the method. This differs from
browser Storage. The reserved-key edge is asserted in both real-package and bundled oracles.

## Troubleshooting

If an import is unresolved, check the exact package entry and flag; arbitrary
subpaths are not supplied. An installed package wins, so inspect its version and
setup before assuming the bundle ran. Call the real fetch package's enable method;
loading the fallback does not automatically mock requests. Date cleanup uses
`clear()`, storage contents use `clear()`, and spy history uses the framework's
clear-mocks API. These are separate operations, especially with isolate reuse.

## Validation receipts

Installed/bundled Jest and Vitest oracle JSON stays under
`docs/evidence/plugin-mocks-0811/`, including the pre-change backend Response gap
in `native-installed-known-response-gap.json`. That baseline is historical; the
current flag-gated behavior is checked by `tests/plugin_mocks_0811.rs` and the
unit tests listed above. The [aggregate changed-code receipt](evidence/opt-in-0811-coverage.json)
records completed strict line/branch gates. Old Node 26 range reports remain
secondary evidence and are not an independent strict branch claim.
