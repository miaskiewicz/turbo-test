# Five runner performance experiments

Current user coverage policy: test every branch before timing; require 100% changed
production branch coverage only for experiments selected to merge, before review and merge.
The report below retains the agent's earlier instruction in its release-decision section.
Raw measurements and the original JSON remain unchanged.

Provisional release runner 8d1131a0, DOM a2e18dde, unchanged V8 158. Five complete warmups/captures matched per-file controls: 4,865 files, 92,050 passed, 6 existing skips. Structural profiles only. No final release A/B or per-branch app A/B has been run here.

Frozen executable SHA-256 `e692a5a46c7d50c444308770d97af893cd81932baa856c4f400a285aee52015d`. Exact binary, SDK, source hashes and absolute raw capture paths are recorded in [report.json](astra-five-proposals.json).

| Rank | Candidate | Median A → B, primary micro | Workload signal |
| ---: | --- | --- | --- |
| 1 | Reuse verified CJS bytecode bytes | 55.47 → 13.33 ms (+76.0% less time) | All five CJS graphs; strongest direct ordinary stack signal in Flux and payroll. |
| 2 | Build the Jest mock state directly | 355 → 30.5 ms (+91.4% less time) | Flux Jest; ordinary Vitest DOM workloads should stay on their original state path. |
| 3 | Reuse stable leaf TS config options | 252.76 → 157.85 ms (+37.6% less time) | Flux TypeScript CommonJS; the other controls show little or no matching stack. |
| 4 | Bulk-copy ordinary byte views into Buffer | 1,386 → 20.5 ms (+98.5% less time) | Flux repeated @mongodb-js/saslprep table initialization. Smaller typed or generic Buffer inputs occur across all workloads. |
| 5 | Avoid sorting the shared source map per insert | 93.41 → 3.41 ms (+96.3% less time) | Warm/large Flux and payroll source sets. Sample footprint is small. |

## Measurement controls

Single measurement process at a time. Each case warms A once and B once (checksums must match), then takes all eight ABBABAAB samples in-process. Rust uses Instant and optimized standalone rustc with existing release parsing rlibs; JS uses performance.now on the frozen ordinary runner with synchronous real work, no fake timers or virtual waits. Final JS times sum four identical inner passes per sample, Rust one batch. Different controls do different work; compare within a row only. Median of four A vs four B, unadjusted. No confidence interval or host-quiet claim.

Native control buckets retain unknowns (40.84–55.26% of ordinary non-wait weights across apps); Darwin __open/read can be unclassified. stacks.json records selected terminal stack weights, overlapping ancestor groups, not exhaustive CPU attribution. Inspector can charge a native callback to req; no proposal assumes req JS itself is expensive. JS empty URLs are qualified by exact line and caller chain in exemplars.json/js-stacks.json. Ordinary JS code can appear as unknown machine-code addresses. CPU loads are 1/5/15-minute system averages, not idle-core counts. Parent and upstream coordinator supplied no clean final A/B window.

| Probe | Before median, ms | After median, ms | Reduction | Raw samples, ABBABAAB in ms |
| --- | ---: | ---: | ---: | --- |
| bytecode | 55.47 | 13.33 | +76.0% | A 55.3, B 13.02, B 14.04, A 55.54, B 13.12, A 55.41, A 59.63, B 13.53 |
| tsconfig | 252.76 | 157.85 | +37.6% | A 250.18, B 153.09, B 153.66, A 266.37, B 169.33, A 249.64, A 255.35, B 162.04 |
| source-lru | 93.41 | 3.41 | +96.3% | A 89.02, B 3.37, B 3.28, A 95.03, B 3.45, A 92.95, A 93.86, B 3.51 |
| lru-backlog | 2.84 | 2.9 | -2.0% | A 2.91, B 3, B 2.79, A 2.87, B 2.81, A 2.82, A 2.8, B 3 |
| bytecode-first-touch | 53.9 | 84.27 | -56.3% | A 57.46, B 83.69, B 84.84, A 53.65, B 83.34, A 52.78, A 54.15, B 86.85 |
| tsconfig-recent | 246.6 | 262.99 | -6.6% | A 250.42, B 259.8, B 267.97, A 252.71, B 259.21, A 242.77, A 240.73, B 266.18 |
| jest-state | 355 | 30.5 | +91.4% | A 309, B 29, B 11, A 357, B 32, A 353, A 377, B 96 |
| buffer-copy | 1,386 | 20.5 | +98.5% | A 1,367, B 19, B 22, A 1,360, B 19, A 1,456, A 1,405, B 24 |
| gunzip-output | 513.5 | 22 | +95.7% | A 572, B 22, B 22, A 513, B 23, A 514, A 509, B 22 |
| short-buffer-fallback | 173 | 465 | -168.8% | A 166, B 459, B 450, A 173, B 471, A 173, A 183, B 487 |

Negative reductions are slower. The backlog control stays near baseline because it deliberately keeps the existing bulk sort. Small/fresh/first-touch losses remain visible. Each checksum is in report.json and the raw stdout. All four JS tests passed in the full final micro suite. Rust asserts behavior, equality and checksums; both programs exited 0.

**js** ran 2026-12-09T15:48:53Z–2026-12-09T15:49:06Z. 15:48  1 user, load averages: 4.12 12.55 15.31 → 15:49  1 user, load averages: 4.27 12.31 15.19. External time: real 12.83 / user 13.63 / sys 0.37.
**native** ran 2026-12-09T15:49:06Z–2026-12-09T15:49:11Z. 15:49  1 user, load averages: 4.27 12.31 15.19 → 15:49  1 user, load averages: 4.33 12.18 15.13. External time: real 3.07 / user 0.83 / sys 2.15.
**native-stress** ran 2026-12-09T15:49:11Z–2026-12-09T15:49:16Z. 15:49  1 user, load averages: 4.33 12.18 15.13 → 15:49  1 user, load averages: 4.54 12.10 15.08. External time: real 3.34 / user 0.52 / sys 2.69.

## 1. Reuse verified CJS bytecode bytes

**Source.** src/runner.rs:7145 module_code_cache; store_code_cache, reject_code_cache, compile_cjs_cached

Explicit ordinary std::fs::read → open → __open leaf weights with compile_cjs_wrapper the nearest identifiable runner function: Flux 8,426, payroll 2,156, UI 929, website 118, chat 57. Flux also has 1,388 read weights on that chain. The source reads module.cc_path for every consume. Inlining prevents attribution of every read to that single file. Native totals are sampled weights, not syscall counts.

Keep a process-bounded positive immutable Arc<[u8]> memo for the existing bytecode path and reliable file generation. Check metadata on each hit. Keep V8 data and objects per isolate. Cache only stable regular files, cap retained bytes at 16 MiB and cap keys; when full or uncertain, read normally. Publish only after a stable before/after stamp. A bounded admission policy matters; the prototype refuses admissions over budget.

**Preserve.** Leave V8 rejection, fresh compilation, richer-cache refresh/backoff, coverage and TURBO_NO_CODE_CACHE behavior intact. Write/store/reject clear or supersede the corresponding generation under the existing slot lock. Old Arc readers retain their generation until compilation ends. The content-addressed path identifies wrapper source, not file contents; external edits and removal remain visible.

**TDD.** With a deterministic clock and counted loader, repeated consumes of the same stable nonempty generation currently read every time. Require one content read plus metadata validation on hits, identical bytes and V8 output. Keep code_cache_bytes_are_read_from_the_file_not_kept checks for same-size rewrites and deletion, even if its implementation-specific title changes. Reject/truncate then rebuild, richer-vs-poorer writes and disabled-cache/coverage branches need tests.

**Prototype.** 96 real Flux cc-*.bin files sampled at size quantiles up to 256 KiB; 648–252,952 bytes, 1,368,184 bytes total. Per sample, 55 passes over all 96. First-touch clears the memo every pass. Every byte file has a content hash in corpus.json. Checksums cover length and three offsets; edges additionally compare full bytes. The micro excludes V8 deserialization, shared-map contention and multi-process working sets.

- bytecode: 55.47 → 13.33 ms (+76.0% less time)
- bytecode-first-touch: 53.9 → 84.27 ms (-56.3% less time)

**Risks and stopping rule.** Memory and lock contention, old or weak filesystem stamps, first-touch overhead. Check dev/inode, size, mtime and ctime, old mtime and ctime windows, metadata errors, coarse/untrusted or non-Unix fallback, permissions, symlink retarget, atomic rename, missing/empty data. Test rewritten-same-size/restored mtime and concurrent read/write/reject with an injected race. Do not publish a memo after a failed actual cache write. Never hold a global lock through I/O or V8 compile. Distinguish retained payload budget from temporary buffers and active readers. Apply the full-app acceptance rule below.

## 2. Build the Jest mock state directly

**Source.** src/runtime.js:6506 __mockMakeState; makeSpy, fn.mockClear and __mockJestState

Flux Inspector attributes 15.975 weighted seconds to the exact __mockMakeState source line. One parent chain accounts for 10.740 s: company-onboarding.service.spec.ts → clearAllMocks → __eachSpy → fn.mockClear → __mockMakeState. Ordinary Flux GC is 14.25% of non-wait weights. Unnamed native JIT and GC samples cannot identify this function; the GC share is context only.

Branch before constructing state. In Jest return a literal with calls, contexts, instances, invocationCallOrder and results in that order. Each field receives a fresh array. Keep Vitest’s six arrays and getter unchanged. This removes one unused array, one per-call accessor and two deletes from each Jest state creation.

**Preserve.** Mock clear replaces the Jest state object; old snapshots keep prior data. Before first call Jest has no own lastCall or settledResults. __mockJestState still adds writable lastCall after a recorded call. Preserve enumerable/writable/configurable flags, field order, state setter/reentrant/mockReset behavior, independent arrays across mocks. Vitest getter and settled results retain their current contract.

**TDD.** Perf red is the measured baseline; existing public state descriptors should already pass. Assert Reflect.ownKeys, descriptors and held references before/after calls and clear/reset in paired real Jest/Vitest probes. Verify the Jest branch does not run the Vitest factory; the baseline probe directly executes two deletes/one extra array per construction. Avoid a wall-clock assertion in CI.

**Prototype.** 140,000 Jest states per pass. Push one call and result, retain a rolling 197 states, checksum recorded calls/results and retained states. Four passes per timed sample. Compare Jest key/descriptor/fresh-array invariants and the live Vitest lastCall getter.

- jest-state: 355 → 30.5 ms (+91.4% less time)

**Risks and stopping rule.** Accidental cross-mock sharing or changes to lastCall, clear/reset, descriptor order, or Vitest mode. The full clearAllMocks loop, WeakRefs, actual mock invocation and GC frequency are outside the micro. Apply the full-app acceptance rule below.

## 3. Reuse stable leaf TS config options

**Source.** src/ts_cjs_interop.rs:17 config, :55 options, :81 enabled; src/runner.rs:4511 ts_commonjs_no_interop

Flux ordinary options → config → read_to_string → open → __open has 3,990 terminal weights; 2,561 __getattrlist weights occur below the TS config family. The actual Flux tsconfig is a leaf: module commonjs and esModuleInterop false. Keep normal canonicalization; its cost stays on both sides.

Memoize only a successful parsed leaf Options projection for a reliable file generation, including option presence/invalid/null states. Key by canonical config path and stamp. Cap at 128 keys. Keep the existing recursive path on any extends declaration, and on an uncertain or changing stamp. Never cache resolved parent paths or the whole inheritance graph here.

**Preserve.** Do not collapse missing, explicitly invalid and false options. Both commonjs() and enabled() must receive their original projections. Preserve JSONC handling, malformed reads, parent order/overlays, cycles/depth, package resolution and visible edits to any inherited parent. A child leaf in a recursive traversal may share only its own stable projection. A watch/reset boundary clears or generation-scopes cache state.

**TDD.** Use a read/parse counter and stable mock clock: repeated enabled/commonjs queries currently reparse. Require one parse per stable leaf and identical semantic output. Change fields at same size with restored mtime; replace inode; flip symlink; delete; change an extends parent or package export; break then fix JSONC. Simulate a race between initial and final stat and require no stale insertion.

**Prototype.** Frozen real Flux tsconfig from inventory. 8,500 canonicalizations and queries per sample. Same release serde_json and json_strip_comments rlibs as the profile build. Recent-file control copies the same input then stamps it fresh before the batch.

- tsconfig: 252.76 → 157.85 ms (+37.6% less time)
- tsconfig-recent: 246.6 → 262.99 ms (-6.6% less time)

**Risks and stopping rule.** Recent inputs pay stat plus normal parse. Skip unsupported precision, ambiguous stamp, unreadable files and non-regular paths. Changes in ctime as well as mtime matter. Cache full projects must fall back, preserving errors and side effects. Keep interop in transform keys. Prototype measures only enabled on one leaf and verifies delegate selection for extends, not the full inherited compiler path. Apply the full-app acceptance rule below.

## 4. Bulk-copy ordinary byte views into Buffer

**Source.** src/node_buffer_ops.js:432 __bufferFromArrayLike; src/runtime_backend.js __gzipSync; src/node_compat.rs return_bytes

Flux Inspector credits 1.291 weighted seconds to __bufferFromArrayLike; a 1.190 s chain passes through Buffer.from → __gzipSync → gunzipSync. The retained example leads to @mongodb-js/saslprep/dist/node.js. Ordinary native sample independently includes native_gzip → gunzip; that does not quantify the JS copy. The native method returns a fresh real Uint8Array.

After the existing two length reads and output allocation, bulk-copy a sufficiently large, fixed unshared genuine Uint8Array into a separate stock Buffer with captured %TypedArray%.prototype.set. Guard the stock target prototype/length contract, input brand and intrinsic length equality. Keep the original indexed loop for every nonmatching case.

**Preserve.** Return independent Buffer storage, including sliced byteOffsets; preserve source mutations, integer conversions, getter read order, sparse arrays, BigInt errors and non-iterating behavior. Keep the original length read once or twice as the conditional requires. Proxy and spoofed inputs, SharedArrayBuffer, resizable/detached buffers and altered target prototype length descriptors take original fallback. No mutable user .set or iterator dispatch on the fast lane. A fresh target cannot overlap the source.

**TDD.** Count indexed transfers on the actual 419,864-byte native gunzip result, old 419,864 vs proposed one checked bulk call, with full SHA-256 equality and independent backing stores. Preserve public Buffer outputs; cover offset, subclass/iterator, proxies, shadowed lengths, detached, RAB/SAB, bigints, altered prototypes and cross-realm inputs. Exercise source length getters that mutate or replace state during allocation. Keep sort of errors/exception timing unchanged.

**Prototype.** Six deterministic byte views of 64, 256, 1,024, 4,096, 32,768 and 131,072 bytes with offset 7; 4,200 copies/pass. Real saslprep source yields 2,004 compressed bytes and 419,864 decompressed bytes, 100 native decompress/copies/pass with digest checked against public gunzipSync. Short control is 120,000 copies/pass: Uint8Array and plain arrays of 12 sizes 0–255. Four passes/sample for each. The wrapper micro does not replace the real Buffer.from dispatch.

- buffer-copy: 1,386 → 20.5 ms (+98.5% less time)
- gunzip-output: 513.5 → 22 ms (+95.7% less time)
- short-buffer-fallback: 173 → 465 ms (-168.8% less time)

**Risks and stopping rule.** Short input is an explicit negative control; the guarded JS helper can deopt even with an early numeric size check. A large-copy win cannot pay for arbitrarily many small regressions. Consider keeping the existing small-loop body as a separate monomorphic helper when implementing; that alternative is unmeasured. Use representative small Buffer-heavy tests and full app CPU gates before acceptance. Apply the full-app acceptance rule below.

## 5. Avoid sorting the shared source map per insert

**Source.** src/runner.rs:7064 cap_app_sources; module_source insertion, cache hit and eviction under shared_sources mutex

Ordinary explicitly named cap_app_sources sort frames contribute 227 Flux terminal weights (141 quicksort, 82 small sort, 4 pivot) and 28 payroll weights (13, 14 and 1). The source clones every app path on every insert even below cap, then sorts all of them for an over-cap eviction. Native unclassified allocator weights cannot all be charged to this.

Keep an exact app-key count under the existing cache lock. Zero excess does no scan. For one excess, scan borrowed entries once to find the unique oldest app, then clone only its key and remove it. For multiple evictions or a tied oldest tick use the existing single-sort algorithm; no quadratic bulk shrink. Keep existing recency ticks.

**Preserve.** Node_modules entries are always retained. Edits replace an existing key without increasing app count. Fresh path/mode variants count separately. Hits update original last-use tick, stale-source races recheck under the same lock. Preserve exact incumbent tie outcome by invoking the original sort on the same map layout. Cap zero and dep-only maps must not panic. No change to source stamps, leaked external strings, source-map handling or coverage.

**TDD.** Count clones/scans under cap: old clones every app key; require no clones/scans until overflow. Compare resulting keys and recency against old eviction on identical seeded maps with hits, replacement, race and both mode bits. One excess should clone one unique victim; multiple overflow and tied ages go through prior trim. Include dep-only, zero cap, 8 KiB keys, bulk contraction and concurrent inserts.

**Prototype.** 2,600 actual tracked non-test Flux TypeScript module paths and 256 dependency URLs from Flux profiles. Cap 2,048, every fifth insertion revisits a prior key. Checksum covers sorted final keys, ages, flags and hit result. Distinct test compares tied and oversized-key maps to cloned same-seed controls, caps 0/5/2048/2600/2601/2602. Timed backlog trims to 2047/256/1/0 with surviving dep entries.

- source-lru: 93.41 → 3.41 ms (+96.3% less time)
- lru-backlog: 2.84 → 2.9 ms (-2.0% less time)

**Risks and stopping rule.** Count drift on replacing same path or when capped mode changes. The single-eviction path remains O(map capacity); a sparse map can still hurt. Bulk trim and ties remain O(n log n), not O(n × evictions). The micro stresses insert costs much more than the ordinary app profile; 1% wall may be unreachable. Apply the full-app acceptance rule below.

## Release decision

Parent to implement each proposal on its own branch from one frozen final release; five full workloads, four workers, exact inputs and per-file test identities, no missing/extra cases, 100% changed production branches before review. Compare each branch with the unchanged ordinary final runner using separate cold and warm ABBABAAB blocks per app (cold private transform cache and duration TMPDIR every run; warm independently populated caches and history on both sides). Record wall, CPU, RSS/order/load, do not mix cohorts. Keep >=1% workload wall win, or neutral wall with lower CPU, only after noise and correctness checks. Reject regressions/unsupported effects; public 0.8.9-vs-final sanity is a distinct prerequisite.

## Reproduce

From `/Users/grzegorz/github-flux/turbo-test/.local-work/app-perf-0810/astra-five-20261209`, run `sh run-final.sh` with the recorded frozen binary, release parsing rlibs, corpus and original cache bytes present. This overwrites the local current-run stdout; copy this evidence directory before rerunning. The stored absolute bytecode paths are read-only inputs. `corpus.json` in the retained raw directory binds their complete content hashes. `gzip-corpus.json` in the retained raw directory binds the fixed table and expanded bytes. `exemplars.json` in the retained raw directory records exact native sample file/line and representative JS chains. `stacks.json` in the retained raw directory and `js-stacks.json` in the retained raw directory contain additional parent/leaf breakdowns. No Cargo or consumer build is needed for these micros.

All scratch pilot samples and logs retained. The first JS trial lacked final Buffer guards and used one inner repetition. A stronger guarded trial exposed severe short-copy regressions; the later numeric cutoff is sampled with them disclosed. LRU first pilot used repeated min on bulk trims; final uses one existing sort for genuine backlog or ties. Initial rustc link failed on Apple linker reading Rust thin-LTO bitcode; final standalone rustc consumes the existing bitcode with thin-LTO. Earlier /usr/bin/time -lp wrappers printed full samples but returned 1 when sandbox denied kern.clockrate; final clean -p reruns retained all samples and all three exits are 0. No result-based outlier selection.

## Retained raw directory

`/Users/grzegorz/github-flux/turbo-test/.local-work/app-perf-0810/astra-five-20261209`.
The original report, all pilots, inputs, code and hashes remain unchanged there. This repo
copy changes only local report links. These are provisional-source microbenchmarks, not
final-release app timing receipts or accepted improvements.
