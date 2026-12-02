# v0.8.8 release preparation

Status: upstream crates are published and checksum-verified. The user authorized
PR creation, main merge, tag and publication on 2026-12-02. Final registry CI must
pass before merge/tag. This checklist is not a publication receipt.

## Prepared

- [x] Cargo manifest, runner lock entry, npm manifest, and both npm lock root versions agree at 0.8.8.
- [x] Changelog and release notes cover changed-test selection, compatibility,
  native addon bridge, raster opt-in, performance tradeoffs and explicit limits.
- [x] Full five-consumer acceptance and the bounded five-run backend Jest comparison are recorded
  with their actual frozen artifact and consumer-only payroll test correction.
- [x] Windows SDK setup, full Rust tests 337/337, native release consumer and portable transport
  passed on `de5f8f2`; see the Windows CI receipt. This predates the GC fix below.
- [x] npm dry-pack allowlist inspected: launcher, API/types, raster helper, docs and staged native
  binary only. This local preview contains only the host binary, not a final multi-platform package.
- [x] Both publishers now depend on all release quality gates, not just build and version guard;
  executable RED/GREEN tests cover the dependency rule. No publisher was executed.

- [x] Prepare tested release guards for all five versions, a dated tag changelog,
  exact four-platform artifact sets/architectures, packed payload contents and locked
  crate publication. 22 focused Node checks and nine Python preparation tests passed;
  both workflows parse, and the actual last-validated Mac header passes. Full registry-mode
  platform execution remains pending. No publisher was executed.
- [x] Prepare the auxiliary SDK workflow's registry mode without changing current pins;
  it preserves user config and rejects stale local DOM overrides. Actual registry-mode
  builds remain pending until upstream publication.
- [x] Refresh remote main: `82c9c0f` is an ancestor of the release branch; no merge conflict
  is implied by current ancestry. `v0.8.8` was unused at this check. Recheck before tagging.
- [x] Required repository secret names `NPM_TOKEN` and `CARGO_REGISTRY_TOKEN` exist;
  only metadata was read. Token validity/publication is not inferred from their presence.

Preparation receipt: [offline checks and held state](evidence/release-prep-v0.8.8.json).

## In progress

- [x] Clear the unchanged 99.80% Linux coverage floor. `bd8c49d` passed at **99.87%**
  (22,280/22,309), with **107** exact previously missed source lines now covered.
  All 1,621 Rust tests passed in the coverage run. The old 99.39% failure remains recorded;
  [the new receipt](evidence/review-2026-12-01/linux-coverage-green.json) proves the gain.
- [x] Coherently repin the DOM graph and CI preparation to `dfce660f`; verify generated
  source identity and single V8. Local 809/809 unit tests, 76/76 targeted integration
  tests, strict Clippy, format and complexity checks passed on that graph.
- [x] Audit all 45 release commits through `bdf538c`, recent closed GitHub issues and
  milestones; shorten README and move details to linked guides without presenting
  already-published features as new. See [release scope](RELEASE-SCOPE-v0.8.8.md).
- [x] Recheck actual Windows full tests, native NAN consumer and portable transport.
  The test-only invalid-path correction `868a70d` passed all three jobs; full Rust tests
  passed 351/351. No production logic changed after the measured `bd8c49d` coverage graph.
- [ ] Recheck relevant consumers on the eventual final published dependency graph.
  Historical receipts must remain tied to their actual source, not relabeled.

## Published dependency handoff and final validation

- [x] Receive and verify registry turbo-dom, layout, browser-env and raster 0.8.8 plus compatible
  published V8 158 fork, Tiny-Skia derivative and portable matching SDK distribution.
- [x] Update direct DOM requirements from `=0.8.7` to `=0.8.8`, remove temporary manifest
  patches and disable only generated local Cargo overrides. Preserve unrelated user settings.
- [x] Re-lock all six DOM/V8/Tiny-Skia packages and inspect the registry-only locked graph; no local
  paths, Git patches, duplicate V8 or stale 150 fork may satisfy this check.
- [ ] Run normalized `cargo package --locked` verification against published dependencies,
  a clean source consumer, full quality gates and final app acceptance for any changed graph.
- [ ] Build all four actual supported platform binaries through CI; inspect the assembled
  npm tarball's exact binary filenames and exports, then test the packed install.

## After verified upstream handoff and final gates

- [x] Date the 0.8.8 changelog entry; confirm all five version values match the intended tag.
- [ ] Carry out the conditionally authorized main merge only after the final registry graph
  and all gates pass. A release PR is authorized.
- [ ] Tag the final approved main commit after those conditions: a pushed `v*` tag publishes both
  registries. Verify the actual tagged workflow and registry packages afterward.

Evidence: [five consumers](FIVE-REPO-ACCEPTANCE-v0.8.8.md),
[backend comparison](BENCHMARK-FLUX-APIS-JEST-v0.8.8.md),
[Windows](evidence/review-2026-12-01/windows-ci.json),
[release notes](RELEASE-NOTES-v0.8.8.md). No claimed success may exceed its recorded graph.

## Latest consumer evidence

- [x] Flux-apis unit suite on the published dependency graph: 39,090/39,090 tests,
  1,659/1,659 files, zero skips; exact Jest file inventory. Runners `f7e0a6f` and
  `0144653` both passed; [latest receipt](evidence/flux-unit-registry-v0.8.8.json).
- [x] Four targeted backend e2e files: 223/223 pass on the same runtime.
- [x] Full e2e deferred by user; transaction follow-up [#472](https://github.com/miaskiewicz/turbo-test/issues/472).

Final CI now builds the Linux x64 SDK from unchanged published V8 158 sources on
Ubuntu 22.04, using pinned build tools and Clang 21. It does not depend on a new
turbo-dom release or replacement of any existing asset. The unchanged GLIBC 2.35
ceiling and all final gates must pass before merge/tag. The earlier macOS watch/CPU
failures have focused local fixes at `0144653`; that is not a full CI pass.
