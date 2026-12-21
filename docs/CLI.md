# CLI, coverage, types and integrations

[Back to README](../README.md). Scope: the registry-only 0.8.10 release. See the
[changelog](../CHANGELOG.md#0810--2026-12-10) and
[Jest/Node audit receipt](evidence/jest-node-parity-v0.8.10.json) for changes and validation scope.

## v0.8.11 candidate work

The local release branch adds explicit compatibility modes. Defaults remain as
before. See the [complete flag and limit table](RELEASE-NOTES-v0.8.11.md) before
enabling one. This branch is not a published 0.8.11 package; final source, coverage
and release gates remain pending.

For example, `TURBO_REPORTER_COMPAT=1 turbo-test --reporter html --outputFile
reports/tests.html` selects the opt-in HTML test report. `--coverage-reporter html`
still means the separate HTML coverage report. See [reporter options](PLUGIN-REPORTERS.md)
for supported names, environment options and errors.

## Coverage

```bash
npx turbo-test --coverage                       # line+func+branch+stmt → coverage/lcov.info, coverage-summary.json + a summary
npx turbo-test --coverage-dir build/cov         # custom output dir (implies --coverage)

# gate CI on thresholds (non-zero exit when unmet); --coverage-per-file applies them to each file
npx turbo-test --coverage --coverage-per-file \
  --coverage-thresholds lines=90,functions=80,branches=80,statements=90

# pick reporters (default: lcov,json-summary,text). html is opt-in.
npx turbo-test --coverage --coverage-reporter lcov,json-summary,text,html

# also report source files no test loaded, at zero (the include globs define the surface)
npx turbo-test --coverage --coverage-all --coverage-include 'src/**/*.{ts,tsx}'
```

Coverage uses **V8's native precise coverage** (the engine's own per-function/block counters via
the Inspector `Profiler` domain — the same source c8 uses) — not Istanbul-style source
instrumentation. Byte ranges are mapped back to your original `.ts`/`.tsx` lines through esbuild
source maps, emitted only under `--coverage`. Reports **line + function + branch + statement**
coverage as standard **lcov** (`coverage/lcov.info` — `DA`/`LF`/`LH`, `FN`/`FNDA`/`FNF`/`FNH`,
`BRDA`/`BRF`/`BRH`; consumable by Codecov, `genhtml`, VS Code Coverage Gutters, etc.) plus a
terminal summary:

```
 Coverage — 11 files (lines | funcs | branches | stmts)
  100.00% ln  100.00% fn  100.00% br  100.00% st   src/analytics/useAnalytics.ts
   97.31% ln   85.00% fn   78.00% br   96.40% st   src/theme/components.ts
  ------
   99.13% lines (796/803)   82.93% fns (34/41)   80.00% branches (...)   98.7% stmts (...)   → .../coverage/lcov.info
```

Branch coverage parses each source file with [oxc](https://oxc.rs) to find decision points
(`if`/`else`, `?:`, `&&`/`||`/`??`, `switch`) and correlates each arm with V8's block counts mapped
back through the source map — so it's real per-arm branch data (not block-as-branch). **Statement**
coverage reuses that same oxc pass (one parse, no extra cost) to locate each **executable**
statement and correlate it with V8's covered ranges. Following Istanbul, declarations are not
statements — `import`/`export`, `function`/`class` declarations (those are function coverage), and
TS type-only decls are excluded; the statements inside them still count. lcov has no statement
field, so statements appear in the json-summary / text / html reporters only.

node_modules and test/spec files are excluded. Coverage runs the fresh isolation path.

**Thresholds & gating.** `--coverage-thresholds lines=90,functions=80,branches=80` fails the run
(non-zero exit) when any metric is unmet; add `--coverage-per-file` to enforce them on *every*
reported file (offending files + the failing metric are printed). When a `vitest.config.*` defines
`test.coverage.thresholds`, those numbers are honored automatically — flags are optional and win
when both are present. Gateable metrics are **lines / functions / branches / statements**.
Under `--coverage`, **0 instrumented files is a hard failure** (non-zero exit), never a vacuous
`0/0` pass — so a misconfigured `include` that covers nothing can't show up as green.

**Reporters.** `--coverage-reporter` takes a comma list — `lcov`, `json-summary`, `text`, `html`
(default `lcov,json-summary,text`). `json-summary` writes a vitest/c8-shaped
`coverage-summary.json` (`total` + per-absolute-path `{lines,statements,functions,branches}` with
`{total,covered,pct}`); `html` writes a browsable `coverage/index.html`.

**Scoping the report.** `test.coverage.include` / `test.coverage.exclude` globs from the vitest
config are applied to the report set automatically (or pass `--coverage-include` /
`--coverage-exclude` directly). Globs support `**`, `*`, `?`, and `{a,b}` brace alternation
(`src/**/*.{ts,tsx}`). To exempt a single file, add a
`/* turbo-test-coverage-ignore-file */` comment near its top.

**Unexecuted files (`--coverage-all`, 0.8.3+).** By default the report lists the files the tests
loaded. `--coverage-all` (or `test.coverage.all: true`) adds every source file the include globs
match that no test loaded, with its statements, functions and branches at zero, so totals and
thresholds reflect the whole surface. Like vitest, it leaves out test / spec / bench files, `.d.ts`,
tools' config files (`vite.config.ts`, …), `test/` / `tests/` at the root, `__tests__` /
`__mocks__`, non-JS/TS files and files with the ignore comment; symlinked directories are not
followed. Without an include glob it adds nothing.

**Speed.** Collection is opt-in and runs ~2–3× slower than a plain run (V8 block coverage keeps
code un-optimized to count blocks) — in line with vitest's own coverage. Normal runs are completely
unaffected (no `--coverage` → no inspector, no source maps, identical transform cache). Branch
coverage and a per-worker speedup for `isolate: false` projects are tracked separately.

**Precision vs Istanbul.** This is V8 coverage, so execution *counts* are exact and collection is
near-free — but it measures compiled bytecode mapped back through source maps, where Istanbul
instruments the source AST directly. At the **line** level the two are comparable (our esbuild maps
are clean). For **branches**, turbo-test pairs oxc decision points with V8 block counts for real
per-arm data — including braceless early-return `if (c) return x;` and an `if` with no `else`
(the then-count is sampled at the consequent like vitest's v8 provider does, where V8 drops the
range of a consequent that always ran; the implicit-else arm is the `if`'s count minus it, not
stuck at 0). Top-level module code is counted (statements and branches), esbuild's ESM export
getters are not reported as functions, and lines of switch cases that never ran read 0. Istanbul
still resolves a few exotic shapes more finely; if you need that exhaustive gate, keep an
Istanbul/vitest job alongside.

## CLI

`--node-features 22|24|26` selects the Node feature baseline (default 22). It wins over
`TURBO_NODE_FEATURES`, which wins over `test.nodeFeatures`. This controls supported
feature exposure; it does not turn the runner into a full Node installation.

```
turbo-test [files...] [--jobs N] [--shard i/n] [--reporter json]
           [--changed [ref]] [--since-last-run]
           [--coverage] [--coverage-dir DIR]
           [--coverage-thresholds lines=,functions=,branches=] [--coverage-per-file]
           [--coverage-reporter lcov,json-summary,text,html]
           [--coverage-include GLOB] [--coverage-exclude GLOB] [--coverage-all]
```

No file args → discovers test files. If a `vitest.config.*` is found, turbo-test honors its
**`test.include` / `test.exclude`** globs (so e.g. Playwright `*.spec.ts` under `e2e/` are skipped
exactly like vitest); otherwise it uses vitest's defaults, include `**/*.{test,spec}.?(c|m)[jt]s?(x)`
and exclude `**/node_modules/**, **/.git/**` (a config `exclude` replaces that default, as in
vitest). With `--root`, files are named relative to the root. Flags pass through to the native binary. Every
value flag takes either form, `--reporter json` or `--reporter=json`.

`--changed [ref]` uses Git changes and the static import graph to select affected tests;
without a ref it includes staged, unstaged, and untracked files. A ref compares from its merge
base with HEAD. It follows literal imports,
requires, configured aliases, setup files, and Jest global setup/teardown scripts and their static imports. Deleted files and project configuration changes
conservatively select all tests. Computed expressions (including quoted-prefix concatenation) trigger conservative selection
when they cannot be resolved statically. Changes to a forced `--config` file or its static
transitive imports also select all candidates.

`--since-last-run` records each executed test file's dependencies, including dynamic imports,
setup files, Jest global setup/teardown scripts and snapshots, without Git. Runtime imports
from teardown also participate. It tracks the resolver's actual package manifests, symlink
identities and missing candidates, so retargeted imports and newly higher-priority modules
remain eligible. Files that failed, files with changed/deleted inputs and files without a
recorded run are rerun; a failing global teardown keeps the run eligible.
Only runs with this flag update history, and filters, shards and bail update only files that
actually ran. Older incomplete records stay eligible until a complete test-file run writes
current dependency metadata. History lives in `node_modules/.cache/turbo-test` under the
project root (`--root`, or the current directory).
When both flags are supplied, the last-run provider is used, as in Vitest.
Arbitrary files read directly through filesystem APIs are not tracked unless they are also
imports or registered Vite watch files.

For Vite configurations that can contain plugins, affected-test selection also invokes the
project's installed Vite in a short-lived Node process to collect files registered through
`this.addWatchFile()`. Test execution remains native. If Node or Vite is unavailable, a plugin
fails, or the graph is incomplete, `--changed` runs all candidates and `--since-last-run`
keeps them eligible for the next run; the CLI prints a warning. This helper loads the Vite
configuration and runs its plugin hooks, so those hooks have the same side effects they have
when Vite transforms modules.

## Test tags

`--tagsFilter <expression>` (also `--tags-filter`) runs only the tests whose tags satisfy the
expression, as Vitest's does; a test left out is reported skipped, and a describe with no test
left runs none of its hooks. Repeat the flag to require every expression. The flag replaces
`test.tagsFilter` (an array of expressions) from the config.

An expression combines tag names with `&&` / `and`, `||` / `or`, `!` / `not` and parentheses,
and a `*` in a name matches any characters: `db && !slow`, `(unit || e2e) and not flaky`,
`unit-*`. Every name or wildcard must match a tag the config defines (`test.tags`), and a
malformed expression is an error that fails every file with Vitest's message. Vitest's
tokenizer never returns on a lone `&` or `|`, where turbo-test reports
`Invalid tags expression: unexpected "&"`.

Tags come from the `tags` option of `test` and `describe` (a string or an array), from
`@module-tag <name>` comment lines of the file, and from the enclosing describes; a task has
all of them. The JSON reporter lists them as each test's `tags`.

`--strictTags` / `--no-strictTags` (default on; also `--strict-tags`) set whether a tag the
config does not define is an error when the file is collected, as `test.strictTags` does.

A tag definition takes Vitest's test options, which apply to the tests with the tag: `timeout`,
`retry` (a number), `repeats`, `concurrent`, `skip`, `only`, `todo`, `fails` and `meta`, plus `name`,
`description` and `priority`. A test's own options win over its tags', and the tags' win over its
describes'; of two tags the lower `priority` number wins. `skip: true` on a tag skips its tests.

The config is parsed, not run. Every value of `test.tags` must be a literal (numbers may use `_`
separators), inside a plain object or a function that returns one; a value such as `skip: !LIVE`,
an option this runner does not apply, or a value of the wrong type stops the run with an error naming
the tag and the option. Nothing is skipped silently.

Not supported: `--list-tags`, a `retry` object, and tags merged across projects.

## Benchmarks

`npx turbo-test bench` runs `*.bench.*` and `*.benchmark.*` files. Positional
filters narrow those files. Ordinary `*.test.*` files stay out of benchmark runs,
including projects with a neighboring Jest config. The command uses the Vitest 5
**test-context** benchmark API:

```js
import { test, expect } from 'vitest';

test('work', async ({ bench }) => {
  const result = await bench('sum', () => 1 + 1).run({
    time: 100, iterations: 10, warmup: false,
  });
  expect(result.state).toBe('completed');
});
```

The native binary embeds Tinybench 6.2.3; consumers need no separate Tinybench
runtime package. Paired checks cover measured runs, comparisons, baselines and
custom providers. Wider benchmark acceptance and performance claims need separate
measurements. This does not claim support for every upstream benchmarking mode.

## Programmatic

```js
const { run } = require('@miaskiewicz/turbo-test');
const { status } = run(['src/a.test.ts'], { jobs: 8, env: { TURBO_REUSE_ISOLATE: '1' } });
process.exit(status);
```

## Vue 3 Single File Components

Vue SFC loading is off by default, including projects declaring `@vitejs/plugin-vue`.
Enable it explicitly for a Vue test run:

```sh
TURBO_VUE=1 npx turbo-test
```

Use the `jsdom` test environment when mounting components into the DOM. The loader uses the
project's real `vue/compiler-sfc` (or `@vue/compiler-sfc`), then oxc for TypeScript lowering.
It supports `<script setup lang="ts">`, ordinary TypeScript scripts, templates and scoped CSS
through both import and require graphs. Local extensionless `.vue` resolution is enabled only
for opted-in projects. `TURBO_VUE=0` disables it explicitly. With the flag unset, Vue
resolution and compiler hooks stay disabled; no plugin-manifest or Vue-file discovery runs.

This first loader supports inline JavaScript/TypeScript and CSS blocks. External blocks,
preprocessors and CSS modules produce explicit unsupported errors. Vue coverage source-map
composition is not implemented yet, so coverage runs that load an SFC fail explicitly rather
than attributing generated render code to incorrect source positions. The standalone compiler
oracle can be checked with `npm run test:vue-oracle` when developing this repository.

## TypeScript types (bundled subset)

turbo-test injects `describe` / `it` / `test` / `expect` / `vi` / `jest` and the hook functions as
globals at run time, and resolves `import … from 'vitest'` (and `'@jest/globals'`) from its own
runtime. For the declaration-covered subset, `tsc --noEmit` can use turbo-test's own `.d.ts` bundle
without retaining `vitest` or `@types/jest` purely for types:

- **`@miaskiewicz/turbo-test/globals`** — ambient globals for the covered subset.
- **`types/vitest.d.ts`** — the `vitest` module surface (for `import … from 'vitest'`).
- **`types/jest-globals.d.ts`** — the `@jest/globals` module surface (for `import … from '@jest/globals'`).

Wire it up in `tsconfig.json` — swap the `types` entry and add `paths` so the bare specifiers
resolve to the shipped shims instead of `node_modules`:

```jsonc
{
  "compilerOptions": {
    "types": ["@miaskiewicz/turbo-test/globals"],   // was: ["vitest/globals"]
    "paths": {
      "vitest": ["./node_modules/@miaskiewicz/turbo-test/types/vitest.d.ts"],
      "@jest/globals": ["./node_modules/@miaskiewicz/turbo-test/types/jest-globals.d.ts"]
    }
  }
}
```

> **Subset, by design.** These declarations widen some matcher/mock arguments to `any`;
> they do not guarantee that every upstream call has precise inference. The current type
> guard covers the new named exports, conditional mocks, class constructors, extended
> fixtures, options overloads, polling callback context and benchmark shapes in
> `types/typetests/vitest-five.test-d.ts`. Runtime probes and declaration tests are separate
> evidence, and neither establishes the entire upstream type surface. Keep matching
> upstream Vitest types when your suite needs declarations outside the bundled subset;
> turbo-test still uses its own runtime.
