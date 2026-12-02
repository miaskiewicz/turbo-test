# Explicit Jest configuration and global setup selection

Base: `7767735` on `release/0.8.8`.

## Reproduction

The local RC ran `flux-apis` commit `3c061ad684b4485a5cc0d173bbb662161264f72f`
with `--config test/jest-e2e.js test/countries.e2e.spec.ts --jobs 1`. All five tests
failed because `.postgres-uri` was absent: the runner read the root unit Jest
configuration and skipped the explicitly selected e2e global setup. Isolated
regressions also proved missing callback test-path methods before the fix.

## Fix and scope

One explicit configuration now governs framework choice, environment, both setup
phases, global hooks, runtime flags, injected globals and resolver settings.
Internal selection is read from the fresh launcher plan, not inherited internal
environment variables. Global callbacks receive rootDir, maxWorkers, onlyChanged,
findRelatedTests and Jest-style testPathPatterns methods. No complete normalized
Jest configuration or execution of dynamic config expressions is claimed.

## Validation

- Rust library: 810 passed. Existing socket tests initially failed in the sandbox;
  the complete normal-local-network rerun passed unchanged.
- Jest global setup integration: 17 passed, including explicit Vitest and Jest DOM
  controls, selected aliases/setup/runtime flags and nested injectGlobals.
- Resolver integration: 5 passed.
- Npm launcher/runtime checks: 147 passed; addon worker checks: 51 passed,
  2 existing platform skips. The first npm attempt had no local binary installed;
  the complete rerun used the rebuilt binary.
- Callback JS unit controls: 3 passed, including Windows path vectors.
- Private differential oracle: 40 POSIX pattern cases matched installed Jest 30
  @jest/pattern, including invalid regex behavior.
- Strict release all-target Clippy, fmt, diff checks, Rust CC <= 7 and pinned
  oxlint 1.87.0 JS CC <= 7 passed. A private CC=11 negative control was rejected.

Rebuilt binary SHA256:
`aa0687d3a1b746fe6ce5dc65685e6a9482da9760f34c2becc5f1cf7d4ab495e8`.

The export-condition regression uses TypeScript, matching the existing resolver
contract. A separate .js Node-profile import-condition mismatch reproduced on the
old RC too; this change does not claim to resolve that pre-existing loader case.

Actual consumer e2e acceptance is separate and follows the release push, as
requested. Unit and representative integration success is not a full e2e pass.

## Follow-up: global-hook dynamic imports

The pushed config fix reached the selected real e2e setup. Direct dependency load
failed on missing `crypto.getCiphers`; selecting SSH through the existing opt-in
bridge then reached missing `node:stream/consumers`. Bridging the fixture libraries
started a fresh Mongo process, then setup rejected dynamic import with V8's
`Not supported`. No consumer tests ran in these attempts, so none is a speed result.
All fresh Mongo children exited and no new Docker containers remained.

A small independent globalSetup importing a TLA .mjs helper reproduced the rejection
on `de3e2fa`, while real Node passed the same hook. The global-hook isolate lacked
the import and import-meta callbacks already installed on normal test isolates.
The follow-up wires those existing callbacks; it does not add a separate loader.

The full hook/config target now passes 19 tests. New controls cover setup and teardown,
relative/file-URL namespace identity, a single evaluation across both hooks, TLA,
import.meta.url, and missing-module rejection before/after the test body. Strict
all-target release Clippy, fmt, diff checks and Rust CC <= 7 pass. The earlier
810 library, 5 resolver and 198 npm passes belong to the config-fix acceptance;
the follow-up changes only global-hook isolate initialization.

Follow-up binary SHA256:
`d1196f35dcb8ba5ef8fc1948c4e7984021688ebe9def0f6e623aec0bc0b64963`.
