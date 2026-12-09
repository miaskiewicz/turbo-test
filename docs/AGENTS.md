# Agent workflow

Start with the [README](../README.md) and [build guide](BUILDING.md).
The 0.8.10 release branch is a local release candidate. Confirm registry/tag state
before publication; branch inclusion is not a publication receipt.
Historical receipts apply only to their recorded source and dependency graph.

## Build and run

The current RC uses a reviewed DOM 0.8.10 source pin and the V8 158 fork.
Prepare the exact clean producer checkout and generated overrides for the local lock graph;
SDK restoration and dependency source preparation are separate steps.
Follow [source preparation](BUILDING.md#where-it-sits-turbo-dom-is-the-shared-base).
The build script preserves explicit `RUSTY_V8_*` inputs; it does not guess an SDK archive.

```sh
npm ci
scripts/agent/build-release.sh
scripts/agent/run-app.sh ../my-app
```

The build helper uses an isolated target and stages Cargo’s reported executable into
`bin/`, including Windows `.exe`. This matters because the launcher prefers a staged
binary. A standalone native invocation needs `TURBO_CHAI` pointing to chai’s `index.js`;
the launcher and `run-app.sh` set it for normal use.

## Environment and optional work

Node tests start with backend built-ins; DOM tests activate supported backend facilities
on first use. DOM media/animations follow the configured jsdom-style defaults.
`--chrome-media` and `--css-transitions` opt into browser-style behavior, not a jsdom
fallback. See [runtime switches](CONFIGURATION.md).

Raster callbacks, Vue compilation and the legacy addon bridge require explicit opt-in.
Ordinary tests do no raster capture/layout/painting. The bridge adds process/call cost.
[Jest and Vitest retain separate contracts](JEST-AND-NODE.md).

## Checks and measurements

Run the [configured gates](BUILDING.md#gates-and-ci). Rust source coverage is a Linux
LLVM/tarpaulin gate at **99.75%**; passing local tests or Windows tests is not proof of
coverage. Both Rust/JS complexity limits are **7**, with no allow-list. Add real behavior
assertions and keep the floor/exclusions unchanged.

For benchmarks, freeze the source/SDK, test inventory, worker count and cache policy.
Use independent warmed caches for a warm comparison, or explicitly clear them for a cold
comparison. Record wall and child CPU time, both orderings and background load. Do not mix
cold/warm cohorts or discard runs because the result is unfavorable. Coordinate heavy
work before timing; the older helper’s load-average threshold is not proof of idle CPUs.

Use [the reusable profiling workflow](PERFORMANCE-PROFILING.md) for native/V8 stacks
and process-tree resources. Keep diagnostic captures separate from ordinary A/B timings.
Commit compact JSON and Markdown findings under `docs/evidence/perf-<label>/`; retain raw
profiles at a recorded persistent location. Recapture for a changed source/dependency graph.

## Dependencies and release safety

Prepare all DOM overrides together with `scripts/agent/prepare-local-dom.py`; never edit
Cargo’s global Git cache. Preserve unrelated user configuration. The old pin-drop helper
is not a complete registry migration procedure: direct exact-version requirements and
local overrides must be handled together. Follow [RELEASING.md](../RELEASING.md) after the
required packages are actually published.

Keep the one-V8 check green. Versions in both manifests and both lock roots must agree;
every release needs its changelog entry. Never bypass commit hooks. Commit/push, PR/main
merge, and tag/publication are distinct actions requiring the user’s applicable direction.
