# Source builds and development

[Back to README](../README.md). Details for the 0.8.8 release candidate; see the
[release notes](RELEASE-NOTES-v0.8.8.md) for changes and validation scope.

## Where it sits: turbo-dom is the shared base

Since 0.6.0 the browser engine lives in one place,
[miaskiewicz/turbo-dom](https://github.com/miaskiewicz/turbo-dom), and three products consume it:

| turbo-dom crate | what it is | used by |
|---|---|---|
| `turbo-dom` | the Rust DOM (`rtdom`, html5ever), selector engine, CSSOM | turbo-test, turbo-html2pdf, turbo-surf |
| `turbo-dom-browser-env` | `window` / `document` / CSSOM / forms / events bound to V8 | **turbo-test**, turbo-surf |
| `turbo-dom-v8` (158.0.0) | turbo-dom's rusty_v8 fork (interceptor `ShouldThrowOnError` fix) | **turbo-test**, turbo-surf |
| `turbo-dom-layout` | HTML/CSS layout | turbo-html2pdf, turbo-surf |
| `turbo-dom-raster` | synthetic screenshots | turbo-surf, opt-in turbo-test |

The local v0.8.8 candidate coherently pins turbo-dom revision
`dfce660f99b15de6c327c14154d2c872c46e1eba` and V8 158.0.0 (15.8.62.31), including
DOM Fast API paths. `scripts/check-single-v8.sh` keeps exactly one V8 in the graph.
Generated V8 and Tiny-Skia sources plus a matching verified V8 SDK are local build
requirements; this is not a portable published dependency claim. Binding fixes and
browser controls live in [turbo-dom](https://github.com/miaskiewicz/turbo-dom).

Use a clean producer checkout at the exact revision in `Cargo.toml` to prepare all
local DOM overrides together:

```bash
python3 scripts/agent/prepare-local-dom.py \
  --producer /absolute/path/to/turbo-dom --prepare --download
```

This verifies the checkout and generated source hashes, then writes an ignored local
`.cargo/config.toml`. It refuses to overwrite an unrelated Cargo configuration.
Source preparation does not build or choose a V8 SDK: retain the matching verified
`RUSTY_V8_ARCHIVE`, `RUSTY_V8_ARCHIVE_SHA256`, `RUSTY_V8_SRC_BINDING_PATH` and
`RUSTY_V8_SRC_BINDING_SHA256` inputs before building. Use the prepared checkout rather
than editing Cargo's global Git cache. See [the release procedure](../RELEASING.md)
before tagging or publishing. Earlier performance receipts remain tied to their
recorded `9e34ed08` graph; they are not new measurements of this candidate.

## How it works

- **Transform** — per-module oxc/esbuild → CJS; node_modules bundled once per package (Vite-style),
  cached on disk.
- **DOM** — [turbo-dom](https://crates.io/crates/turbo-dom)'s native `rtdom` (html5ever parser),
  bound directly to V8 by the turbo-dom-browser-env crate.
- **Mocks** — `vi.mock` (sync + async factories), hoisting, `vi.spyOn`, `vi.fn`, `vi.hoisted`,
  `importActual`, jest-dom matchers — all supported.
- **Parallelism** — work-stealing across `--jobs` workers; duration-aware slowest-first ordering.

## Requirements

`node >= 18`. Prebuilt binaries ship for macOS arm64, Linux x64 and arm64 (glibc) and Windows
x64. musl (Alpine) is not built — the prebuilt V8 is glibc-only; `cli.js` prints build-from-source
instructions (`cargo build --release` in this repo, with a Rust toolchain) on platforms without a
binary.

## Developing

`npm ci` works with npm 10 and npm 11 (CI installs the committed `package-lock.json` with both and
fails if either rewrites it). Run it before the Rust tests: the CLI integration tests in `tests/`
link the repo's esbuild/typescript installs into throwaway fixture projects and spawn the real
`turbo-test` binary against them.

```sh
npm ci
cargo test --locked          # unit + CLI integration tests
npm test                     # node --test test/*.mjs (CLI compat + tsc type checks)
npm run test:vue-oracle       # real @vitejs/plugin-vue / Vitest component controls
cargo tarpaulin              # line-coverage gate (tarpaulin.toml, fail-under = 99.80)
cargo fmt --check            # CI job `lint`, with:
cargo clippy --all-targets -- -D warnings
npm run complexity:rust      # CI job `complexity / rust (cc <= 7)` (needs cc-check, below)
npm run complexity:js        # CI job `complexity / js (cc <= 7)`
```

### Gates and CI

Branch CI runs automatically when a PR is opened, reopened, or updated, regardless
of its target branch. Branch pushes without an open PR do not start CI. To run CI
without a PR, use **Actions → CI → Run workflow** and select the branch, or run:

```sh
gh workflow run ci.yml --repo miaskiewicz/turbo-test --ref main
gh run list --repo miaskiewicz/turbo-test --workflow ci.yml --branch main --event workflow_dispatch
```

Replace `main` with your branch. It must contain the `workflow_dispatch` trigger;
use a branch that already contains the workflow trigger. Manual CI on a branch does not
publish packages; `v*` tag publishing remains enabled.

- **Pull requests** (`.github/workflows/ci.yml`): the `build` job builds and runs the Rust tests on
  ubuntu (x64, arm64) and Windows x64, plus the smoke test, the CLI compatibility/type tests and
  the native DOM compatibility fixtures on linux x64. The aarch64-apple-darwin build runs only on
  manual CI runs and `v*` tag pushes.
- **Windows experimental — nonblocking.** The separate `windows-experimental.yml`
  workflow installs dependencies, builds the runner and runs locked Rust tests on
  Windows, including platform path fixtures. Its actual results are informational;
  it does not weaken the existing release binary matrix.
- **Coverage — blocking.** `coverage` (ubuntu) runs `cargo tarpaulin` (Llvm engine) and fails
  below `fail-under = 99.80` line coverage. Subprocess runs of the instrumented binaries are
  attributed through `tarpaulin.toml`'s `objects`; the `#[path]` unit-test modules are excluded.
- **Lint — blocking.** `cargo fmt --check` and `cargo clippy --all-targets -- -D warnings`;
  `npm-lockfile` checks the lock under npm 10 and 11.
- **Complexity — blocking (since 0.8.0).** Every function has cyclomatic complexity <= 7 (one
  limit, no allow-list, no baseline). A failing job lists the functions over the limit in its step
  summary. Rust uses turbo-html2pdf's `cc-check` over every
  tracked `.rs` file, installed from its home at the rev CI pins:

  ```sh
  cargo install --locked --git https://github.com/miaskiewicz/turbo-html2pdf \
    --rev 923c89f791f3a89cb089a59626a25cef0a9cbd5f cc-check
  ```

  JS uses oxlint's `complexity` rule (`oxlint@1.87.0` via npx; `.oxlintrc.complexity.json`) over
  `cli.js`, `index.js` and `src/runtime.js`.
- **Release** (`v*` tag): `release-guard` (no `[patch]`, no git sources, versions equal the tag),
  then the npm and crates.io publish jobs ([RELEASING.md](../RELEASING.md)).
