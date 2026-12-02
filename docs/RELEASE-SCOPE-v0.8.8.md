# v0.8.8 release scope

This is a release-branch inventory, not a publication receipt. The original source
review covered 45 commits from `v0.8.7` through `bdf538c`; subsequent dependency,
coverage, release-preparation and e2e compatibility fixes are recorded below. Recent
source follow-ups include `de3e2fa`, `8778d37`, `b438716` and the PBKDF2 change tracked
by #471. GitHub issues/milestones were checked on 2026-12-02. See
[release notes](RELEASE-NOTES-v0.8.8.md) for user-facing behavior and
[the checklist](RELEASE-CHECKLIST-v0.8.8.md) for publication gates.

## Features and fixes in the branch

| Area | Source commits | Scope and references |
| --- | --- | --- |
| Affected-test selection | `7a6f7be`, `95c11df`, `1b85314`, `c1b0e65`, `35b102f` | Git `--changed`, Git-free `--since-last-run`, transitive aliases/setup, Vite watch hooks, deleted/missing inputs, symlink identities and conservative fallback. [CLI rules](CLI.md#cli). |
| Node compatibility | `1638814`, `8d21fbf`, `733b5c1` | Local HTTP/fetch, binary/large responses, process execution, EC keys, URL validation, copies/globs/watchers and worker-local cwd. Follow-up dynamic `.mjs` await, exact 8 MiB/12 MB HTTP controls and promisified shell `exec` are recorded in [the #466 closing comment](https://github.com/miaskiewicz/turbo-test/issues/466#issuecomment-7289756010). The representative rendering controls do not replace the reporter’s unavailable original tests. |
| Imports and source locations | `cf2c9ec`, `794eaf4`, `c64215a` | Hoisted async mock import origins, Vitest mock object shape and original task locations. [Jest/Node details](JEST-AND-NODE.md). |
| Jest compatibility and review fixes | `c1b0e65`, `35b102f`, `6e4d0bc`, `20c3ea2` | Mock/virtual-module identity, native ESM registries, cache/reset/isolation, teardown and assertion boundaries, fake jobs, async errors and captured promisify intrinsics. [Contract matrix](JEST-PARITY-v0.8.8.md). Vitest-specific behavior remains separately tested. |
| E2E configuration and streams | `de3e2fa`, `8778d37`, `b438716` | Explicit config authority, global-hook callback selection metadata, dynamic ESM/TLA/import metadata in hooks, and callable Readable/Writable/Duplex constructors. Jest and Vitest Node/DOM controls are recorded in [the e2e compatibility receipt](evidence/jest-config-selection-v0.8.8.md). |
| Native key derivation | [#471](https://github.com/miaskiewicz/turbo-test/issues/471) | PBKDF2-SHA1/SHA256, Node sync/callback APIs and WebCrypto raw import/deriveBits for SCRAM. Keep output/work bounds; no generic Node bridge fallback or full WebCrypto claim. |
| Legacy native addons | `c86ab6e`, `6b59312`, `4a939dd`, `f518ac1` | Opt-in Node bridge, object/reference compatibility, callbacks/Promises/reentry, package subpaths and ESM selection, Unix/Windows transport and observer cleanup. [#391](https://github.com/miaskiewicz/turbo-test/issues/391), [#468](https://github.com/miaskiewicz/turbo-test/issues/468), [#469](https://github.com/miaskiewicz/turbo-test/issues/469), [#470](https://github.com/miaskiewicz/turbo-test/issues/470) are closed. This remains a bounded bridge, not an in-process Node/V8 ABI shim. |
| Native document streams | `a0fecf0`, `35b102f` and coherent producer pins | Created HTML/iframe `open`, `write`, `writeln`, `close`; [#467](https://github.com/miaskiewicz/turbo-test/issues/467) closed. Upstream static/document-stream limits still apply. |
| DOM/V8 integration | `be24974`, `8bccbd9`, `636059c`, `35b102f` | V8 158, synthetic-module Promise adapter and DOM Fast API paths; [#236](https://github.com/miaskiewicz/turbo-test/issues/236) closed. Generated source and matching SDK requirements remain until the registry handoff. |
| Opt-in raster capture | `551f5ea`, `dd7b430`, `c1b0e65`, `35b102f` | Included in standard builds; no capture/layout/paint without explicit opt-in. Restricted static light-DOM, explicit CSS, bundled fonts, native admission checks and before/after React evidence. [Capture contract](DOM-RASTER.md). |
| Runtime performance policy | `bbd4d07`, `86e9247`, `e45f744` | Spare-core background JIT, bounded compiler work and inlining. Larger-heap and other rejected experiments did not become defaults. [Qualified measurements](BENCHMARK-v0.8.8-JIT-FOLLOWUPS.md). |
| Node-API GC correctness | `bdf538c` | Finalizers run on safe host turns, execute once, and preserve late errors before file completion. [Node-API behavior](node-api.md). |
| CI and release preparation | `67925bf`, `8ce25a4`, `95102a6`, `de5f8f2`, `bdf538c` | Reviewed SDK setup, Windows full test profile, lossless coverage debug compression, full Linux feedback, native executable staging and publisher dependencies on quality gates. No floor was lowered and no publisher was run. |

## Current validation and pending work

The latest candidate migrates to the published DOM-family 0.8.8, Tiny-Skia 0.11.4
and V8 158.0.0 registry crates. All six checksums and the single-V8 graph pass;
final consumer/platform/package acceptance is still pending. Native MD5/HMAC-MD5,
PBKDF2-MD5, OS-random UUIDs and Request body-copy fixes are under fresh validation.
The historical coverage/consumer receipts below must not be relabeled as proof
for this newer graph.

The `bdf538c` remote run passed full Linux tests and all three Windows jobs. Its completed
Rust coverage report was **99.39% (22,171/22,307)** and failed the unchanged **99.80%** floor.
See [the exact report receipt](evidence/review-2026-12-01/linux-coverage.json). Passing tests
and closed issues do not override that failure.

The follow-up coherently pins all DOM crates and CI source preparation to producer
`dfce660f99b15de6c327c14154d2c872c46e1eba`. It adds 47 behavior tests targeting more than
100 previously missed lines, including bridge protocol failures, changed-test history,
watcher/worker cleanup, module loading and finalizer guards. Local validation passed
**809/809** native unit tests, **76/76** targeted integration tests, strict Clippy, format,
complexity and single-V8 checks. Fresh Linux coverage on `bd8c49d` passed at **99.87%**
(**22,280/22,309**); exact source-line matching proves **107** old misses now have hits.
All **1,621** Rust tests passed in that run. See [the verified report receipt](evidence/review-2026-12-01/linux-coverage-green.json).
The V8 SDK/generated source is unchanged.

Windows initially exposed one new test’s Unix-specific ENOTDIR assumption. The test-only
`868a70d` correction uses an invalid NUL path on both platforms. All three Windows jobs
passed, including **351** Rust tests, the actual native NAN consumer and portable
transport. No production logic changed; later `b97c764` updates documentation/comments.

[Five-consumer acceptance](FIVE-REPO-ACCEPTANCE-v0.8.8.md) and
[the five-run Jest comparison](BENCHMARK-FLUX-APIS-JEST-v0.8.8.md) retain their actual older
artifact and load qualifications. Do not treat them as new measurements of `dfce660f`.
Registry dependency migration, normalized package verification, final platform artifacts
and publication are separate checklist items.

## Recent fixes already published

These recently closed reports belong to earlier releases. They remain supported but
are not advertised as new 0.8.8 work.

| Published version | Recent issue scope |
| --- | --- |
| 0.8.7 | Jest discovery roots (#456), reporter output-file crash placeholders (#457), DOM history/DOMParser (#460/#461), DOM WebCrypto (#462), stream-backed Response/Request text (#463), early `vi.hoisted` (#464), Jest hoist/TDZ correction (#454) and transient recursive-removal retries (#455). |
| 0.8.6 | Node 22/24/26 feature baselines (#453), Readable state machine (#436), Unix child `ref`/`unref`/detached lifecycle (#446), persistent TypeScript worker (#431), Jest interop/title/matcher/hook fixes (#428/#438/#439/#440/#441/#442/#443/#445/#449) and coverage source locations (#444). |

The closing comment on [#458](https://github.com/miaskiewicz/turbo-test/issues/458)
explicitly accepts 99.80% going forward. Its old “restore 99.9%” title is not the active
gate. The committed `tarpaulin.toml` remains authoritative.

## GitHub tracking check

The earlier issue audit found the legacy-addon and DOM/Fast API tracking reports
closed with bounded acceptance. The later real e2e investigation filed
[#471](https://github.com/miaskiewicz/turbo-test/issues/471) for native PBKDF2/SCRAM;
it is closed by the native fix in `3e957d4`. The intermittent parallel transaction
case is deferred in [#472](https://github.com/miaskiewicz/turbo-test/issues/472). Consult
[the current issue list](https://github.com/miaskiewicz/turbo-test/issues) rather than
treating an old empty-issue snapshot as release proof.

The 2026-12-02 milestone query found no `v0.8.8` milestone. Some older milestones
remain open with zero open issues. This documentation pass does not change milestones;
release readiness depends on source and required gates.

## Final backend follow-ups

`81cad11` fixes forced Jest selection; `67d4c2b` migrates to the published DOM graph
and adds native MD5/HMAC/PBKDF2-MD5, OS UUID entropy and Request body copying.
`f7e0a6f` adds async readable iteration and HTTP close ordering. `0144653` paces live
filesystem watchers against OS time in Node/DOM and fixes the CI CPU workload.
The latest full backend unit run passed 39,090 tests in 1,659 exact Jest-selected
files, with no failures or skips. Full e2e remains explicitly deferred.
