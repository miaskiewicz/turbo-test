# v0.8.8 performance investigation

Measured 2026-11-30 on the same Apple M5 Max host, four workers, warmed transform caches, CI=1, isolated ui-design-components checkout at 1bdb0d26ad9f117bb068862180d4900eedc08847. Every run passed the same 485 test files / 7,526 tests with matching test inventories. No concurrent build or other lane's benchmark ran during timing. These are short diagnostic blocks, not confidence intervals or cross-platform claims.

## Main finding

The V8/DOM integration reproduces the approximately 5% warmed UI regression while holding the runner at v0.8.7 source. This identified the dependency upgrade as the main source of the measured UI slowdown. The follow-up below separates DOM source from the V8-upgrade path; payroll-specific attribution remains unmeasured.

A is the published v0.8.7 binary (V8 150.4.2, registry DOM 0.8.7). B uses the same runner source at 82c9c0f, with only the V8 158 synthetic-module Promise adapter, V8 158.0.0, and DOM cb89d966d41578e3723c554c754521d7d4c914ae. Shared dependency versions, sources and checksums match the current release graph. Only the new runner's unused notify platform dependencies are absent. Release optimization settings match; the baseline is the published binary, so this is not an independently rebuilt, fully compiler-controlled comparison.

| ABBA position | Engine/DOM graph | Wall seconds | Child CPU seconds |
|---|---|---:|---:|
| 1 | old (A) | 23.799 | 90.627 |
| 2 | new (B) | 25.197 | 97.611 |
| 3 | new (B) | 25.483 | 98.621 |
| 4 | old (A) | 24.461 | 94.888 |

Mean A: 24.130s wall / 92.758s CPU. Mean B: 25.340s wall / 98.116s CPU. Upgrade: **+5.02% wall / +5.78% CPU**. Both reverse-order halves favor the old graph. The prior release comparison measured +5.28% warmed UI wall time; the cold UI aggregate was effectively tied, so this should not be generalized to all workloads.

## Runner-source control

Holding the new V8/DOM graph fixed, current runner 794eaf4 averaged 26.656s versus the adapted v0.8.7 runner's 26.012s in another four-run ABBA block (-2.41% for old runner). However, the current runner's individual runs were 27.386s and 25.925s, spanning the old runner's results (26.045s and 25.980s). This block does not reliably attribute a separate regression to a runner feature.

## Rejected experiment

Disabling Maglev while retaining TurboFan, Fast API and the window snapshot made the current runner **13.20% slower / +14.08% CPU**, in a separate four-run ABBA block (28.398s default versus 32.147s no-Maglev). Correctness passed. The candidate remains isolated and was not merged. Fast API is already enabled in the release.

## Profile and source checks

One native sample of the full warmed current UI suite showed overlapping inclusive worker-stack categories: DOM dispatch 46.31%, property lookup 18.84%, optimizing JIT compilation 15.64%, module loading/resolution 11.51%, GC 7.24%, ownership reconciliation 5.48%. These are not additive self-CPU percentages and do not establish which code regressed.

Normal benchmark runs do not enable dependency fingerprinting or the legacy addon bridge. Disabled gates still have small costs; zero overhead is not claimed. Ownership-reconciliation source is identical between the registry DOM crate and the integrated revision. The mixed-environment snapshot fallback does not explain the DOM-only UI suite.

Raw reports, exact candidate patch, binary SHA256, dependency comparison and harnesses are retained locally under /private/tmp/tt-release-bench/hotspot/{experiment,attribution,engine-attribution}. The original installed test package was restored after each block. No runtime performance change was landed by this investigation. The controlled old-DOM/new-V8 follow-up is recorded below. This investigation does not claim an individual offending function.


## Follow-up: separating DOM source from the V8 upgrade

Prepared the published registry 0.8.7 core, layout and browser-env sources under /private/tmp/tt-old-dom-new-v8. Every file matches the published crate byte-for-byte except browser-env/Cargo.toml, whose V8 dependency changed from ~150.4.2 to ~158.0.0. **No DOM source adapter was necessary.** Single-V8 Cargo metadata verified the same generated V8 158 crate and the same checksum-verified SDK/bindings as the integrated build. Runner remains 82c9c0f with the same required synthetic-module Promise adapter. The new candidate passed a full correctness warmup before timing. Turbo-dom held CPU-heavy work during both measured blocks; a process preflight found no competing build/test workload.

### DOM source held against the same V8 158

Both locally built candidates use the same compiler, release settings, V8 SDK and runner. A is integrated DOM cb89d966; B is the unchanged registry DOM 0.8.7 source.

| Position | DOM | Wall seconds | Child CPU seconds |
|---|---|---:|---:|
| 1 | new | 26.672 | 101.770 |
| 2 | old | 25.717 | 99.408 |
| 3 | old | 25.996 | 100.486 |
| 4 | new | 25.801 | 99.847 |

New DOM mean: 26.237s wall / 100.809s CPU. Old DOM mean: 25.856s wall / 99.947s CPU. New source costs +1.47% wall / +0.86% CPU relative to old source. This is small compared with the total regression and close to within-block variation; it is not proof of a separate DOM-source regression or of zero DOM cost.

### Old DOM held fixed, V8 150 versus 158

A is published v0.8.7 on V8 150.4.2. B is the same runner/DOM source on V8 158.0.0, with the required synthetic-module Promise adapter. Both caches were warm; no additional warmup was included in the measured block.

| Position | V8 | Wall seconds | Child CPU seconds |
|---|---|---:|---:|
| 1 | 150 | 25.379 | 97.043 |
| 2 | 158 | 27.500 | 106.174 |
| 3 | 158 | 25.950 | 100.493 |
| 4 | 150 | 24.993 | 96.670 |

V8 150 mean: 25.186s wall / 96.856s CPU. V8 158 mean: 26.725s wall / 103.334s CPU: **+6.11% wall / +6.69% CPU**. V8 158 was slower in both order-balanced halves. Every warmup/measured run passed the same 7,526 tests with identical inventories.

The evidence points primarily to the **V8-upgrade path**, rather than the turbo-dom source changes. It does not isolate a V8 internal subsystem: the comparison still includes the required runner adapter, SDK build differences and published-versus-local toolchain provenance. These are short blocks; percentages from different blocks must not be subtracted or added to allocate exact shares. A payroll conclusion would require its own measurement.

Exact candidate source identity, binary SHA256, raw reports and harnesses are retained under /private/tmp/tt-release-bench/hotspot/{dom-v8-split,v8-only}. No performance flag or runtime change was merged; Maglev and Fast API remain enabled.


## Runner optimization: background compilation with spare cores

A separate runner-side experiment retained V8 158, DOM cb89d966 and all GC/heap settings, replacing --single-threaded with --single-threaded-gc. This allows background compilation while GC stays on the test worker. Four-worker ABBA runs used the same SDK/compiler, fixture commits, identical inventories and independent warmed caches; each candidate had one correctness warmup. No profiling instrumentation was enabled.

| Suite | Release wall | Candidate wall | Wall change | Child CPU change | Passing tests |
|---|---:|---:|---:|---:|---|
| UI | 27.257s | 23.998s | -11.96% | +15.51% | 7,526 |
| Payroll | 68.676s | 63.922s | -6.92% | +17.17% | 38,466; one expected skip |

Both order-balanced halves improved in both suites. This is a latency win using spare CPU capacity, **not** reduced CPU work. Normal desktop activity remained; during the payroll block another lane reported a saved-profile Python parse lasting 3.98s wall. Retain that qualification: these are short practical sanity checks, not fully isolated confidence intervals. No additional runs were added automatically.

The final policy automatically permits background compilation only when at least 8 logical CPUs are available and requested workers use at most half of them. Full-core worker pools and small hosts retain --single-threaded. TURBO_BACKGROUND_JIT=0 disables it; =1 forces it. TURBO_V8_FLAGS still overrides all defaults, including an explicitly empty value. Explicit heap limits keep their previous sizing policy. Effective flags remain in snapshot/cache keys.

UI timing used the initial always-background prototype; the final automatic policy selects exactly the same flags for this four-worker/18-CPU configuration. Payroll timing used the final automatic-policy build. Unit boundary/override tests, snapshot-key tests, an end-to-end 0→1→0 window-snapshot regression, the Fast API semantics regression and all 23 #466 Node/DOM compatibility regressions passed. Clippy all-targets with warnings denied, formatting and CC <= 7 passed. Source and DOM dependency pins were not changed by this optimization.

Raw runs, candidate patch and SHA256 records are retained locally under /private/tmp/tt-release-bench/hotspot/{concurrent-jit,background-jit-payroll}. No universal 10% claim is made: the observed gain depends on the suite, worker count and spare CPU capacity.


## Second runner iteration: bound background compiler work

Baseline is the accepted background-JIT build from bbd4d07. Candidate keeps the same runner,
DOM cb89d966, V8 158 SDK, compiler, heap settings, foreground GC, Maglev and Fast API; it sets
`--concurrent-maglev-max-threads=1 --concurrent-turbofan-max-threads=1
--concurrent-recompilation-queue-length=2` only in the existing background-JIT branch.
Small/full-core hosts and explicit custom V8 flags keep their prior behavior.

Prespecified UI acceptance required approximately 3% lower CPU time, both paired CPU directions
favorable, and no more than approximately 2% elapsed regression. Payroll was the secondary
regression check: preserve elapsed and CPU within approximately 2%, with matching inventories.
No extra blocks were added to seek a favorable result.

The accepted automatic-policy binary had not warmed its independent UI cache, so both UI
binaries received full correctness warmups before the four measured ABBA runs. Payroll needed
one candidate warmup; its baseline cache was already warm. Warmups are excluded below.

| Suite | Accepted wall | Bounded wall | Wall change | Accepted child CPU | Bounded child CPU | CPU change |
|---|---:|---:|---:|---:|---:|---:|
| UI | 25.874s | 25.207s | -2.58% | 130.503s | 125.772s | -3.63% |
| Payroll | 62.921s | 62.899s | -0.03% | 309.668s | 306.726s | -0.95% |

UI paired CPU changes were -3.30% and -3.94%; paired elapsed changes were -2.18% and -2.96%.
Payroll is effectively flat: its paired directions disagree, so the -0.95% mean CPU value is
not claimed as a proven payroll improvement. The decision retains the consistent directional
UI screen without introducing a material payroll regression; these short checks do not prove
a universal benefit. Normal desktop activity remained, including low-CPU Chrome testing helpers
in the payroll process preflight; other coordinated build/test/profile lanes held heavy work.

Every UI run passed all 7,526 tests; every payroll run passed 38,466 with one expected skip.
Inventories matched exactly. The flags unit test was observed failing before implementation,
then passed; window-snapshot mode switching, Fast API semantics and all 23 Node/DOM compatibility
regressions passed. Clippy all-targets with warnings denied, formatting and CC <= 7 passed.
Raw runs, exact candidate patch, binary SHA256 and prespecified plans are retained under
/private/tmp/tt-release-bench/hotspot/{jit-cpu-cap,jit-cpu-cap-payroll}.

The accepted faster policy remains enabled under the same spare-core guard. This iteration
reduces measured UI CPU time relative to that policy; it does not eliminate the original CPU
tradeoff or justify adding percentages measured in different blocks.


## Rejected experiment: delay TurboFan tiering

Against the accepted `86e9247` build, tested adding
`--invocation-count-for-turbofan=6000` only in the background-JIT branch (V8 default: 3000).
The setting feeds V8's tiering budget and can affect loops; separate Maglev and OSR flags,
compiler bounds, GC, heap sizing and Fast API were unchanged. Same SDK/compiler/DOM and four
workers, one candidate correctness warmup, then exactly four warmed UI ABBA runs.

| Build | Mean wall | Mean child CPU |
|---|---:|---:|
| Accepted | 23.469s | 117.483s |
| Delayed TurboFan | 23.839s | 125.899s |

The candidate used **7.16% more CPU time** and took **1.58% longer**. Both paired CPU directions
were worse. All 7,526 tests passed with identical inventories, and the flags/snapshot checks
passed, but the candidate failed the prespecified CPU-reduction screen. Rejected without
expanding to payroll or changing release runtime settings. This measures net cost; it does
not separately attribute time to compilation versus execution in lower optimization tiers.
Normal desktop activity remained; other coordinated native build/test/profile lanes held.
Raw runs, binary SHA256, source patch and plan are retained locally under
`/private/tmp/tt-release-bench/hotspot/jit-tier-delay`.
