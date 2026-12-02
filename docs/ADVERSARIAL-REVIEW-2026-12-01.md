# December 1 release adversarial review

The requested review is against release/0.8.8, starting at `7fbd33c`, relative to
main's `82c9c0ff` merge base. No PR was opened. The first fixes were checkpointed in
`c1b0e65`, then reviewed by four fresh agents in the second round. Both rounds' targeted
native results below used the coherent `9e34ed08` DOM graph. A subsequent coherent repin
to `402e2eb4` is a separate consumer-validation step; dependency publication remains separate.

## First round

Four independent perspectives: native-addon lifecycle skeptic, visual-contract
raster auditor, incremental-CI maintainer, and Node compatibility/performance engineer.
Findings were confirmed by source reads and executed reproductions before fixes.

| Confirmed finding | Reproduced behavior | Narrow fix and retained regression |
| --- | --- | --- |
| Jest global hooks under `--changed` | Changed setup/teardown scripts or imported helpers were skipped while the full run failed | Include both resolved global scripts in the dependency walk; Git-backed controls |
| Teardown and last-run history | Teardown changes were missed; a failing teardown wrote successful history and the next run skipped | Capture teardown imports, run teardown before recording, keep failed runs eligible |
| Copy through a source alias | Recursive copy made output beneath its own source until a bounded filter stopped it; Node rejected before writing | Canonical destination-parent guard before mutation, including symlink aliases |
| Missing copy parents | File and symlink copies failed with ENOENT; Node created the destination directories | Create parents after filter/skip checks; file/link/verbatim and filtered-out controls |
| Blocking idle watch polls | Sixteen empty polls blocked 85 ms; a 20 ms timer took 226 ms, versus about 20 ms in Node | Nonblocking bounded iterator, preserving batches/overflow/errors and removing the intermediate nonempty-batch allocation |
| Foreign Promise owner returns | Same-realm getter worked; a genuine foreign-realm Promise getter was rejected as an invalid local receiver; altered-prototype controls retain Node identity semantics | Supply native Promise-brand hooks on both sides; spoof/ordinary-thenable controls |
| VM cross-realm intrinsic calls | Native acceptance exposed main-realm Promise.then.call on a VM Promise failing with no-access, while Node passed | Give pristine Node VM contexts the caller token; retain distinct globals and then/catch/finally controls |
| Popover presentation loss | Closed/open live states produced identical frozen markup and PNG despite the open-state change | Reject popover elements and `:popover-open` CSS until presentation capture exists |

A suspected exact-path filtering defect was rejected: actual Vitest 5.1 selected the
same duplicate suffix matches, including canonical absolute input. Production filter
semantics were preserved. The repository's nested development worktrees contaminated
fixture counts; the isolated baseline passed 101 launcher tests plus 45 helper tests
(two optional fixture skips), without changing discovery behavior or expectations.

Node-level RED/GREEN controls before native rebuild: Promise branding 2 failures →
4/4 pass; copy regressions 2 failures → 2/2 pass; raster helper 1 failure → 6/6 pass.
The watcher timing is a targeted event-loop diagnostic, not a full-suite speed claim.
A four-input loaded A/B/B/A mechanism diagnostic observed the 20 ms timer at
204/206 ms before and 23/20 ms after the fix. Other correctness work overlapped;
these are diagnostic observations, not wall/CPU acceptance or a suite speedup claim.
The intentionally throwing fixture and raw binary-specific records are retained in
[evidence](evidence/review-2026-12-01/watch-loaded-abba.json).
The first native gate passed 748 library tests, 23 affected-run integrations, two raster
integrations and five filesystem integrations. Native addon acceptance then exposed the
separate VM intrinsic interoperability issue above; its final rebuilt acceptance now passes 10/10 addon cases in Node and DOM,
2/2 reused-file cases, and the direct VM intrinsic/global-isolation control.
The isolated npm gate passes 101 launcher tests and 49 helper tests (two optional
fixture skips). Strict all-target release Clippy, formatting and complexity <=7 pass.
All-target Clippy also caught an unnecessary clone in an existing launcher regression;
it now passes a borrowed single-item slice.

## Second round

Four fresh reviewers independently inspected language/protocol boundaries, CI history
and failure accounting, visual resources/presentation state, and filesystem/event-loop
lifetimes. Findings were validated against source and executed code before integration.

| Confirmed finding | Reproduced behavior | Fix and retained controls |
| --- | --- | --- |
| Computed teardown dependencies | A helper loaded by a computed require in synchronous or async teardown changed; last-run selection skipped while a full run failed | Capture runtime teardown inputs, merge them with setup inputs without replacing the first observed fingerprint, and retain failure/recovery controls |
| Resolution inputs and identities | Retargeting an existing file/directory link or changing a package entry mapping left the old target unchanged, so last-run selection skipped a now-failing full run | Record the resolver's found inputs and lexical identities, replay snapshots on memo hits, and exercise two files on one worker |
| Higher-priority resolver candidates | Adding a preferred TypeScript candidate changed the full run but not the last-run selection | Record the resolver's actual negative probes with stable missing/file/directory kinds, preserving unchanged-run skipping; older incomplete records require current-schema metadata |
| CommonJS entry wrappers | Explicit `.cjs`/`.cts` Vitest entries without local node_modules/esbuild lost require and wrapper bindings | Preserve the CommonJS entry path; retain ES-module top-level-await controls |
| Ordinary owner prototypes | An ordinary receiver prototype declaring constructor:Object was rejected | Inspect the constructor data descriptor without invoking accessors; native/class receivers remain rejected |
| Hidden glob traversal | Excluded hidden subtrees reached callbacks or filesystem descent, including inaccessible directories | Prune hidden entries before callbacks/descent; explicit dot, brace and character-class patterns remain covered |
| Watch option and listener lifetime | Invalid supported-option shapes could allocate a watcher before failing; close retained its abort listener | Validate before opening and detach the abort listener on close; normal close/abort/idempotence controls remain |
| Direct native raster paint | Calling the native paint entry bypassed the public fixture/resource/node/depth guards | Validate parsed static markup and budgets before painting, with direct native refusal controls |

The retargeted-link result is a native full-run correctness differential, not a claimed
Vitest mismatch: the installed Vitest 5.1 oracle also retained stale resolution in that
probe. A suspected JSON-report defect on global teardown failure was ruled out: actual
Vitest produced the same exit-1/success:true artifact shape when its tests passed and
teardown failed. Reporter semantics were not changed on that assumption.

Targeted acceptance after the second fixes, still on `9e34ed08`, passed 11/11 actual
addon cases in Node and 11/11 in DOM, 2/2 reused-file cases, eight filesystem regressions,
two CommonJS integration regressions, two raster integrations, and the reproduced history
false-green controls. These targeted results are not a full release-wide gate or a claim
about the subsequent DOM graph.

## Coherent producer repin and remaining gates

The subsequent candidate pins all four DOM crates to
`402e2eb4f96387237f9f945d80f5d82aeb517248`, with unchanged matching V8 158 SDK inputs.
`scripts/agent/prepare-local-dom.py --producer PATH --prepare --download` checks the
exact clean producer revision, verifies generated V8/Tiny-Skia sources and writes ignored
local `.cargo/config.toml` overrides. It refuses unrelated configuration rather than
editing the global Cargo Git cache. Source preparation does not build or select a V8 SDK.

The old-graph targeted results and historical performance receipts remain tied to
`9e34ed08`. On the coherent `402e2eb4` graph, the final all-target check, release rebuild and strict
all-target Clippy passed. Native acceptance passed 753 library tests, 28 affected-run
integrations, two raster integrations, six CommonJS entry controls, eight filesystem
regressions and three VM controls. The isolated npm gate passed 101 launcher tests plus
51 helper tests (two optional skips). Real-addon acceptance passed 11/11 in Node and
11/11 in DOM with libxmljs2, plus 2/2 reused-file cases. Formatting and complexity <=7
passed. Six bootstrap controls passed, including a reproduced non-BMP path encoding
failure fixed by writing Unicode scalar values as UTF-8 rather than JSON surrogate escapes. The optional reviewed-SDK Linux job retains
`cargo tarpaulin --locked` and the existing 99.80 floor; its outcome must be recorded after
execution. No floor or complexity limit is lowered, and no safety guarantee is inferred
from review alone.


## Full-gate task-location follow-up

Remote run [46693025701](https://github.com/miaskiewicz/turbo-test/actions/runs/46693025701)
on `35b102f` passed the actual Windows V8 consumer, genuine NAN fixture/consumer controls,
10 async cases in Node, 10 in DOM and two reused-file cases. Portable Windows transport
also passed. The informational Windows job failed at the existing machine-local V8 path
before compilation; this is not full Windows-suite acceptance.

The full Linux coverage command compiled successfully but stopped at
`json_report_has_vitest_task_locations` before a coverage result. The same native failure
was reproduced on the review baseline: mock prepasses left the one-line CommonJS wrapper
offset on the actual ESM entry, reporting TypeScript test positions 6:1/8:6 rather than
7:3/8:16. Actual Vitest 5.1 confirmed the unchanged expected positions.

An exact-map snapping hypothesis passed a synthetic unit but failed native execution; it
was discarded. The retained fix separates temporary script naming from actual CommonJS
wrapper offsets and resets fresh/cached ESM entry offsets. A JavaScript mock/no-mock matrix
independently reproduced the defect and matched Vitest 5.1. The rebuilt native integration
now passes all three JSON reporter tests, including all existing TypeScript/esbuild/config
variants and the new JavaScript controls. Full Linux coverage must be rerun on this fix;
no coverage percentage or floor pass is inferred from these targeted tests.
The direct V8 state regression also passes: temporary/prepass naming preserves entry state,
actual CommonJS compilation retains its wrapper offset, and fresh/cached ESM loads reset it.
The complete rebuilt library suite passes 754/754 after the fix.


The full rerun on `c64215a` stopped at the separate dynamic-import virtual-mock test
before reaching the JSON-location binary in that run's discovery order. Its log does not
establish Linux execution of the location regressions; those remain locally verified.
The next full command adds `--no-fail-fast` so all discovered binaries run and coverage
is reported in one pass. The actual installed Tarpaulin 0.37.6 source confirms this retains
nonzero status for failed tests/traces and still enforces the unchanged 99.80 floor.
Hidden producer sources are pruned by its source walker, so no additional dependency
exclusions are needed or introduced.

## Expanded Jest compatibility acceptance

The first combined native run exposed integration defects that portable source tests did
not cover: DOM contexts lacked internal rejection-owner hooks; real callback errors lost
ownership after frame restoration; native CommonJS setup exposed `jest` with
`injectGlobals:false`; suite teardown diagnostics dropped `afterAll` errors; path helper
names leaked implementation aliases; and no-esbuild Jest TypeScript entries used an ESM
loader in DOM mode. Each defect was reproduced before its fix. Regression assertions were
retained. A separate virtual-module fixture was corrected to restore the explicit
CommonJS/`esModuleInterop:false` configuration used by its oracle; removing that config
reproduces the identity mismatch, and the same binary passes all 31 cases in Node and DOM
with the correct config.

The follow-up native execution passed all 13 rerun targets; the corrected virtual-module
fixture separately passed 31 cases in each environment. The full isolated npm run passed
116 launcher/runtime/type tests and 51 helper tests, with two existing optional skips.
These are intermediate results, not the final five-consumer acceptance receipt.

Before consumer acceptance, all four DOM crates and both CI preparation paths were
coherently repinned to accepted `478ea72d830317804b8da7a72006c196d833c96b`.
Its Rust crates tree is unchanged from `402e2eb4`; generated V8 and Tiny-Skia sources were
verified again. The matching V8 SDK is unchanged. Retained repaint #585 is not in this
accepted graph and will not be swapped into an active acceptance run.

## Final consumer graph and acceptance

The next coherent pin is accepted turbo-dom
`6d575412dc7f2789aa6d12b3d57a8617fb7630fb`, including the upstream additive retained
raster API. The generated inputs and matching V8 SDK are unchanged; all-target checking
and the single-V8 guard passed. Backend acceptance exposed two missing callback crypto
APIs; their implementations, promisify result metadata, real-job delivery and lean-DOM
first-use boundary now have independent Node/Jest/Vitest controls. The final library gate
passed 759 tests; the crypto matrix passed all 44 guest cases and rejection controls passed.
See [the five-repository acceptance receipt](FIVE-REPO-ACCEPTANCE-v0.8.8.md) for all complete
suite counts and the explicitly disclosed local payroll test correction.

The final source also passed all 14 selected native integration targets against the same
accepted binary, plus all 120 npm launcher/runtime/type tests and 51 helper tests (two
existing optional helper skips). Formatting, complete configured Rust/JS complexity
checks, and strict all-target Clippy passed. Full consumer acceptance has zero failed tests
and zero load errors; its six skips were already configured in consumer suites.

## Post-push Jest review

Four fresh reviewers checked the pushed module, async, contract and runtime changes.
Executable Jest/Node controls confirmed three defects: cached real ESM imports could
materialize unused dependency factories; pure ESM records survived Jest reset/isolation;
and assertion-count checks ran before Jest teardown assertions. A callback function's
own `call` property also broke promisify. The ESM findings share one cache-lifecycle fix.

The fixes keep Vitest's assertion boundary and module-reset policy unchanged. Jest now
skips already-linked dependency graphs, clears and restores app-level pure ESM records,
and checks assertion counts after teardown. Promisify uses a captured Reflect.apply
intrinsic, including when a guest replaces the public method. Regression controls cover
Node/DOM and Jest/Vitest modes; real Jest controls establish the expected ESM behavior.

The first rebuilt ESM regression deliberately failed reset/isolation (three of five passed);
the follow-up fixes those two cases, and the same five executable controls now pass.
Full consumer refresh and strict gates are recorded separately after completion.

The refreshed five complete consumers all passed, with unchanged inventories and existing
skips. The 52-case crypto matrix, cached ESM and framework-specific teardown regressions
passed. All 14 selected native integration suites passed against the fixed runner; npm
passed 122 launcher/runtime/type tests and 51 helper tests (two existing optional skips).
Strict all-target Clippy, formatting and the unchanged complete complexity limits passed.

## Windows CI setup and full test gate

The red Windows lane originally stopped before compilation because its Cargo patch
pointed at a Mac-only generated fork path. It now uses the same checksum-verified SDK
and coherent generated-source preparation as the successful native consumer lane.
Byte-exact producer checkout, Node 26 and the locked dependency graph are checked first.
Manual Windows reruns have a separate concurrency group from long Linux coverage runs.

A first full release-profile test attempt exhausted the 60-minute job limit while
compiling harnesses, before any test ran. The full suite now uses the normal Rust test
profile with debug assertions, while the separate native consumer still builds and
tests the optimized release binary. No tests, existing platform guards, or job timeout
were removed or weakened. The full Windows job passed 337 tests, zero failed/ignored/
filtered, across 208 reported result groups; existing Unix-only targets have zero cases
on Windows. Native release consumer and portable transport jobs also passed.
See [the exact CI receipt](evidence/review-2026-12-01/windows-ci.json).

The separate Linux coverage attempt exhausted runner disk space, as confirmed by
GitHub's runner annotation. Its rerun adds lossless DWARF compression only. An offline
Linux differential control preserved exact LLVM file maps and uncovered-line counts;
the 99.80% floor and full test command remain unchanged. The full Linux rerun was still pending at that checkpoint; the completed result and
follow-up below supersede that pending status.


## Completed Linux coverage and cross-platform follow-up (2026-12-02)

The first complete `bdf538c` report passed its tests but measured 99.39% (22,171/22,307),
missing the unchanged 99.80% floor. Four source-review lanes added 47 behavior tests for
actual missing guard/error paths. They did not lower the floor, add exclusions, or remove
consumer assertions. The coherent producer pin is `dfce660f`; its V8 SDK is unchanged.

Fresh local validation passed 809 native unit tests and 76 targeted integration tests,
including addon GC behavior, DOM/Fast API semantics, static raster, issue-466 APIs and
affected-test selection. Strict all-target Clippy, format, complexity<=7 and single-V8
checks passed. New tests were corrected after executing their RED failures: a Vite child
fixture now retains stdin across `wait`, worker reuse checks project-specific PID identity
instead of a racing global spawn bound, and module/native-readlink tests exercise the
actual existing contracts. Public `fs.readlinkSync` is not claimed implemented.

Remote Linux run [46799514250](https://github.com/miaskiewicz/turbo-test/actions/runs/46799514250)
at `bd8c49d` passed the full normal test job and completed coverage with **1,621 passing
Rust tests**, zero failed/ignored, across 207 result groups. Coverage is **99.87%**
(**22,280/22,309**). Exact unchanged-source matching against the failed report proves
**107 of its 136 missed lines now have hits**; no removed/changed line is credited.
There are 29 remaining missed lines. The artifact checksum and every recovered line are
recorded in [the receipt](evidence/review-2026-12-01/linux-coverage-green.json).

The first Windows follow-up found a test-only OS distinction: `file/child` produces
ENOTDIR on Unix but NotFound on Windows. The `868a70d` test path uses NUL to exercise the
invalid-input branch on both. Its focused local history tests passed 12/12. Actual
[Windows rerun 46801239845](https://github.com/miaskiewicz/turbo-test/actions/runs/46801239845)
passed all three jobs: **351** full Rust tests across 208 result groups, the actual release
NAN oracle/consumer and async controls, and portable transport. Existing Unix-only target
files have zero cases on Windows. The native consumer’s executed steps were checked;
skipped jobs are not counted as passed. Production logic is unchanged after `bd8c49d`;
`b97c764` only changes docs/comments.

README is reduced from 850 to 174 lines, with CLI/configuration/Node/build guides and a
commit/issue scope map. Recent closed issues already published in 0.8.6/0.8.7 are separated
from new 0.8.8 work. No PR, main merge, tag or publication was performed. Registry migration
and final packed/platform release validation remain separate authorized release steps.
