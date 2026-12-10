# Five-consumer 0.8.10 study protocol

Status: all five full suites pass on reviewed DOM `62e5ae81` plus the unchanged reviewed
runner frame fix: 92,050 passed, zero failed, six existing skipped. See [the fresh runtime
correctness receipt](correctness-dom62e5-final.json) and [the website source-refresh note](source-refresh-dom62e5.md).
Build and one-V8 checks pass with the same reviewed SDK. The [new ordinary control](control-dom62e5.json) is
frozen at source `0a381fb68046edd3133ced0bad80a5360556faa1`; independent trials share
this producer on both sides. The [complete version
comparison](sanity-811f-final.md) retains ten valid cohorts (80/80 measured runs, ten warmups)
on its original `811f2d01` producer and source `76ded63bfa1a4917d175366621fbc6365947b832`.
It is historical for that graph, not timing proof for62e5. Warm DOM wall medians were slower;
root cause remains unproven, with unrelated host activity disclosed. The earlier
[partial checkpoint](sanity-811f-partial.md) remains historical.

The requested [fresh warm-only UI stock baseline](stock-ui-warm-62e5.md) is complete:
all eight7551-case runs pass. Median wall favors stock0.8.10 by1.12%, mean wall favors0.8.9
by2.74%; treat this variable block as near neutral, with every sample/load note retained.

Earlier [a2e](correctness-doma2e-final.json) and [0fe](correctness-dom0fe-raf.json) receipts
stay source-bound. All five [Inspector-enabled profiles](five-a2e-diagnostic.md) and
[ordinary native controls](five-a2e-native-controls.md) are complete on the recorded a2e
predecessor. They retain their original source labels. The runner files targeted by Astra
are unchanged; the final producer's traversal/bootstrap/codec/helper changes are distinct.
The [five measured Astra proposals](astra-five-proposals.md) include first-touch,
recent-config and small-copy losses. All five independent first-cut trial binaries now
pass their native/source gates and all five consumer suites; see the
[source-verified functional receipt](experimental-functional-62e5.json).
No experimental application win or merge acceptance is claimed by that receipt.
The reusable tooling is validated separately in [the tooling receipt](../perf-tooling-0810/README.md).
The frame change has [two scoped adversarial review passes](frame-reviews.md).
The [trial build-source correction](build-source-guard.md) invalidates shared-target v1
trial attribution. Isolated targets and runtime source probes now guard every candidate;
all functional trial gates passed after rebuilding. Experimental timing is in progress.

The user then reduced the timing scope: use a relevant hotspot-backed workload for each
experiment, rather than time every repository for every cut. All five proposals have direct
Flux APIs evidence, so the active study uses Flux Node/Jest cold and warm blocks against the
same ordinary control (ten planned blocks, 80 measured runs). Payroll's completed first-cut
blocks remain Vitest side-effect data, not evidence that the Jest path became faster.
The unused UI block stopped after its live run drained; both retained runs passed, but the
partial block is not a valid eight-run result. No native run was terminated.
The scope change and prior raw data are retained under the durable work root.

The [first completed experimental result](experimental-02-jest-state-62e5.md), direct Jest
mock-state construction, reduces measured Flux RSS and recorded instructions in every pair.
Speed remains inconclusive; it is a candidate for confirmation, not an accepted merge.
The [source-cache first cut](experimental-05-source-lru-62e5.md) is also complete: cold
timing is poor and warm point estimates are favorable, with substantial host/run variation.
Keep/drop decisions wait until all five first cuts finish, per the user's later direction.
The [leaf TS config-cache first cut](experimental-03-tsconfig-leaf-62e5.md) is complete:
both wall/CPU point summaries favor it, and recorded instructions fall in every pair;
pair timing remains variable. The user provisionally shortlisted Jest mock state and TS
config cache, without a final keep or merge decision.

The user later [rejected bytecode reuse](experimental-01-bytecode-memo-62e5.md), the fourth
cut in execution order, during its warm block. All completed tests passed; the partial warm
block is retained without a full-block timing claim. The [Buffer copy first cut](experimental-04-buffer-copy-62e5.md)
is now complete: cold favors B and warm favors stock, with all 16 measured runs passing.
The user requests both exact combinations: Jest mock state + TS config, and Jest mock
state + TS config + Buffer, against the same stock control. Each uses a fresh source-owned build,
correctness checks and separate cold/warm blocks. The selected 1 + 3 study is complete.

Both builds and [both-environment correctness](combined-correctness-20261210.json) now pass:
each combo passes 7,551 UI native-DOM tests and 42,311 Flux Node/Jest tests. The user
explicitly expanded combo timing to both repositories; each gets cold and warm `ABBABAAB`
blocks. The timing study is `combo-two-envs-62e5-20261210-v2`, with the same frozen stock control.
The [1 + 3 UI DOM portion](combined-06-dom-62e5.md) is complete: cold is near neutral,
warm wall median is 8.79% faster and CPU median 8.44% lower, all 16 measured runs passing.
The [complete 1 + 3 both-environment result](combined-06-jest-tsconfig-62e5.md) is now saved:
Flux cold wall/CPU medians improve 5.38%/7.36%, warm 9.08%/7.65%, with Node peak RSS
32.05%/43.09% lower. All 32 measured runs pass. The user selected only 1 + 3 for RC integration, after
[100% changed-production-branch coverage and one completed adversarial review/fix round](selected-13-review.md).
The [rejected triple](combined-07-dom-62e5.md) has two complete DOM blocks and an
incomplete passing Node cold prefix; it has no full Node timing result.

Midnight changed 27 date-bearing parameterized Flux titles in eight unchanged source files.
Counts, statuses, ancestry and source were unchanged. Fresh independent stock runs in both
environments established the December 10 case reference, preserving exact current titles.
No assertion, test clock or date normalization was changed. The original reference and
the stopped three-way comparison remain retained; the same immutable three-way Node run
matches today's independent stock case vector exactly. Eight new guard checks verify
the scoped two-repo reference rejects missing/failed/empty/source-changed workloads and
still rejects changed dates or statuses in actual comparisons.

The first combo timing attempt overlapped generated primary-cache cleanup by 8.6 seconds.
That attempt was retained as invalid, its live native run drained, and all timing restarted
under the fresh v2 label after cleanup completed. None of its performance values is used.

User-visible execution numbers are 1 Jest state, 2 source cache, 3 TS config, 4 bytecode reuse
(rejected) and 5 Buffer copy. Artifact filenames retain the original independent proposal IDs.
After those experiments, the user requests publication confirmation from the DOM chat,
then a final consumer repin/rebuild. Keep the timing control frozen until timing finishes;
do not mix a new dependency origin or final release binary into an existing block.

A failed first cut may get a follow-up when the data identifies a specific cause and remedy.
Keep its source, build, correctness and timing records separate, compare with the same stock
control, and retain the failed cut. Do not select only favorable samples or blend versions.

## Workloads and correctness

Use the complete configured own-source workload in each repository, with four workers.
The published 0.8.9 baseline passes the following inventory. Existing skipped tests remain
visible; missing files, new skips, failed cases, changed counts and changed inputs invalidate a run.

| Repository | Environment | Files | Passed | Existing skipped |
| --- | --- | ---: | ---: | ---: |
| payroll-app | Native DOM | 2413 | 39396 | 1 |
| ui-design-components | Native DOM | 486 | 7551 | 0 |
| website-global | Native DOM | 140 | 2007 | 5 |
| standalone-chat-app | Native DOM | 68 | 785 | 0 |
| flux-apis | Node, Jest compatibility | 1758 | 42311 | 0 |

Website's separate Node helper suite also has ten passing tests. Chat runs from a
byte-identical tracked-source copy with its original config and dependency tree; this
avoids saved nested worktrees being mistaken for the application's own tests.
Flux uses its existing libxmljs2 bridge with Node 26.11.0 / ABI 147. Dependencies are not
rebuilt or replaced in the consumers. All runs use CI snapshot rules, NODE_ENV=test and TZ=UTC.

Freeze source/config/test inventories, binary hashes, DOM/V8 provenance, Node bridge,
installed dependencies and worker count. Compare per-file identities and statuses as well
as totals. Keep complete original reports. Three reviewed Flux files have generated UUID
or Error-stack display titles: only the UUIDv4 tokens and anonymous runtime stack offsets
are normalized in the study comparison, with source bytes, title text and statuses otherwise
strict. Two reviewed payroll files serialize an ApiError's creation-time timestamp in
parameterized titles. Only that ISO `timestamp` field is normalized there; error details,
effective dates, title text and statuses stay strict. Original strict-check stops and raw
reports remain retained beside the reviewed comparison. This does not change tests or assertions.

## Balanced timing blocks

The completed first study used A = verified published 0.8.9 and B = ordinary 0.8.10
with DOM `811f2d01`, tied to [its own correctness proof](correctness-dom811f-final.json).
Its exact source/binary/cache inputs stay frozen. No experimental change entered that B.

The new ordinary DOM `62e5ae81` control has [fresh five-consumer correctness](correctness-dom62e5-final.json)
and a [verified current website snapshot](source-refresh-dom62e5.md). Later independent
experiments use A = that new ordinary build and B = one patch with the same producer and
source snapshot on both sides. Retain the old811f controls and results separately; never
mix graphs or label the old version study as new62e5 timings. Diagnostic builds never enter timing.

Each selected timing workload gets two separate blocks, each in exact order `A B B A B A A B`:

- Runner-cold: every invocation has a new transform-cache directory and new short TMPDIR,
  including empty duration history. No measured invocation reuses either side's prior cache.
- Warm: each side gets one full unmeasured warmup, then reuses its own independent populated
  transform cache and TMPDIR for the eight measured invocations.

Installed dependencies stay fixed and the OS page cache is not flushed. Runner-cold does
not measure npm installation or claim a fresh VM/filesystem cache. It tracks runner cache
cost relevant to fresh CI jobs; dependency installation requires a separate study.

Record every run's external wall, user/system CPU, maximum RSS, faults and switches,
source/binary hashes and host load. Do not overlap timing with builds, profiles or other
heavy jobs. Retain unfavorable runs; never trim out a failure or substitute a new sample.
Report cold and warm separately, per repository, with all four A and four B measurements.
A point estimate of at least 1% less wall time, or neutral wall with lower CPU, is a candidate
win. Inspect variation and repeat borderline/noisy blocks before accepting a claim.
Correctness changes invalidate a speed claim.
The [timing-driver guards](timing-guards.md) bind every run to the saved green workload,
so agreement between A and B cannot hide shared drift.

## Profiles and five independent trials

After correctness passes, use [the reusable native/V8/resource workflow](../../PERFORMANCE-PROFILING.md)
on all five full workloads. Save compact reports and interpretation here, with exact source,
SDK, build and raw-artifact paths. Sampled JavaScript time is not measured native CPU;
process-tree RSS can double-count shared pages. Retain unknown symbols and missing samples.

Give the user-requested Astra agent those actual reports, frozen source/binary manifests
and a 20-minute deadline. Require exactly five independent source-backed proposals and
behavior-checked microbenchmarks with raw controls, sample order and checksums. A microbench
shows potential, not an application win.

After the version comparison finishes, implement each proposal on its own branch from
the frozen release control. Use TDD; all five first cuts passed all five correctness suites
before experimental timing. After the user's scope reduction, follow-up cuts need focused
semantic regressions and the selected full workload. Run the same cold/warm blocks against
the unchanged plain 0.8.10 binary. Validate the final accepted combined release against all
five workloads. The user clarified that 100% changed-production-branch
coverage is required only for candidates selected to merge, before their one review/fix
round and merge. Rejected trials do not need that coverage gate. Retain every trial
and its raw evidence. Do not change tests, isolation, mock defaults, teardown, coverage
floors or fallback behavior to improve a result.

## Durable raw work

Raw task files, manifests, checkpoint reports, source-bound input inventories and the
correctness/timing driver live at:
`/Users/grzegorz/github-flux/turbo-test/.local-work/app-perf-0810`.
Diagnostic consumer copies and profiler captures live under:
`/Users/grzegorz/.local/share/turbo-test/app-perf-0810`.
These are persistent paths. Commit final compact app reports and conclusions here when
valid captures and timing blocks exist; the protocol is not a result receipt.
