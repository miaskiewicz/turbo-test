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
