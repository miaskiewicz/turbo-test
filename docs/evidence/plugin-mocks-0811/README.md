# Mock package oracle evidence

Pinned package versions and lock: `fixtures/plugin-mocks/package-lock.json`.
Commands run from that fixture directory:

```
./node_modules/.bin/jest --config jest.config.cjs --json --outputFile <receipt>
./node_modules/.bin/jest --config jest.bundled.config.cjs --json --outputFile <receipt>
./node_modules/.bin/vitest run --config vitest.config.mjs --reporter json --outputFile <receipt>
./node_modules/.bin/vitest run --config vitest.bundled.config.mjs --reporter json --outputFile <receipt>
```

Initial installed/bundled oracles: Jest4/4, Vitest6/6. Expanded oracles include date invalid
input, storage spy/reset quirks, abort/invalid fetch responses and actual localhost HTTP
passthrough/matching/restoration plus Response conversion/null-body cases: Jest9/9, Vitest11/11.

The existing unmodified d4 candidate binary ran installed packages first (6/6). The expanded
baseline was9/10: the runner's backend Response accepts status999 instead of throwing. This is
runner-owned (`src/runtime.js` `__responseStatus`), not a turbo-dom failure. Native baseline
receipt is retained; no tests are removed to hide that difference. Native opt-in adapter
integration tests remain required before declaring the feature validated.

The Vitest oracle setup explicitly maps global `jest` to `vi` for Jest-oriented real packages;
Vitest-only packages use real imported `vi`. Oracle examples deliberately use package behavior,
including localstorage-mock returning null for an empty stored string and date-mock clear
keeping its Date wrapper. Baseline binary:
`/private/tmp/turbo-test-matched-d4d16b9f0/B/target/release/turbo-test`, source d4 DOM plus approved
runner host-contract fixes. Command from the isolated issue checkout:

```
TURBO_CHAI=<main-repo>/node_modules/chai/index.js TURBO_ESBUILD=<main-repo>/node_modules/.bin/esbuild \
  <binary> --root fixtures/plugin-mocks --compat vitest --reporter json --jobs 1
```

A localhost listener requires unsandboxed local execution. An initial sandbox-denied attempt
is not an app result. No internet endpoint is needed by these tests.

Real Vitest reuse oracle: `vitest run --config vitest.reuse.config.mjs --reporter json`.
Two imported real packages under `isolate:false` deliberately keep Date.now=17 and storage
length=1 in the second file. The raw title records both observations. Native tests therefore
separate fresh-isolate isolation from explicit reused-file cleanup rather than forcing
nonstandard resets.

`TURBO_FETCH_MOCK=1|true` adds narrowly scoped backend Response status and null-body validation.
Installed packages get the same opt-in checks as bundled packages. Flag-off defaults stay
unchanged. This is not a full Fetch implementation parity claim.
