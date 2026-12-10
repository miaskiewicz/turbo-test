# Jest mock-state first cut

All 16 measured Flux APIs runs and both full warmups passed 42,311 tests in 1,758 files,
with no skips, missing cases, status changes or source drift. Four workers, Node environment,
Jest compatibility, ordinary optimized binaries, independent caches and `ABBABAAB` order.
See the [raw-metric and provenance receipt](experimental-02-jest-state-62e5.json).

A is unchanged stock 0.8.10 with DOM `62e5ae81`; B is only the independent direct Jest
mock-state construction patch. It creates the five required arrays directly, avoiding
creation/deletion of Vitest-only state fields. Earlier standalone micro results suggest
potential; they are not substituted for these native application measurements.

Negative changes below mean less time/resource use by B.

| Metric | Cold | Warm |
| --- | ---: | ---: |
| Median wall | +1.53% | -0.76% |
| Mean wall | -3.90% | -4.89% |
| Median CPU | +0.27% | +0.49% |
| Mean CPU | -3.18% | -3.68% |
| Median maximum RSS | -32.19% | -40.67% |
| Median recorded retired instructions | -6.86% | -7.27% |

RSS and instruction counts fall in every neighboring pair, across both cache modes.
The RSS measurement is external maximum resident set size, not aggregate process-tree or
host RAM. Retired instructions are a work counter, not function-level attribution.
These observations support a memory/work reduction. Timing remains variable: wall pair
changes range from -12.46% to +7.86% cold and -18.86% to +9.76% warm. Means and medians
give different speed conclusions. Do not select only the favorable statistic.

This first cut alone did not establish the application speed/CPU acceptance rule.
The later [exact combined trial](combined-06-jest-tsconfig-62e5.md) supplied the selection
evidence; only 1 + 3 was integrated after [full changed-branch coverage and one review](selected-13-review.md).
A new iteration still needs independent source/build/correctness and timing evidence.

The prior payroll blocks are Vitest side-effect data, not proof of a Jest-path win.
The user reduced per-experiment repository scope while the UI cold block was in progress;
its live run drained, both completed runs passed, and the partial block remains retained
without an eight-run performance claim. The active Flux blocks are complete and separate.
All prior first-cut binaries already passed all five consumer correctness suites, as recorded
in the [functional receipt](experimental-functional-62e5.json).

Raw paths, all individual resource values, source/SDK/binary identities and pair estimates
are retained in the JSON receipt and the persistent task work root. Source LRU was the next first cut.
