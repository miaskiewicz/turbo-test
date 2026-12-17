# Genuine legacy NAN fixture

This standalone test-only package uses NAN 2.30.0 and `NODE_MODULE` registration,
not Node-API. It exercises a real native addon in the Node child used by the opt-in
legacy bridge. It does not establish compatibility with arbitrary addons.

## Setup and oracle

Use Node 26 (the same Node executable as the bridge), its matching headers, Python,
and a C++ toolchain. On Windows use the Node-supported Visual Studio MSVC toolchain;
this fixture uses Node's SDK, not turbo-dom's Rust V8 SDK.

```sh
npm ci --ignore-scripts
npm run build
npm test
```

Dependency/header downloads are setup only. Once built, all seven oracle tests are
deterministic and offline. `node-gyp` honors `npm_config_nodedir` for an existing
matching Node header directory. Do not copy NAN or Node headers into this repo.
Never commit `node_modules/` or `build/`.

Exports:

- `asyncValue(number, cb)` queues a genuine `Nan::AsyncWorker`, calling
  `cb(null, number)` after the caller returned to Node's event loop.
- `asyncError(cb)` queues a worker error (`native async failure`).
- `callCallback(cb, value, receiver?)` synchronously returns the callback result,
  propagates its exception, and allows reentrant native calls.
- `echo(value)` preserves identity.
- `createObject()` returns a native-created cyclic object with mutable `value`,
  nonenumerable `hidden`, `self`, `echo(value)`, and `receiver()` methods.

The Node oracle is intentionally separate from runner integration. Bridge callers
must independently execute equivalent assertions through turbo-test; a passing
Node oracle alone proves only that the fixture itself works. Process termination
and ABI mismatch tests should spawn isolated Node children, never terminate the
oracle runner or load a deliberately mismatched binary into the test host.

The second build target `legacy_bad_abi.node` uses actual legacy registration
metadata with `NODE_MODULE_VERSION=1`. The oracle verifies Node rejects that
binary with its real ABI mismatch diagnostic; it is never exported by index.cjs.

## Turbo-test consumer acceptance

After the Node oracle passes, run the same genuine addon through the opt-in bridge:

```sh
node run-bridge.cjs /absolute/path/to/turbo-test /absolute/path/to/chai/index.js
```

This copies files (no symlinks) into an isolated temporary npm project, selects
`legacy-native-fixture` with `TURBO_LEGACY_ADDON_PACKAGES`, enables the bridge,
and runs four consumer tests with one worker. The project is removed afterwards.
The script does not install or compile anything. It works with Windows absolute
`.exe` paths as well as Unix binaries. Callback, object, and asynchronous assertions
must pass independently on each platform; the Node baseline is not that proof.


## Fixture baseline receipt

Validated on macOS ARM64, Node 26.11.0, NAN 2.30.0, node-gyp 12.1.0.
Node headers were the existing local Node 26.11.0 header cache, not the Rust V8
SDK. No NAN/header code or compiled addon is committed.

Commands (from this directory):

```sh
npm ci --ignore-scripts
npm_config_nodedir=/Users/grzegorz/Library/Caches/node-gyp/26.11.0 npm run build -- --jobs=1
npm test
```

The build passed. Both targets use actual legacy `NODE_MODULE` registration.
The seven Node oracle tests passed (0 failures, ~439 ms): asynchronous native
success/error, synchronous return/exception/reentrancy, receiver identity,
cyclic native-object reflection/mutation, argument validation, and ABI rejection.
The final assertion matched Node's real loader error `NODE_MODULE_VERSION 1`
from the deliberately mismatched binary; no fake diagnostic is thrown by C++.
NAN's legacy registration macro produced its known function-pointer cast warning.

This receipt establishes the Node baseline only. It does not claim Windows
consumer execution, turbo-test bridge acceptance, or arbitrary addon support.
`run-bridge.cjs` and `bridge.test.js` provide the independent runner acceptance
step, which must be recorded against its actual runner and platform.
