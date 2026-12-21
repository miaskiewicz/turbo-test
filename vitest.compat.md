# Vitest compatibility

Turbo-test runs supported Vitest test APIs in its own Rust/V8 runtime. It does not
load the real Vitest runner. DOM suites use turbo-dom; Node suites use the native
Node compatibility layer. This guide describes the current release branch, including
explicit v0.8.11 candidate modes. All root manifests and lock versions are 0.8.11;
publication remains pending.

## Run a suite

```sh
npm install --save-dev @miaskiewicz/turbo-test
npx turbo-test
npx turbo-test src/button.test.tsx --jobs 4
```

Existing imports from `vitest` resolve to the runner's API. Globals and explicit
imports are supported. See [CLI and discovery](docs/CLI.md), [configuration](docs/CONFIGURATION.md),
[TypeScript declarations](docs/CLI.md#typescript-types-bundled-subset), and the separate
[Jest/Node contract](docs/JEST-AND-NODE.md). Finding a package never enables a new mode.

## Supported behavior

| Area | Tested scope |
| --- | --- |
| Tests and hooks | Nested suites, selection, parameterized tests, retries, skip/fail modes, task context, and supported `aroundEach`/`aroundAll` lifecycle forms. |
| Assertions | Chai-backed expect, custom/soft assertions, independent local expect state, assertion counts, awaited promise assertions and failure tracking for unawaited assertions. |
| Polling | Hard deadlines, timeout cancellation and cancellation context. A late successful callback does not erase a timeout. |
| Test tags | The `tags` option of tests and describes, `@module-tag` file tags, `test.tags` definitions with every test option (`skip`, `only`, `todo`, `fails`, `concurrent`, `timeout`, `retry`, `repeats`, `meta`) and `priority`; non-literal values are an error, `--tagsFilter` / `test.tagsFilter` expressions with `*` wildcards, `strictTags`, and the JSON reporter's `tags`. Not `--list-tags` or cross-project tag merging. See [test tags](docs/CLI.md#test-tags). |
| Fixtures | Dependency injection, test/worker scope, automatic fixtures, option tuples and setup/body/cleanup lifetimes. Unsupported forms fail explicitly. |
| Mocks | Function/class mocks, spies, conditional `vi.when`, object graph identity, reset/restoration, module factories and supported hoisting. Nested invalid hoisted calls fail collection. |
| Timers | Supported fake timers, Date/Temporal clock controls and exclusions. Real engine I/O stays separate from fake user jobs. |
| Setup/config | Supported literal global setup/teardown, cleanup returns, static provide/inject and setup-provided rich values. Jest hooks have their own implementation and tests. |
| Snapshots | File/inline snapshots, property matchers and supported serializer hooks. Error snapshots require a throwing callback or supported promise assertion; normal returns cannot create snapshots, even with `-u`. |
| Benchmarks/artifacts | Supported context benchmark and artifact APIs. Tinybench 6.2.3 is embedded and loads only when benchmarks run. |
| Coverage | Native V8 data with source mapping, derived statement/branch reports, thresholds and supported output formats. See the CLI for include/exclude and coverage-all behavior. |

Vitest and Jest keep different mock-reset, namespace, teardown and asynchronous-error
contracts. This table is a tested subset, not full upstream API or compiler parity.

## Opt-in plugin modes

The [candidate feature matrix](docs/RELEASE-NOTES-v0.8.11.md#choose-only-the-modes-your-suite-needs)
lists all 17 groups, flags and guides. Shared plugin guides hold their own examples
and limits rather than duplicating them here:

- [Matchers/Emotion](docs/PLUGIN-MATCHERS.md), [fetch/storage/date mocks](docs/PLUGIN-MOCKS.md),
  [deep/WebSocket mocks](docs/PLUGIN-DEEP-WEBSOCKET.md).
- [Canvas mocks](docs/PLUGIN-CANVAS-MOCK.md), [real axe accessibility](docs/PLUGIN-AXE.md),
  [Vue and serializers](docs/PLUGIN-VUE-SERIALIZERS.md).
- [Transforms](docs/compat/TRANSFORM-PLUGINS.md), [SVGR](docs/SVGR-COMPAT.md),
  [reporters](docs/PLUGIN-REPORTERS.md).

The default config reader handles documented static forms. The explicit transform
modes add selected real config/helper evaluation; they do not run arbitrary Vite
hooks or a complete Babel/SWC/type-checking pipeline. Browser providers, browser UI
and an interactive watch server are not provided. Leading watch/dev tokens remain
run aliases. Coverage and source maps retain the documented transform limits.

## Failure and cleanup rules

Unhandled errors fail the run by default. `dangerouslyIgnoreUnhandledErrors` can keep
diagnostics while allowing an otherwise passing Vitest run; CLI false overrides
config. Assertions, hooks, module loads, coverage and Jest task failures still fail.

Clean up listeners, timers and imported mock state when reusing isolates. Fresh
isolates and reused workers have different lifetimes; a passing single-file check
does not prove cross-file reset behavior. Snapshot update settings respect CI.

## Validation and reproductions

The pinned reference is Vitest 5.1.2 on Node 26.11.0, with jsdom 31.0.1 used for
independent reference fixtures. Turbo-test DOM execution still uses turbo-dom.
Old Vitest-version receipts remain scoped to their recorded inputs.

The original 2026-12-08 audit found 26 families across 186 comparisons. Those were
pre-fix results, not current open-gap claims. The later paired fix batch and two
review rounds cover assertion ownership/polling, mock graphs/classes, fixture and
around-hook lifetimes, setup/provide and benchmark/artifact behavior. Retained
machine receipts preserve both red and green evidence:

| Receipt | Use |
| --- | --- |
| [API red baseline](docs/evidence/vitest-5.1.2-api-audit.json), [flow red baseline](docs/evidence/vitest-5.1.2-flow-audit.json), [family index](docs/evidence/vitest-5.1.2-gap-index.json) | Original repro IDs, findings and source hashes. |
| [Paired final results](docs/evidence/vitest-5.1.2-final-paired.json), [validation](docs/evidence/vitest-5.1.2-validation.json), [changed branches](docs/evidence/vitest-5.1.2-changed-branches.json) | Source-bound fix/review proof, not current whole-project acceptance. |
| [v0.8.11 changed-code receipt](docs/evidence/opt-in-0811-coverage.json) | Exact newer source scope and measured line/branch gates. |

Run the current source against the real pinned fixtures after preparing dependencies
and a matching native build. Use fresh scratch paths and an explicit binary:

```sh
python3 scripts/agent/vitest-parity-audit.py --work /private/tmp/tt-vitest-api --report /private/tmp/tt-vitest-api.json
python3 scripts/agent/vitest-flow-audit.py --work /private/tmp/tt-vitest-flow --report /private/tmp/tt-vitest-flow.json
```

Both drivers accept `--binary` and `--profiles`; their defaults compare Node and DOM
profiles. Exit 1 means a measured difference; exit 2 or an exception means reference
or inventory validation failed. A deliberate negative fixture is not itself a runner
failure. Native regressions live in `tests/vitest_v5_parity.rs` and adjacent targets.

Historical decoder failures and timing samples keep their original source labels.
The runner's later FileReader host-decoder fix does not establish full producer
TextDecoder encoding support. Local changed-code coverage does not replace Linux's
99.75% whole-project gate or cross-platform release checks. See [building](docs/BUILDING.md)
and [releasing](RELEASING.md) for current acceptance requirements.
