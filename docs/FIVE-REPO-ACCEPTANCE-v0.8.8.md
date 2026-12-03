# v0.8.8 five-repository acceptance

Full unit-test suites ran from isolated source copies with the same locally packed release binary, four workers, and no added test filters or skips. Every run exited zero. Existing configured skips are listed below. These are correctness runs, not performance comparisons.

| Repository | Source commit | Passed | Existing skips |
| --- | --- | ---: | ---: |
| flux-apis | `3c061ad684b4` | 39,090 | 0 |
| payroll-app | `955d28dffd8f` | 38,445 | 1 |
| ui-design-components | `1bdb0d26ad9f` | 7,526 | 0 |
| standalone-chat-app | `0458c32bc50b` | 785 | 0 |
| website-global | `32a66d73731c` | 1,897 | 5 |

Website also passed its separate Payload MCP Node test group.

## Frozen runner

- turbo-dom: `6d575412dc7f2789aa6d12b3d57a8617fb7630fb`
- Binary SHA-256: `00da1664a8e7aad1fcdc55c30dd9288feb46ef1f724729b357b624467993f3a3`
- Local tarball SHA-256: `aeab0c779eec2cbdd19aac04fd9b4b139c7e8895675bcfe805e8a8480277785f`
- Release profile; unchanged matching V8 158 SDK and verified generated V8/Tiny-Skia sources.

Frontend suites used the native DOM environment through their Vitest-compatible configs. Backend used Jest compatibility in Node mode. The backend explicitly enabled `TURBO_LEGACY_ADDON_BRIDGE=1` and `TURBO_LEGACY_ADDON_PACKAGES=libxmljs2`; most tests do not need that bridge. The local package included its declared Chai/esbuild dependencies.

## Defects found during acceptance

The backend exposed missing callback-form `crypto.generateKeyPair` and `crypto.pbkdf2` at library initialization. Both now reuse existing supported native primitives and deliver successful callbacks through real jobs, with named promisified keypair results. A separate first-use DOM regression protects placeholder metadata before backend activation. Computation remains synchronous and subject to existing algorithm/work limits.

Two payroll test files discarded five public query promises that intentionally rejected on cancellation. Real Vitest reproduced the same five unhandled errors on the unchanged files. The local test-only correction observes each result immediately and asserts the expected cancellation after the action, retaining all original assertions. A `revert:true` to `false` inverse fails the new assertion in both engines. No runner suppression was added. Those consumer edits remain local and uncommitted; application production code is unchanged.

The original attempts and final raw reports remain in the local acceptance evidence directory. Private consumer source diffs are not included in this repository.

## Runner checks

The final native build passed 759 library tests, the crypto matrix (13 guest cases in each of Jest/Vitest and Node/DOM), and native unhandled-rejection controls. Strict all-target Clippy, formatting and complexity limits passed. All 14 selected native integration targets also passed. The full npm groups passed 122 launcher/runtime/type tests and 51 helper tests, with two existing optional helper skips.

A later benchmark uses this immutable artifact only after both runners pass the same backend file/status inventory. No benchmark or universal compatibility claim follows from these acceptance results.

After the post-push Jest review fixes, all five complete suites passed again on the
artifact above, with the same counts and configured skips. The ESM-cache, teardown-count
and promisify regression controls passed as well. A subsequent helper-only extraction
satisfies the unchanged complexity limit; it does not change the frozen consumer artifact
used for the matched benchmark. The final source also passes strict all-target Clippy.
