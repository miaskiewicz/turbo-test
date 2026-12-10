# Shared source-cache first cut

All 16 measured Flux APIs runs and both full warmups passed 42,311 tests in 1,758 files,
with no skips, missing cases, status changes or source drift. Four workers, Node environment,
Jest compatibility, ordinary optimized binaries, independent caches and `ABBABAAB` order.
See the [all-sample and provenance receipt](experimental-05-source-lru-62e5.json).

A is the unchanged stock 0.8.10 control with DOM `62e5ae81`. B is only the independent
shared-source entry-count/eviction patch: avoid copying/sorting app paths below the cap,
use a single minimum scan for unique single eviction, and preserve the original sort for
ties and bulk trims. Its saved build log confirms an optimized release build; isolated
source ownership, actual built-source probes and SDK checks passed before timing.

Negative changes below mean less time/resource use by B.

| Metric | Cold | Warm |
| --- | ---: | ---: |
| Median wall | +41.23% | -9.46% |
| Mean wall | +50.87% | -7.25% |
| Median CPU | +9.71% | -9.07% |
| Mean CPU | +10.40% | -8.51% |
| Median maximum RSS | -2.46% | -2.90% |
| Median recorded retired instructions | -0.36% | -0.15% |

Cold is a poor result: all four neighboring wall pairs favor stock. Keep those losses;
do not replace the first long trial run or dismiss the entire effect as noise. Warm has
three favorable neighboring wall pairs and one strongly unfavorable pair. The small
instruction-count difference does not establish a causal explanation for the large
wall/CPU differences. Means, medians, individual samples and pair estimates remain visible.

The host was variable. Stock itself moved from 273 seconds to 211 seconds and later near
100 seconds within the cold block. A short five-second passive CPU-time reading observed
the VM using about 132% CPU and Docker about 20%, alongside the native runner. This proves
background work was present during that interval, not that it caused all differences or
that the host was continuously monitored. The raw interval and all resource logs remain
in the durable task work root. No profiler, build or heavy test ran alongside timing.

The user deferred selection until later trials, then chose only the
[Jest + TS config combination](combined-06-jest-tsconfig-62e5.md). Source LRU is excluded.
A follow-up needs a specific evidence-led change, independent source/build record and
unchanged stock control. The [first-cut functional receipt](experimental-functional-62e5.json)
retains its all-five correctness separately from these Flux timing blocks.
