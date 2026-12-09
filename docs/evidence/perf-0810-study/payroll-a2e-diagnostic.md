# Payroll diagnostic profile — runner 8d1131a / DOM a2e18dde

This is a full-workload structural profile of the already validated consumer graph,
not an A/B result or the final release candidate. The [compact report](payroll-a2e-diagnostic.json)
records the exact runner, producer dependency inputs, SDK, binary and consumer hashes.
The [other four consumer profiles](five-a2e-diagnostic.md) are now complete too.
A later source change does not inherit this receipt.

## Correctness and retained evidence

All 2,413 files produced V8 profiles. Both the full warmup and captured run passed
39,396 tests with one existing skip and no failures. Their per-file test identities and
statuses match the uninstrumented a2e correctness checkpoint. Two reviewed files use the
narrow timestamp-title comparison described in the [study protocol](README.md); original
reports are retained. The generic capture's declaration comparison is followed by the
study's stricter title-fragment comparison. Inputs and binary hashes stayed unchanged.

Raw data, including all 2,413 Inspector profiles, 40 native sample chunks, 681 resource
samples, warmup/capture reports and `study-context.json`, is retained at:
`/Users/grzegorz/.local/share/turbo-test/app-perf-0810/captures/validated-a2e-8d1131a/payroll-app`.
The extra standard-comparison receipt is retained at:
`/Users/grzegorz/github-flux/turbo-test/.local-work/app-perf-0810/payroll-profile-validated.json`.
The coordinator was paused between repositories; the payroll run finished normally.

## Observed work

These are aggregated Inspector self-sample weights across four workers, not native CPU
seconds or wall shares. The analyzer retains 57 negative time deltas from V8; no samples
were discarded. Rows with empty URLs or generic names cannot identify a unique source
function without tracing their raw call trees.

| Sampled frame | Aggregate weighted seconds | Next check |
| --- | ---: | --- |
| `req` (empty URL, line 8129) | 246.533 | Map snapshot/module-loading frame; separate cache lookup from module evaluation |
| `get style` | 48.400 | Check binding/property dispatch and identity retention |
| `add` (empty URL, line 33) | 41.530 | Identify raw parent stacks before assigning ownership |
| `__ns.projectNativeNode` | 38.848 | Inspect projection paths and already-projected nodes |
| `addEventListener` | 35.266 | Inspect listener registration/removal lifecycle |
| `bezierCurveTo` | 34.825 | Identify setup/canvas-mock path and preserve observable behavior |

Inspector also records 113.677 weighted seconds for GC, 230.713 for idle, and 193.306
for unnamed frames. These remain explicit rather than attributed to a proposed optimization.

Native leaf buckets contain 4,234,246 sample weights: 3,555,317 wait and 678,929 non-wait.
Among non-wait weights, 367,750 remain unclassified; 67,818 are JavaScript execution,
66,067 property/IC work, 62,355 parse/compile, 52,351 memory, 36,783 native DOM,
25,292 GC and 513 filesystem. Classification is a diagnostic heuristic. Wait samples
include helper threads and do not mean the main thread spent that share idle.

Prominent symbols include V8 source-position/line-table work, property lookup and
snapshot deserialization. Inspector itself enables compilation/logging/source-position
work, so the parse/compile and profiling symbols need a native-only capture of the ordinary
release binary before they can support a production bottleneck claim. `reconcile_all`
remains visible (7,422 leaf weights); this alone does not establish a repeated ownership bug.

## Resources and limits

The diagnostic invocation observed 748.91 seconds external wall, 888.15 user and 99.94
system CPU seconds, and 2,408,972,288 bytes maximum RSS. These are capture metadata,
not a baseline comparison. Process-tree sampled peak summed RSS was 2,339,328 KiB;
shared pages may be counted twice, and `ps` CPU percentages are lifetime averages.

Concurrent upstream release tests/builds were running. Host load averages before/after
were about 24/18/13 and 21/27/25. Sampling and host contention affect the capture, so these
values cannot be used to claim a speed win, regression, or ordinary release resource cost.
Native attach misses some startup. Child Node JavaScript is outside the runner Inspector.

The [ordinary-binary native controls](five-a2e-native-controls.md) are complete. Next map
repeated hot frames to exact source. Give the complete data to the requested
20-minute Astra review. Each proposal still needs behavior-checked microbenchmarks, TDD,
full consumer correctness and separate cold/warm balanced A/B blocks on a quiet host.
