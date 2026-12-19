# Releasing turbo-test

The release publishes `@miaskiewicz/turbo-test` on npm and `turbo-test` on
crates.io. This repository has no PyPI release. The `vX.Y.Z` tag runs the four
supported binary builds, their tests, and both registry publications.

The current candidate is **feature-frozen 0.8.11** on `codex/release-turbo-dom-0.8.11`.
No further feature work is planned in this candidate. The [local readiness receipt](docs/evidence/release-0.8.11-ready.json)
checks all five version fields and the actual staged macOS launcher path. A separate
[five-app sanity run](docs/evidence/final-app-suites-0.8.11.md) passes 95,375 tests
with zero failures and six unchanged skips. The next dependency step is the
published-registry build validation and required CI/platform checks. The producer
0.8.11 packages are published and their downloaded bytes/checksums are verified.
All five root version locations are 0.8.11. The [final-pin build receipt](docs/evidence/final-dom-0.8.11-build.json)
records the ordinary release build only; no new full test/coverage run or final producer
CI is inferred from that historical repin. The current graph uses the four
published DOM-family 0.8.11 packages with verified registry checksums and genuine
published V8/Tiny-Skia packages. The [published package receipt](docs/evidence/published-dom-0.8.11.json)
records actual downloaded bytes and archive VCS identities. No local source
replacement is used for registry acceptance. Historical local receipts remain
unchanged; complete clean registry/platform checks before publication.

The [local 0.8.11 receipt](docs/evidence/release-0.8.11-local.json) records completed
local gates and the remaining registry, Linux and platform blockers. It is not
a publication approval or a whole-project coverage receipt.

Complete local pre-release checks, open the release PR and require every required PR CI
gate to pass on its final head. Only then merge reviewed changes, tag the final main
commit and publish through the release workflow, with the applicable release approval.

For a release, `Cargo.toml`, the runner entry in `Cargo.lock`, `package.json`, and both
root versions in `package-lock.json` must agree. Keep the candidate changelog entry
undated until the actual release date is known. Preserve earlier versions and unrelated
dependency versions. No local acceptance receipt substitutes for final registry-graph
validation or release approval.

## Native dependency provenance

The runner links V8 through turbo-dom's rusty_v8 fork, the registry crate
`turbo-dom-v8 ~158.0.0` (V8 15.8), under its local `v8` alias, and installs the
browser environment from `turbo-dom-browser-env`. Both are built and
published from [miaskiewicz/turbo-dom](https://github.com/miaskiewicz/turbo-dom):
the fork's patches, pins and generator live in its `crates/turbo-dom-v8`, and the
binding (formerly this repo's `src/browser_env*`) in `crates/turbo-dom-browser-env`.
This repository carries no vendored V8 source and publishes no V8 crate.

The fork carries the interceptor `ShouldThrowOnError` fix;
`tests/interceptor_should_throw.rs`, `tests/release_v8_teardown.rs` and
`tests/weak_teardown.rs` are consumer copies of turbo-dom-v8's own tests and run
against the resolved fork. `scripts/check-single-v8.sh` (CI build job) requires
exactly one `turbo-dom-v8` in the graph and no `v8`, `v8x` or `turbo-surf-v8`.

The historical v0.8.7 release used published DOM 0.8.7 crates and V8 150.4.2.
The historical v0.8.8 registry migration is not proof of the current candidate's graph.
The current three direct DOM requirements are `=0.8.11`; layout resolves transitively.
The lock records actual published registry checksums. Earlier local candidate
checks retain their separate verified-archive receipts. V8 and Tiny-Skia retain
genuine registry checksums. V8 remains 158.0.0.
Follow [current registry build and SDK preparation](docs/BUILDING.md) for the separate
checksum-verified SDK tools revision and explicit SDK inputs. Producer-source overrides
remain an optional development path and are excluded from release acceptance.

Keep producer package versions/checksums, archive VCS identity and matching SDK provenance
with the final release receipt. Producer publication is separate from turbo-test publication.
Retain source-bound performance controls and rejected experiments under their original identities;
do not include unselected changes in a release or relabel old timings as its measurements.

Direct version requirements, manifest patches, generated local overrides and lockfile
must be migrated together when changing a development graph to registry dependencies.
Back up identified generated Cargo configuration before removing it; preserve unrelated
dependencies and user-owned settings. The old
`scripts/agent/drop-turbo-dom-pin.sh` is not a complete migration: it does not coordinate
all direct requirements, raster and generated local overrides. Use a fresh source-specific
target, rebuild and verify the resulting registry graph. Retain the old controls and receipts
under their original source identities.

After migration, validate the locked registry graph without updating unrelated packages:

```sh
cargo fetch --locked
! grep -n '^\[patch' Cargo.toml
! grep -n '^source = "git+' Cargo.lock
bash scripts/check-single-v8.sh
cargo test --locked
cargo package --locked -p turbo-test --allow-dirty
```

A prepared Git source or an absolute SDK archive path is not evidence that the final
registry graph is portable. Clean package/platform checks without local overrides
remain required even when local tests reuse a verified SDK.

The tag-only `release-guard` CI job rejects temporary `[patch]` sections, Git
sources in `Cargo.lock`, any of the five manifest/lock versions differing from the tag,
or a missing/undated current changelog entry. Both
publish jobs depend on it and on build, coverage, lint, both complexity checks and the
npm lockfile matrix. Verify the normalized runner crate against registry
dependencies before publication; Cargo publication verification remains enabled.
The jobs use the existing `CARGO_REGISTRY_TOKEN` and `NPM_TOKEN` secrets; never
record token values.

Use published compatible turbo-dom crates before the runner crate release.
A Git-pinned development version with the same number does not prove that its
required APIs are available to registry consumers.

## Release gates

Run `npm ci` (npm 10 and npm 11 must both install the committed lock unchanged; CI job
`npm-lockfile`), the complete locked Rust tests, the Node compatibility/type tests, all
nine native DOM compatibility fixtures used by `.github/workflows/ci.yml`, and the
line-coverage gate (`cargo tarpaulin`, `fail-under = 99.75` in tarpaulin.toml; CI job
`coverage`), and the lints (`cargo fmt --check`, `cargo clippy --all-targets -- -D
warnings`; CI job `lint`). The complexity jobs (`complexity / rust (cc <= 7)`,
`complexity / js (cc <= 7)`) are blocking since 0.8.0: a release needs them green
too (see [building and quality gates](docs/BUILDING.md#gates-and-ci)). The binding's
Chrome-parity tests run in turbo-dom-browser-env, not here; retain the scope and any
explicit exceptions in the producer's actual receipt. Check the actual normalized runner package from a clean consumer without local Cargo
source overrides. Restore the permanent checksum-pinned published SDK through the immutable
release helper; V8 158 requires explicit matching archive and binding inputs. Inspect the npm allowlist and staged platform binaries.

Run the shared nonpublishing preflight on the final candidate:

```sh
node scripts/release-preflight.cjs versions . 0.8.11
node scripts/release-preflight.cjs artifacts artifacts bin
npm pack --dry-run --ignore-scripts --json > pack-preview.json
node scripts/release-preflight.cjs pack pack-preview.json 0.8.11
```

The artifact and pack commands require the actual four CI-built binaries, not placeholder
files. Assembly rejects duplicate/missing targets and checks Mach-O arm64, ELF x64/arm64
and PE x64 headers before copying. The pack check verifies exact binary names and required
launcher/types/raster files. Publishers do not stamp versions over a mismatch.

The reviewed-SDK auxiliary workflow now detects `reviewed` versus `registry` mode without
changing the manifest. In registry mode it restores the permanent checksum-pinned SDK through the immutable
producer release helper, without installing local crate/source overrides. It refuses stale
project-local DOM overrides. Main CI and crate publication use the same SDK action. The Ubuntu 22.04 x64
shipping build reuses the hash-verified baseline SDK or falls back to unchanged pinned
V8 158 sources, a frozen build-tool revision, explicit libclang 21 and host headers.
The SDK cache is separate from Rust target caches and is keyed by its reviewed manifest.
Require actual results for all four platforms. All `release/*` PR heads, manual runs and
version-tag pushes include macOS arm64, Linux x64/arm64 and Windows x64; ordinary PRs omit macOS.
Verify the chosen workflow event covers every target and avoid duplicate CI for the same head.
Keep the GLIBC 2.35 guard. SDK restoration and the producer package handoff are separate
requirements. See the Linux baseline SDK section
in [building](docs/BUILDING.md).

After the upstream handoff and registry validation, prepare the release date and replace the
README/release notes' candidate wording with the intended release version before packaging;
do not relabel old acceptance or benchmark receipts. Confirm final main/branch ancestry and
that the intended tag is still unused. Run the full nonpublishing workflow on the final
registry graph before considering publication:

```sh
gh workflow run ci.yml --repo miaskiewicz/turbo-test --ref codex/release-turbo-dom-0.8.11
```

Branch dispatch cannot publish; both publication jobs require a pushed version tag. Inspect
all four native builds, smoke/tests, coverage, lint, both complexity checks and npm10/11
lock checks. Open the PR after local preparation, then require every PR CI gate to pass.
Merge only the intended reviewed changes with the applicable release approval. Require the
integrated final graph's four platform checks and every quality gate to pass. Tag the
**final main merge commit**, once, only after all intended changes have landed and the
complete green-CI requirement has been met:

```sh
git tag -a vX.Y.Z FINAL_MERGE_SHA -m vX.Y.Z
git push origin vX.Y.Z
```

No separate Python tag exists here. Verify the tagged workflow and both actual
registries after publication; do not infer success from a green build job or
from an existing older package. Keep each failed attempt with its actual source
identity. A tag is an irreversible publication request.
