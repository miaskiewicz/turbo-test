# Fixture baseline receipt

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

The first bridge acceptance probe was invalid because an ESM test referenced
an undefined `require`. The corrected test explicitly uses `createRequire` from
`node:module`. Against the pre-expansion release binary, all four test bodies now
execute and fail for the intended missing features: three report `callbacks are
unsupported`, and the reflection test reports `property enumeration is unsupported`.
This is feature RED, not a module-loading/setup failure (140 ms runner duration).
