# Buffer copy first cut

This is the fifth cut in user-visible execution order, internally trial `04-buffer-copy`.
All 16 measured Flux APIs runs and both full warmups passed 42,311 tests in 1,758 files,
with no skips, missing cases, status changes or source drift. Four workers, Node environment,
Jest compatibility, ordinary optimized binaries, independent caches and `ABBABAAB` order.
See the [all-sample and provenance receipt](experimental-04-buffer-copy-62e5.json).

A is unchanged stock 0.8.10 with DOM `62e5ae81`. B is only the independent guarded bulk
copy for large ordinary byte views into the stock Buffer. Small, shared, resizable, proxy,
spoofed and altered-prototype cases retain the scalar fallback. The real native bulk-path
and scalar getter-count controls passed, as did the earlier all-five correctness checks
in the [functional receipt](experimental-functional-62e5.json).

Negative changes below mean less time/resource use by B.

| Metric | Cold | Warm |
| --- | ---: | ---: |
| Median wall | -4.13% | +3.35% |
| Mean wall | -3.12% | +3.57% |
| Median CPU | -5.28% | +3.17% |
| Mean CPU | -4.11% | +3.32% |
| Median maximum RSS | +0.81% | -0.40% |
| Median recorded retired instructions | -0.64% | -0.81% |

Both wall summaries favor B cold and stock warm. Neighboring wall pairs split two/two
in each mode. Recorded instruction counts are lower in every pair, but do not prove a fixed
wall-time gain. The result is mixed; no steady application speed win is accepted here.

The first six warm samples appeared favorable: median wall 5.88% faster and CPU 5.62%
lower, with mean wall only 0.83% faster. The final pair reversed those incomplete estimates.
Every sample remains retained; the final complete eight-run block is the reported result.
No favorable prefix replaces it. The standalone prototype's small-copy losses also remain
relevant: helper separation and behavior controls do not by themselves prove the absence
of a small-copy performance regression in this exact native build.

The user then requested exact 1 + 3 and exact 1 + 3 + 5 comparisons against stock.
The [triple DOM result and partial Node run](combined-07-dom-62e5.md) remain retained.
The user rejected Buffer 5 and chose only 1 + 3. No Buffer change enters the release.
