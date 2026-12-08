# Vitest 5.1.2 parity audit — 2026-12-08

The sweep found **26 finding families** across Node and jsdom profiles: **186 comparisons, 88 different, 98 matching**. One family records retained legacy API rather than missing functionality. Runtime gaps remain open; this change adds executable probes, updates the dev reference and corrects documentation.

The reference is [Vitest 5.1.2](https://github.com/vitest-dev/vitest/releases/tag/v5.1.2), the stable npm release checked on this date; 5.2.0-beta.1 is a prerelease. Node is v26.11.0; jsdom is 31.0.1. Several expectations are documented in the [Vitest 5 migration guide](https://vitest.dev/guide/migration/). Existing v4 oracle files retain their original scope and values.

## Results

| Layer | Node | jsdom | Total |
| --- | --- | --- | --- |
| API/value probes | 55: 34 match, 21 differ | 55: 34 match, 21 differ | 110 |
| Runner/config scenarios | 38: 15 match, 23 differ | 38: 15 match, 23 differ | 76 |

Every reference API probe passed. Runner scenarios include deliberate failing suites; the driver validates their expected reference exits before comparing test status, suite collection and complete lifecycle traces. Traces are written on each event, so fixture and around-hook teardown after afterAll remains visible. The invented context.try probe was rejected because it is not a public Vitest 5.1.2 API; it contributes no match or gap.

## Confirmed gaps

P1 marks false-green outcomes, skipped work or invalid resource lifetimes. P2 marks missing APIs and changed behavior. P3 marks low-risk extra legacy API. Multiple probes/profiles with one cause are grouped into one row.

| ID | Rank | Gap | Real Vitest 5.1.2 | turbo-test | Repro case IDs |
| --- | --- | --- | --- | --- | --- |
| V5-001 | P1 | Vitest globalSetup ignored | Bad export and thrown setup stop before the body, exit 1. | Runs body and exits 0. | `global-setup-nonfunction`, `global-setup-throw` |
| V5-002 | P1 | Unawaited async assertions go green | Unawaited resolves/rejects fail the test and exit 1. | Both pass and exit 0. | `unawaited-resolves`, `unawaited-rejects` |
| V5-003 | P1 | Poll deadline accepts a late success | Callback resolving at 40 ms with timeout 10 ms rejects. | Accepts 42 and reports a passing test. | `assert.poll-late-callback-deadline`, `poll-late-callback` |
| V5-004 | P1 | Required-assertion config ignored | expect.requireAssertions rejects a body with no assertion. | Body passes and exits 0. | `expect-requireAssertions-config` |
| V5-005 | P1 | Default mock clearing is still v4 | Default clearMocks clears beforeAll/prior-test history: [0,0]. | Default retains history: [1,2]. Explicit clearMocks:false matches. | `default-clearMocks` |
| V5-006 | P1 | Name filtering uses the old separator | -t "outer > inner > body" selects the test; old space form skips it. | New form silently skips the test and exits 0; old form runs it. | `name-filter-new-separator`, `name-filter-old-separator` |
| V5-007 | P1 | Fixture option tuples and lifetimes unsupported | File/worker scope supplies 42 or shared 1; auto fixture runs setup/body/cleanup. | Supplies raw [function, options] tuple; auto fixture setup never runs. | `fixture.file-scope`, `fixture-file-lifetime`, `fixture-worker-scope`, `fixture-auto` |
| V5-019 | P1 | Inline project fan-out/inheritance missing | Two inline projects run two tests; extends:false excludes root setup. | Runs one test and still applies root setup for extends:false. | `inline-projects-inherit-root`, `inline-projects-explicit-no-extend` |
| V5-026 | P1 | Fixture teardown runs before the body | Plain fixture order: setup, body 1, cleanup, setup, body 2, cleanup. | Order: setup, cleanup, body 1, setup, cleanup, body 2. | `fixture-default-scope-control` |
| V5-008 | P2 | Class mock prototype chains broken | vi.fn(Class), spyOn class and mockReset preserve implementation methods/prototypes. | Constructed instances lose prototype methods and throw TypeError. | `mock.class-prototype`, `mock.class-reset`, `mock.class-spy` |
| V5-009 | P2 | vi.when missing | Conditional dispatch, asymmetric arguments, once stacks, promises and disposal work. | vi.when is undefined; six controls fail. | `when.dispatch-and-fallback`, `when.once-stack`, `when.asymmetric`, `when.resolve-reject`, `when.unmatched-throw`, `when.dispose` |
| V5-010 | P2 | Poll cancellation context missing | Callback receives {signal}; timeout aborts it. | Callback gets no argument; no AbortSignal or abort state. | `assert.poll-signal`, `assert.poll-pending-deadline` |
| V5-011 | P2 | Fake timer toNotFake ignored | toNotFake:[Date] keeps Date real despite now:123. | Date.now() becomes 123. | `timer.toNotFake-date` |
| V5-012 | P2 | Temporal clock not faked | Fake clock now:123 makes Temporal.Now instant return 123. | Temporal.Now returns real wall-clock milliseconds. | `timer.temporal` |
| V5-013 | P2 | Soft assertion stops execution | expect.soft stores failure and executes the next statement. | Test fails immediately; next statement never executes. | `soft-failure` |
| V5-014 | P2 | aroundEach missing | Runs wrapper before/after beforeEach, body and afterEach. | Export undefined; suite collection fails. | `surface.new-and-removed`, `aroundEach-lifecycle` |
| V5-015 | P2 | aroundAll missing | Runs wrapper around the full suite including final cleanup. | Export undefined; suite collection fails. | `surface.new-and-removed`, `aroundAll-lifecycle` |
| V5-016 | P2 | createExpect missing | Creates independent expect with its own assertion count. | Export is not a function. | `assert.createExpect-local-count`, `surface.new-and-removed` |
| V5-017 | P2 | provide/inject path missing | Static provide answer:42 is returned by inject. | inject export is not a function. | `provide-inject` |
| V5-018 | P2 | Parent config lookup differs | Running in subdirectory ignores parent config/setup in v5. | Finds parent and runs its setup. | `parent-config-lookup` |
| V5-020 | P2 | Automock graph identity broken | mockObject preserves cycles and shared object identity while mocking methods. | Cycle points elsewhere and left/right aliases become different objects. | `mock.object-cycle`, `mock.object-shared-reference` |
| V5-021 | P2 | Empty-string throw matcher uses v4 semantics | toThrow("") matches an error with message boom. | Assertion fails. | `assert.throw-empty-string` |
| V5-022 | P2 | Nested hoisted mocks accepted | Nested vi.mock/vi.hoisted are rejected at collection before body. | Nested body executes and final clean run exits 0. | `nested-mock-rejected`, `nested-hoisted-rejected` |
| V5-023 | P2 | Context benchmark fixture missing | Test context has a bench function in the v5 API. | context.bench is undefined. Presence probe only; benchmark providers not measured. | `context.meta-and-hooks` |
| V5-024 | P2 | recordArtifact export missing | Public recordArtifact export is a function. | Export is undefined. Surface probe only; artifact formats not measured. | `surface.new-and-removed` |
| V5-025 | P3 | Removed sequential API retained | test.sequential/describe.sequential are undefined in v5. | Both remain functions. This is extra legacy API, not a missing capability. | `removed-sequential-api` |

## Source areas and shared causes

The fixture engine in [runtime.js](../src/runtime.js) (`__applyFixture`, `it.extend`) resolves the entire fixture function before invoking the body and treats option tuples as plain values. A shared lifecycle engine is needed for use() suspension, teardown, dependency lifetimes and scope/auto options; separate patches per tuple would preserve the resource-lifetime bug.

The same file contains the old clearMocks default, space-joined name selection, soft assertion wrapper, class mock construction, graph cloning, async assertion tracking, fake clock and poll loop. The poll loop invokes `await fn()` without cancellation context and accepts the awaited result without a hard deadline check. Preserve the existing matched Jest contracts while changing Vitest behavior.

Configuration admission in [launcher.rs](../src/launcher.rs) and [runner.rs](../src/runner.rs) must distinguish Vitest setup/projects/provide from the separately tested Jest global-hook path. Jest globalSetup tests passing do not validate the plain Vitest globalSetup field.

## Reproduce

Run from the repository after installing the locked dev dependencies and building turbo-test with the prepared release SDK/DOM source graph:

```sh
python3 scripts/agent/vitest-parity-audit.py --work /private/tmp/tt-vitest512-api --report /private/tmp/tt-vitest512-api.json
python3 scripts/agent/vitest-flow-audit.py --work /private/tmp/tt-vitest512-flow --report /private/tmp/tt-vitest512-flow.json
```

Both audit commands exit **1** when a mismatch exists; **2** or an exception means reference/inventory validation failed. A diagnostic red result is not a claim that the suite conforms. Use a fresh scratch work directory per concurrent run. Profiles default to node and jsdom; `--profiles node` selects one. `--binary` selects the exact native executable.

The [API fixtures](../tests/data/vitest-512-audit), [API driver](../scripts/agent/vitest-parity-audit.py) and [runner scenarios/driver](../scripts/agent/vitest-flow-audit.py) retain executable reproductions. Machine data: [API evidence](evidence/vitest-5.1.2-api-audit.json), [runner evidence](evidence/vitest-5.1.2-flow-audit.json), [ranked index and source hashes](evidence/vitest-5.1.2-gap-index.json).

## Matched controls and scope

Matched controls include explicit clearMocks:false and restoreMocks, awaited promises, direct assertion-count guards, retry and skip behavior, failed/finished hook order, setup-file order, simple dependency fixtures, mock settled results and promise implementations, spy disposal, ordinary automocking/autospying, schema/custom matchers, Map/Set equality and basic fake timer ordering. A matching simple fixture value does not establish correct teardown or scope behavior.

This sweep covers the native runner's Vitest contract in Node/jsdom, not browser providers, browser UI, benchmark performance, coverage-provider reports, all Vite plugins, multi-process worker execution or full TypeScript declaration compatibility. The benchmark fixture and artifact API findings are presence checks. The producer's previously recorded DOM legacy TextDecoder failure remains separate from these Vitest findings. No production source changed during this audit; the measured native binary is from commit `3dc67dcb71c5bbc568f2e65414eec4d7a368e189`.

## Documentation sweep

A requested sub-agent checked and corrected README.md, vitest.compat.md, docs/JEST-AND-NODE.md, docs/BUILDING.md, docs/CLI.md, docs/CONFIGURATION.md and docs/AGENTS.md. Changes cover stale release labels/pins, the actual reviewed local build graph, implemented Node/VM/core modules, the configured 99.75% Rust floor, bounded Jest support and the newly measured Vitest gaps. Historical receipts remain historical. The configured coverage floor itself was unchanged.

The docs also identify two existing CI wiring limits: the release-SDK action restores SDK assets but does not prepare the reviewed DOM source overrides, and the macOS PR matrix special-cases release/0.8.8. This sweep does not change those workflows. Existing npm tests passed: **213 passed, 2 existing platform skips**. Production branch-coverage receipts from the preceding Jest audit remain scoped to that audit; they do not prove these open Vitest gaps fixed.
