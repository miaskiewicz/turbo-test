# Vitest 5.1.2 release fixes

This is the source-bound Vitest fix receipt, preceding later producer repins and selected
performance changes. Its counts, hashes, decoder failure and review rounds apply to its
recorded graph. See [current 0.8.10 release notes](RELEASE-NOTES-v0.8.10.md) for later work.

The [original audit](VITEST-5.1.2-PARITY-AUDIT.md) is an immutable red baseline.
This work fixes its 26 finding families and checks adjacent paths against real
Vitest 5.1.2 on Node 26.11.0, with Node and jsdom 31.0.1 profiles. It does not
establish full upstream Vitest support.

## Behavior

| Audit families | Result |
| --- | --- |
| V5-001, V5-017–019 | Global setup/teardown, serialized provide/inject, invocation config selection and inline project inheritance/fan-out |
| V5-002–006, V5-010, V5-013, V5-016, V5-021 | Awaited assertions, hard polling deadlines/cancellation, required assertions, mock defaults, name selection, soft assertions and local expect |
| V5-007, V5-014–015, V5-026 | Fixture dependencies, scope/auto/injection, yielded resource lifetimes and around hooks |
| V5-008–009, V5-020, V5-022, V5-025 | Class mocks, conditional behavior chains, graph identity, hoist admission and removed sequential helpers |
| V5-011–012 | Fake-timer exclusions and Temporal.Now |
| V5-023–024 | Real context benchmarks and artifact/attachment recording |

Adjacent regressions cover provider errors and task selection, benchmark discovery
next to Jest configs, benchmark comparison matchers, `vi.isWhenChain`, public types,
context property descriptors and project task IDs. Resource-free test runs keep the
measured microtask order; fixture cleanup remains awaited. A failed worker cleanup
fails CI even though the recorded Vitest 5.1.2 worker-cleanup error itself exits zero.

Tinybench 6.2.3 is embedded in the binary and loaded only when benchmarks run.
Its development dependency supplies build input; npm consumers do not load it as a
Node package. Vendored declarations and the MIT notice ship with the npm package.
The launcher retains its Node >=18 floor; reference development uses Vitest's own
newer Node requirements.

## Regression proof

Tests compare reference values, complete lifecycle traces, test statuses and exits.
The paired API driver sets `NO_COLOR=1` for both engines and removes inherited
`FORCE_COLOR`/`FORCE_TTY`, then compares complete error messages. It does not strip
ANSI sequences or edit expected messages. API reference failures, skipped probes, duplicate names
or missing probes fail the audit instead of contributing a match.

New versioned Vitest 5 receipts retain the original v4 receipts. Fixture ports use
per-test spy setup, explicit `clearMocks:false` for its opt-in transition test,
dynamic `doUnmock`, and `concurrent:false` options in place of removed helpers.
Each new oracle and ported behavior was checked against real v5 before changing
its assertion.

The native tests include the API, flow and benchmark drivers in
`tests/vitest_v5_parity.rs`. Queue tests compare all five deep traces in fresh and
reused workers. Dedicated error tests keep user rejections observable while
checking handled polling timeouts.

## Adversarial review rounds

The first formal round started only after the current source passed 116/116 Rust
and 475/475 JavaScript changed branch outcomes. It found lazy benchmark startup
using mutable application constructors, lost inherited fixture scope/auto settings,
missing override validation, and ownerless asynchronous assertion tracking. Red
reference probes preceded each fix. The final round-one gate covered 116/116 Rust
and 505/505 JavaScript outcomes.

The second round found concurrent context `expect` sharing global counts, names,
soft failures and asynchronous assertion ownership. A detached promise assertion
could pass after a sibling finished. Twelve failed paired checks, plus boundary
controls, now guard task-bound state, snapshots, polling, retries and required
assertions. Local state is reset for each attempt without adding an async boundary.

It also found repeated recursive fixture scans across nested suites. A fixed
300-suite operation-count test failed before caching. The scan now visits each
node once and invalidates on scoped fixture changes and file reset. The test checks
inherited overrides, removal and extended fixtures as well as scan cost. Queue
traces remain part of the regression gate.

## Reproduce

Build the [reviewed source graph](BUILDING.md) first, with locked dependencies and
the matching checksum-verified V8 SDK. Use separate durable work folders for
concurrent runs:

```sh
proof="$HOME/.local/share/turbo-test/vitest-5.1.2-proof"
python3 scripts/agent/vitest-parity-audit.py --work "$proof/api" --report "$proof/api.json"
python3 scripts/agent/vitest-parity-audit.py --benchmark --work "$proof/bench" --report "$proof/bench.json"
python3 scripts/agent/vitest-flow-audit.py --work "$proof/flow" --report "$proof/flow.json"
python3 tests/branch_coverage/run.py --base 559ba474560c7bcfbd87442350197df588cfbb4f --work "$proof/branches"
```

Source overlays stay outside the repository so ordinary test discovery cannot run
saved copies. The branch report records production source SHA-256 hashes and checks
both outcomes of every changed Rust/JavaScript branch, without exclusions.

## Validation status

Two formal adversarial review/fix rounds are complete. The final paired inventory
matches **580/580** comparisons: 288 API, 48 benchmark and 244 flow checks across
Node/jsdom. The final affected instrumented gate passes 968 native checks and
covers **116/116 Rust** and **556/556 JavaScript** changed branch outcomes. All
12 changed production file hashes match the receipt's measured source; the launcher MIME
resolver adds no branch. The strict gate has no missed or unmeasured outcomes.

The broad native run passes **1,719** checks and retains **one upstream DOM fail**.
It precedes removal of an unused JS default owner argument; the final affected gate
covers that final source and the added legacy Jest context unit. The failing
FileReader test reports `TextDecoder('utf-16le')` as an invalid encoding. The
separate Node decoder control supports UTF-16LE and Windows-1252; the DOM RC does
not. The standalone repro is `tests/data/compat-0810/dom-decoder.test.cjs`.
No test is skipped or weakened to hide this failure.

Package tests pass 217 checks with two existing platform skips. Public types,
strict Clippy, both complexity limits of 7, formatting, one-V8/provenance checks,
all five version roots, and 108 local documentation links pass.

The same frozen optimized executable uses 36.3% less median child CPU with byte
Fast API enabled on the fixed three-test Node byte/assertion fixture. The control
uses independent warmed caches, both orders and all eight measured runs. Host-load
samples remain in the receipt. This is a local microbenchmark, not an idle-host or
application-speed claim. The nested-suite scan also has a deterministic operation
count regression guard.

See the [validation receipt](evidence/vitest-5.1.2-validation.json),
[complete paired results](evidence/vitest-5.1.2-final-paired.json),
[changed branch outcomes](evidence/vitest-5.1.2-changed-branches.json), and
[final byte timing](evidence/byte-fast-api-v0.8.10-vitest-final.json).
Linux whole-project Rust coverage at 99.75% remains a separate release gate.
The recorded DOM decoder failure was retained without a runner workaround. Later pins
need their own acceptance checks; this receipt does not establish current publication status.
