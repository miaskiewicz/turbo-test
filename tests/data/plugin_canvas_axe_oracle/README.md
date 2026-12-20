# Pinned real-package oracles

These fixtures install their own pinned packages; they do not alter the runner's
production dependencies. Run from this directory:

```sh
npm ci
node prepare.cjs
node node_modules/jest/bin/jest.js --runInBand --config '{"testEnvironment":"jsdom","testMatch":["**/oracle.test.cjs","**/canvas.test.cjs","**/adapter.test.cjs","**/transform-oracle.test.cjs"]}'
node node_modules/vitest/vitest.mjs run --config vitest.config.mjs
```

`prepare.cjs` generates only the local adapter with the real resolved axe-core
entry. Generated output and dependencies stay untracked. The package lock pins
all transitive packages, including the different engine version nested in
jest-axe. The inventory test logs jsdom's known missing canvas before importing
a mock; that inventory log is expected, not a claim of native canvas support.

The native candidate screen gap and actual-runner JS injection/reuse checks are
recorded in [the evidence note](../../../docs/evidence/plugins-canvas-axe/README.md).
New native wiring regressions are in `tests/plugin_canvas_axe.rs` at repo root.
