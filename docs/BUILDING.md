# Source builds and development

[Back to README](../README.md). Scope: the 0.8.11 release candidate and historical registry builds. See the
[changelog](../CHANGELOG.md#0811--2026-12-19--opt-in-compatibility) and
[Jest/Node audit receipt](evidence/jest-node-parity-v0.8.10.json) for changes and validation scope.

## v0.8.11 release candidate

The local release branch adds explicit compatibility modes. Defaults remain as
before. See the [complete flag and limit table](RELEASE-NOTES-v0.8.11.md) before
enabling one. All five root versions are 0.8.11. This branch is not a published package;
registry availability and final platform/release gates remain separate.

The release graph uses the published `turbo-dom`, `turbo-dom-browser-env`,
`turbo-dom-layout` and `turbo-dom-raster` 0.8.11 packages. Their downloaded crate
bytes match the registry checksums in the lock; see the
[published package receipt](evidence/published-dom-0.8.11.json). No private vendor
replacement or producer checkout is needed. Back up an earlier generated local
Cargo configuration before removing it, and preserve unrelated user settings.
V8 158.0.0 and Tiny-Skia 0.11.4 keep their existing genuine registry checksums.
The local candidate receipts below are historical and keep their exact graph.

The final pin has a [successful build-only receipt](evidence/final-dom-0.8.11-build.json)
from the ordinary source-owned release target with two jobs. It retains exact
archive/SDK/binary hashes; earlier test and coverage receipts keep their own graph.

For feature development, run `npm run plugin-fixtures:install -- --all` after
`npm ci`; each isolated fixture uses its committed lock. This does not install
these optional packages into the root manifest. Detailed feature guides list
upstream and native checks separately.

The [0.8.11 local gate receipt](evidence/release-0.8.11-local.json) records the
verified archive/SDK hashes and actual local results. It distinguishes local
archive package verification from later published-registry acceptance and
four-platform/Linux gates. No local override is shipped in the npm or Rust package.

Run source-tree fixture checks before `cargo package`, or keep its generated
normalized source outside the checkout afterward. That source contains another
copy of the fixtures and can be collected by fixture-path filters. Preserve the
crate and verification evidence when relocating generated source.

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

The current release uses the published turbo-dom, layout, browser-env and raster
0.8.11 registry crates. The [registry receipt](evidence/published-dom-0.8.11.json)
records their actual downloaded archive checksums and VCS metadata. The historical
0.8.10 registry validation used producer `934b67ef`. Git patches and the identified generated local DOM
overrides have been removed. The six family entries, including V8 and Tiny-Skia, resolve
from the registry without adding or removing dependency names/versions. Registry builds
must pass the release gates below; source provenance alone is not acceptance.

No producer source checkout or generated `.cargo/config.toml` is required for a normal
registry build. Preserve unrelated user Cargo settings. Historical 62e5 performance and
consumer receipts retain their original source graph.

### Optional producer-source development

For a separate development checkout, an explicitly chosen complete Git patch set may
select one reviewed producer revision. Only in that opt-in mode, use
`scripts/agent/prepare-local-dom.py --producer /path/to/clean-producer --prepare --download`
to generate matching local overrides. The helper requires all manifest patch revisions
to agree and verifies the clean producer checkout and generated source identity. It
refuses to overwrite user-managed Cargo configuration. This mode is not the release
registry graph and must not silently replace it during publication checks.

### Verified V8 SDK

V8 remains turbo-dom-v8 158.0.0 (V8 15.8.62.31), with matching checksum-pinned SDK
inputs supplied explicitly. The SDK metadata/tools checkout below is separate from
registry dependency resolution or an optional producer development checkout. Restore the permanent SDK from immutable tools revision
`82d00da4e3a320aa9a18325f610c13a4fc233db2`:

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
SDK environment values. This SDK-tools checkout supplies release metadata/tools, not
the DOM dependency overrides. `.github/actions/release-sdk` performs this SDK restore
without installing local crate/source overrides. Restoring an SDK does not change the
registry dependency graph.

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
120-minute build limit and coverage floor are unchanged. Manual and tag CI runs include
all four platforms. PRs from any `release/*` head also include all four platforms;
ordinary PR heads use Linux x64/arm64 and Windows x64. Inspect actual results for the final head.

Use the locked graph and confirm it links one V8:

```sh
cargo build --release --locked
bash scripts/check-single-v8.sh
```

Internal builds may reuse independently verified `RUSTY_V8_ARCHIVE`,
`RUSTY_V8_ARCHIVE_SHA256`, `RUSTY_V8_SRC_BINDING_PATH` and
`RUSTY_V8_SRC_BINDING_SHA256` inputs. Those local overrides do not prove a clean
portable install; release CI and normalized-package checks remain required.
The current release graph is registry-only. Do not enable optional producer-source
overrides for final package/platform acceptance. Historical benchmark receipts retain
their recorded graph and are not new measurements of a later release graph.
See [the release procedure](../RELEASING.md) before tagging or publishing.

Source-bound [changed-code receipts](evidence/opt-in-0811-coverage.json) record their
own source and selected scope. They do not replace the full Linux release coverage
gate or cross-platform acceptance. Historical performance decisions are indexed in
[the completed study](evidence/perf-0810-study/README.md).

## How it works

- **Transform** — per-module oxc/esbuild → CJS; node_modules bundled once per package (Vite-style),
  cached on disk.
- **DOM** — [turbo-dom](https://crates.io/crates/turbo-dom)'s native `rtdom` (html5ever parser),
  bound directly to V8 by the turbo-dom-browser-env crate.
- **Mocks** — supported forms of `vi.mock` (sync/async factories), hoisting, `vi.spyOn`,
  `vi.fn`, `vi.hoisted`, `importActual` and jest-dom matchers. Exact contracts and
  version limits are in [the compatibility guide](JEST-AND-NODE.md).
- **Parallelism** — work-stealing across `--jobs` workers; duration-aware slowest-first ordering.

## Requirements

The npm launcher supports `node >= 18`. Repository development uses Node 26 for its
Jest/Node oracles. Vitest 5.1.2 itself requires Node `^22.12.0 || ^24.0.0 || >=26.0.0`;
the launcher floor is not the oracle/development floor. Prebuilt binaries ship for macOS arm64, Linux x64 and arm64 (glibc) and Windows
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
cargo tarpaulin              # line-coverage gate (tarpaulin.toml, fail-under = 99.75)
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
  the native DOM compatibility fixtures on linux x64. The workflow currently includes
  aarch64-apple-darwin for all `release/*` PR heads, manual runs and `v*` tag
  pushes; other PR heads omit it.
- **Windows experimental — nonblocking.** The separate `windows-experimental.yml`
  workflow installs dependencies, builds the runner and runs locked Rust tests on
  Windows, including platform path fixtures. Its actual results are informational;
  it does not weaken the existing release binary matrix.
- **Coverage — blocking.** `coverage` (ubuntu) runs `cargo tarpaulin` (Llvm engine) and fails
  below `fail-under = 99.75` line coverage. Subprocess runs of the instrumented binaries are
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
  the entry points, runtime/backend fragments and helper scripts listed by the
  `complexity:js` script in `package.json`.
- **Release** (`v*` tag): `release-guard` (no `[patch]`, no git sources, versions equal the tag),
  then the npm and crates.io publish jobs ([RELEASING.md](../RELEASING.md)).

The native benchmark engine embeds the pinned Tinybench 6.2.3 source at build time.
`npm ci` supplies that development build input. Consumers do not load Tinybench through
Node; the published package keeps its Node 18 installation floor. Its license and
bundled benchmark type declarations ship with the package.
