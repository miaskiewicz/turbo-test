# Opt-in TypeScript and React transform compatibility

This covers issues #492 and #501. Existing native TypeScript transforms, nearest
`tsconfig.json` path/extends resolution, decorators, and automatic React JSX remain
on by default. Installing a plugin does not turn on any new behavior.

## Evaluated Jest path mappings

Run `TURBO_TS_JEST_COMPAT=1 turbo-test --config jest.config.cjs` to evaluate the
selected Jest config in a separate Node process before test discovery. The config
may export an object, promise, or function returning an object. CJS, ESM, JSON,
and Node-supported TypeScript configs work; `package.json`'s `jest` block works.
Node must support the config's syntax and imports. Errors stop the run, including
invalid mapper keys/values and config output that corrupts the JSON protocol.

This supports the **real installed** `ts-jest` `pathsToModuleNameMapper` helper,
computed keys, and spreads. It does not replace that package with a mock. Mapping
order, target arrays, captures, `<rootDir>`, `prefix`, and helper-generated
`useESM` mappings are retained. The helper's `useESM` argument concerns mapping
patterns; it does not enable ts-jest's `useESM` transform mode.

For example:

```js
const { pathsToModuleNameMapper } = require('ts-jest');
module.exports = {
  moduleNameMapper: {
    '^first$': '<rootDir>/src/first.ts',
    ...pathsToModuleNameMapper({ '@app/*': ['src/*'] }, { prefix: '<rootDir>/' }),
  },
  transform: { '^.+\\.tsx?$': ['ts-jest', {
    tsconfig: './tsconfig.json', diagnostics: false, isolatedModules: true,
  }] },
};
```

When `tsconfig` is omitted, the flag searches for `tsconfig.json` from Jest's
resolved `rootDir` up through its parents, as the real ts-jest does. No project
means native transforms keep their default options. A discovered project requires
the project's installed TypeScript and receives the same resolved cache identity.
A string `tsconfig` option selects that real project file for native resolution
and transforms, including its inherited compiler options. Plain paths use the
invocation working directory, as ts-jest does; a `<rootDir>` prefix uses the Jest
config root. The project's installed TypeScript parses that selected config,
including inherited `emitDecoratorMetadata`; invalid project config is rejected.
Native transforms stay in use: no TypeScript program/checker is started. Explicit `diagnostics` values
other than `false`, `isolatedModules: false`, `useESM: true`, inline tsconfig
objects, Babel/AST transformers, and other ts-jest options are rejected when this
flag is on. Jest multi-project config is unsupported by this opt-in evaluator.
Other config fields keep their existing native/static semantics; evaluating the
mapper does not turn arbitrary Jest transform plugins into native transforms.

This feature executes project config code with the same host permissions as
Node. It evaluates once per launcher invocation. Inside the config, `process.cwd()`
stays at the invocation directory. Relative imports and `rootDir` resolve from
the config directory. Each invocation gets its own
config process and transform-cache scope. Without the flag, existing static
mapper parsing and warnings remain unchanged.

## React options and selected tsconfig

Use explicit options for the native equivalents of the common React/Vite
transform choices:

```sh
TURBO_VITE_COMPAT=1 \
TURBO_REACT_OPTIONS='{"jsxRuntime":"automatic","jsxImportSource":"react"}' \
TURBO_TSCONFIG_PROJECT=./config/tsconfig.app.json turbo-test
```

`jsxRuntime` is `automatic` (default) or `classic`. Automatic accepts
`jsxImportSource`. Classic accepts `jsxFactory` and `jsxFragment`, for example
`{"jsxRuntime":"classic","jsxFactory":"h","jsxFragment":"Fragment"}`.
Unknown keys, non-string values, empty strings, and conflicting mode options
fail before tests run. This includes unsupported Babel/SWC options instead of
silently dropping them. The optional tsconfig file is relative to the discovery
root and must exist. Explicit project selection requires the project's installed
TypeScript. Its real parser reads resolved compiler options and inherited/package
configs; missing compiler dependencies or invalid configs stop the run. Paths use
the existing native resolver; this does not execute `vite-tsconfig-paths` hooks.

Either transform compatibility flag selects the configured esbuild route instead
of the default native oxc fast path, so selected compiler settings are honored. They apply to app transforms, setup bundles, dependency JSX,
and the one-shot TypeScript decorator-metadata path. The latter bypasses the
persistent compiler worker when compatibility flags are on so a stale worker
cannot keep old project options. Caches are separated by selected project/options, the real TypeScript version,
resolved compiler options, and the content of every config file read by its parser.
Editing an inherited config at the same path cannot reuse an old transform.
Configured app transforms retain source maps even without coverage, including
imported helper failure frames. Coverage remains a separate explicit switch.
With the flag off, these environment options have no effect.

No arbitrary Vite hooks, Babel plugins, SWC plugins, hot refresh, Vite project
selection, or full ts-jest compiler parity are claimed. Configure the explicit
native options even if the corresponding real plugin is installed. Real plugins
can coexist in the config, but turbo-test does not execute their Vite lifecycle.

## Reproducible checks

Pinned upstream packages live in `tests/data/plugin-transforms-oracle/package.json`
and its lockfile. Install them with
`npm ci --prefix tests/data/plugin-transforms-oracle --ignore-scripts --legacy-peer-deps`.
The pins include ts-jest 29.4.15, Jest 30.5.2, TypeScript 5.9.3, Vite 8.4.4,
Vitest 5.1.2, vite-tsconfig-paths 6.1.1, plugin-react 6.3.1, plugin-react-swc 4.3.3,
and React 19.2.3.

Run `node --test test/plugin-transform-compat.test.mjs` for config/helper cases.
The real package case skips with an install instruction when oracle dependencies
are absent; all pure error/order tests still run. Run
`node scripts/compat/transform-oracle.mjs tests/data/plugin-transforms-oracle`
for the three real Vite React/SWC rendering/path modes. The fixture's Jest cases
include an intentional failing assertion to compare source-line diagnostics;
select `--testNamePattern 'path helper'` for the passing case and
`--testNamePattern 'failure diagnostic'` for the deliberate failure.
The separate `diagnostics.config.cjs` uses real ts-jest full checking and rejects
`diagnostics.test.ts` with TS2322 at line 3. Unchanged native transpilation runs
that source; the new flag rejects `diagnostics: true` explicitly, as documented.

`cargo test --locked --test plugin_transform_compat` covers actual native CLI
flag-on/off/off-again isolation, mapper insertion order, selected-project JSX,
cache separation, and explicit error behavior. Rust module unit tests cover
option parsing and protocol errors. Local oracle receipts record real package
results; they are not a claim of full plugin parity or Rust coverage.

## Troubleshooting

A config evaluation error is a host Node error, not a skipped mapping. Install
`ts-jest` and TypeScript in the project when using their real helper/parser; Node
must support the config syntax. Logging to the evaluator's JSON stdout protocol
can also fail config loading. Unsupported checker/Babel/SWC options must be removed
or handled in the upstream runner; this mode does not silently ignore them.
For unexpected JSX/path results, verify the selected project, inherited options,
and explicit `TURBO_REACT_OPTIONS`. Installing a Vite plugin alone has no effect.
