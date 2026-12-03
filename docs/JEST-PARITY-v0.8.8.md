# Jest compatibility in v0.8.8

Jest support remains experimental. These changes target concrete contracts, checked
against Jest 30.5.2 and framework-specific Vitest controls. They do not establish complete
compatibility with every transformer, runner extension or Jest version.

| Area | Contract | Native regression |
| --- | --- | --- |
| Mock functions | State replacement, incomplete calls, receivers, names, scoped implementations and factory identity | `tests/jest_mock_review.rs`, `tests/jest_metadata_review.rs`, `tests/jest_factory_review.rs` |
| Virtual modules | Lazy factories, remocking, reset, isolation and per-file cleanup | `tests/jest_virtual_mock.rs`, `tests/jest_virtual_lifecycle.rs` |
| Native ESM | Separate `unstable_mockModule` registry, async factories, namespace keys, reset and isolation | `tests/jest_native_esm_mocks.rs` |
| Lifecycle | FIFO Jest teardown, continuation after errors, CommonJS setup and top-level-await ESM setup | `tests/jest_lifecycle_parity.rs` |
| Fake jobs | nextTick/microtask phases, timer limits and real I/O under fake user jobs | `tests/jest_fake_jobs_review.rs` |
| Async errors | Unhandled rejections and real callback errors fail runs; handled rejections remain clean | `tests/unhandled_rejections.rs` |
| Types | Jest-specific scoped-implementation returns and assignable mock state | `types/typetests/jest-mock-return.test-d.ts` |

## Framework boundaries

Jest teardown order, mock state, implementation-return values and rejection accounting
follow Jest contracts. Vitest retains its own teardown stack order, settlement tracking
and reporting. Regression fixtures exercise both Node and DOM environments where applicable.

Native ESM imports use `jest.unstable_mockModule()`. Ordinary CommonJS `jest.mock()`
registrations do not silently become native ESM mocks. TypeScript compiled as CommonJS
continues through the CommonJS path; native ESM namespace exports reflect factory keys.

An unhandled rejection fails a Jest test attempt. Under Vitest it can instead be a run-level
error while individual tests remain passed, including their JSON report status. Both paths
return a failing process exit code. Incremental history retains the affected file as failed.

## Oracle and validation scope

Timer phase oracles use Jest 30.5.2 with Sinon 15.4.0 from the target consumer dependency
graph. A separately installed Sinon 15.5.0 has different async timer phase behavior; its
output is not used to broaden expected results. Portable source tests and type tests
supplement native integration tests. Native build and acceptance results are recorded in
`ADVERSARIAL-REVIEW-2026-12-01.md`; fixture presence alone is not a validation receipt.

No new runtime profiling, benchmark claim, dependency exclusion or coverage-floor change
is part of this compatibility work.

Post-push adversarial controls also cover cached real ESM graph imports, pure ESM
reset/isolation and unused throwing mock factories. Jest assertion-count checks include
`afterEach` assertions; Vitest retains its own before-teardown check. Promisify calls
use a captured intrinsic even when callback properties or the public Reflect method
are replaced. These are targeted contracts, not a claim of universal Jest parity.
