# Releasing turbo-test

The release publishes `@miaskiewicz/turbo-test` on npm and `turbo-test` on
crates.io. This repository has no PyPI release. The `vX.Y.Z` tag runs the four
supported binary builds, their tests, and both registry publications.

Current preparation is on `release/0.8.8`; no merge, PR, tag or publication is authorized.
Use [the v0.8.8 checklist](docs/RELEASE-CHECKLIST-v0.8.8.md) to track the pending upstream
registry handoff and final validation. All five root version locations are already 0.8.8.

For a release, `Cargo.toml`, the runner entry in `Cargo.lock`, `package.json`, and both
root versions in `package-lock.json` must agree. Keep the candidate changelog entry
undated until the actual release date is known. Preserve earlier versions and unrelated
dependency versions. Merge and tag only after the user explicitly authorizes them.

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

The historical v0.8.7 release used the published DOM 0.8.7 crates and V8 150.4.2.
The current v0.8.8 candidate instead uses four coherent DOM Git patches and a prepared
local V8 158 fork/SDK. Those are local acceptance inputs, not portable registry inputs.

After turbo-dom v0.8.8 is published, verify the actual registry versions and supported
V8 158 SDK distribution first. Update the three direct DOM requirements currently pinned
to `=0.8.7` to `=0.8.8`; resolve layout transitively at the published version. Confirm the
published V8 fork satisfies `~158.0.0`. Then remove the temporary manifest patch section
and disable the generated `.cargo/config.toml` overrides for registry validation. Preserve
any user-owned Cargo configuration; never silently overwrite or delete it. Simply dropping
the patches while keeping `=0.8.7` would select the old APIs.

Re-lock all five affected packages, then validate the exact registry graph:

```sh
cargo update -p turbo-dom -p turbo-dom-layout -p turbo-dom-browser-env -p turbo-dom-raster -p turbo-dom-v8
! grep -n '^\[patch' Cargo.toml
! grep -n '^source = "git+' Cargo.lock
bash scripts/check-single-v8.sh
cargo test --locked
cargo package --locked -p turbo-test --allow-dirty
```

Run these only after the upstream registry handoff. A prepared Git source or an absolute
SDK archive path must not be used as evidence that the final registry graph is portable.

The tag-only `release-guard` CI job rejects temporary `[patch]` sections, Git
sources in `Cargo.lock`, or Cargo/npm versions that differ from the tag. Both
publish jobs depend on it and on build, coverage, lint, both complexity checks and the
npm lockfile matrix. Verify the normalized runner crate against registry
dependencies before publication; Cargo publication verification remains enabled.
The jobs use the existing `CARGO_REGISTRY_TOKEN` and `NPM_TOKEN` secrets; never
record token values.

Use published compatible turbo-dom crates before the runner crate release.
A Git-pinned development version with the same number does not prove that its
required APIs are available to registry consumers.

## Gates and final merge tag

Run `npm ci` (npm 10 and npm 11 must both install the committed lock unchanged; CI job
`npm-lockfile`), the complete locked Rust tests, the Node compatibility/type tests, all
nine native DOM compatibility fixtures used by `.github/workflows/ci.yml`, and the
line-coverage gate (`cargo tarpaulin`, `fail-under = 99.80` in tarpaulin.toml; CI job
`coverage`), and the lints (`cargo fmt --check`, `cargo clippy --all-targets -- -D
warnings`; CI job `lint`). The complexity jobs (`complexity / rust (cc <= 7)`,
`complexity / js (cc <= 7)`) are blocking since 0.8.0: a release needs them green
too (README "Gates and CI"). The binding's
Chrome-parity tests (including the explicit unknown-pseudo CSSOM admission ignore
and its Chrome-expected failure) now run in turbo-dom-browser-env, not here. Check the actual normalized runner package from a
clean consumer and inspect the npm allowlist and staged platform binaries.

After explicit authorization, merge only the intended reviewed changes. Require the
integrated final graph's four platform checks and every quality gate to pass. Tag the
**final main merge commit**, once, only after all intended changes have landed:

```sh
git tag -a vX.Y.Z FINAL_MERGE_SHA -m vX.Y.Z
git push origin vX.Y.Z
```

No separate Python tag exists here. Verify the tagged workflow and both actual
registries after publication; do not infer success from a green build job or
from an existing older package. Keep each failed attempt with its actual source
identity. A tag is an irreversible publication request.
