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

The v0.8.8 candidate resolves the published turbo-dom, layout, browser-env and raster
0.8.8 crates, turbo-dom-tiny-skia 0.11.4 and turbo-dom-v8 158.0.0 (V8 15.8.62.31).
No generated source directory or Cargo path/Git patch is required. The published V8
fork requires its matching checksum-pinned SDK inputs explicitly. Restore the permanent
SDK using the helper from immutable turbo-dom release source `82d00da4e3a320aa9a18325f610c13a4fc233db2`:

```sh
git clone https://github.com/miaskiewicz/turbo-dom /tmp/turbo-dom-sdk-source
git -C /tmp/turbo-dom-sdk-source checkout 82d00da4e3a320aa9a18325f610c13a4fc233db2
python3 /tmp/turbo-dom-sdk-source/crates/turbo-dom-v8/scripts/release_sdk_158.py \
  --out /tmp/turbo-test-sdk --target "$(rustc -vV | sed -n 's/^host: //p')" \
  --variant default > /tmp/turbo-test-sdk.env
set -a
. /tmp/turbo-test-sdk.env
set +a
```

For Ubuntu 22.04 x64, use the baseline source build below. The helper verifies the permanent bundle and both file hashes before printing the four
SDK environment values. This checkout supplies only release metadata/tools, not Cargo
dependencies. CI uses `.github/actions/release-sdk` for the same restore.

### Linux x64 on Ubuntu 22.04

The original published x64 SDK references newer-glibc C23 functions. Our Linux x64
release job uses a verified SDK built from the **same pinned V8 158 sources** on
Ubuntu 22.04, instead of using that archive. The other platform SDKs remain unchanged. No
published turbo-dom crate, tag or asset is modified, and no new turbo-dom release
is required. The final ELF must still pass the GLIBC 2.35 ceiling.

To reproduce that SDK build on Ubuntu 22.04 x64 (requires sudo for build tools),
skip the prebuilt SDK restore above and use:

```sh
git -C /tmp/turbo-dom-sdk-source checkout 046cc17982980d90725e3c844f2c0c26af2b5022
python3 scripts/verify-v8-source-identity.py /tmp/turbo-dom-sdk-source
export RUNNER_TEMP="$(mktemp -d)"
export GITHUB_ENV="$RUNNER_TEMP/toolchain.env"
bash /tmp/turbo-dom-sdk-source/crates/turbo-dom-v8/scripts/install_linux_158_prerequisites.sh
bash /tmp/turbo-dom-sdk-source/crates/turbo-dom-v8/scripts/install_linux_x64_bindgen_158.sh
set -a
. "$GITHUB_ENV"
set +a
GN_ARGS=use_sysroot=false NUM_JOBS=2 CARGO_BUILD_JOBS=2 \
  bash /tmp/turbo-dom-sdk-source/crates/turbo-dom-v8/scripts/build_158_sdk.sh \
  "$RUNNER_TEMP/v8-source" "$RUNNER_TEMP/v8-target" default > "$RUNNER_TEMP/sdk.env"
set -a
. "$RUNNER_TEMP/sdk.env"
set +a
```

The immutable tools revision includes the explicit Clang/libclang 21 setup and a
real header parser preflight before GN. The turbo-test source-identity guard
requires the exact source/patch/generated identity from published V8 158.0.0.
CI records the built archive/binding hashes and retains SDK diagnostics on failure.
The SDK build can take roughly 45–100 minutes on a hosted two-job builder.

CI first restores an exact SDK cache key from `scripts/v8-linux-sdk.json`, or downloads
its pinned CI artifact. It verifies the artifact ZIP, locked V8 crate checksum, SDK
archive, binding and GN arguments before reuse. No partial cache-key matches are used.
All recorded toolchain fields are checked; only bindgen's build-local executable digest
may vary because it embeds random Cargo temp paths. The original receipt is preserved.
Corruption fails the job. A genuinely missing/expired artifact triggers the pinned source
build and fresh verification; it never silently accepts new SDK output hashes.

The completed SDK is saved before runner tests, so an unrelated test failure does not
force another V8 build. Every runner still compiles/links and runs the full tests,
GLIBC 2.35 guard, one-V8 guard and normalized crate-package verification. The existing
120-minute build limit and coverage floor are unchanged. Release PRs run all four
platforms directly; a duplicate manual workflow is unnecessary.

Use the locked graph and confirm it links one V8:

```sh
cargo build --release --locked
bash scripts/check-single-v8.sh
```

Internal builds may reuse independently verified `RUSTY_V8_ARCHIVE`,
`RUSTY_V8_ARCHIVE_SHA256`, `RUSTY_V8_SRC_BINDING_PATH` and
`RUSTY_V8_SRC_BINDING_SHA256` inputs. Those local overrides do not prove a clean
portable install; release CI and normalized-package checks remain required.
The old `prepare-local-dom.py` helper is for reviewed pre-publication graphs,
not this registry graph. Remove only its generated overrides before building;
preserve unrelated Cargo settings. Historical benchmark receipts retain their
recorded graph and are not new measurements of the registry candidate.
See [the release procedure](../RELEASING.md) before tagging or publishing.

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
  the native DOM compatibility fixtures on linux x64. Release PRs from `release/0.8.8`,
  manual runs and `v*` tag pushes also run aarch64-apple-darwin; ordinary PRs omit it.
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
