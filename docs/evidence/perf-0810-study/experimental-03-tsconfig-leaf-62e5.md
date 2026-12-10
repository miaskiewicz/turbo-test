# Leaf TS config-cache first cut

All 16 measured Flux APIs runs and both full warmups passed 42,311 tests in 1,758 files,
with no skips, missing cases, status changes or source drift. Four workers, Node environment,
Jest compatibility, ordinary optimized binaries, independent caches and `ABBABAAB` order.
See the [all-sample and provenance receipt](experimental-03-tsconfig-leaf-62e5.json).

A is unchanged stock 0.8.10 with DOM `62e5ae81`. B is only the independent bounded cache
of parsed positive leaf TS options. Canonicalization and inherited-config handling retain
their existing paths. Metadata checks and recent/changed-file fallback guard reuse; negative
lookups are not memoized. Initial native behavior tests and all-five consumer correctness
are recorded separately in the [functional receipt](experimental-functional-62e5.json).

Negative changes below mean less time/resource use by B.

| Metric | Cold | Warm |
| --- | ---: | ---: |
| Median wall | -3.60% | -11.17% |
| Mean wall | -2.62% | -1.39% |
| Median CPU | -6.70% | -10.21% |
| Mean CPU | -4.16% | -1.65% |
| Median maximum RSS | -0.22% | +0.60% |
| Median recorded retired instructions | -3.04% | -2.74% |

Means and medians favor the candidate in both cache modes. Pair variation is substantial:
three cold wall pairs favor B and one favors stock; warm pairs split two/two. Wall changes
range from -25.75% to +32.35% cold and -18.72% to +12.15% warm. Recorded instruction counts
fall in every pair, supporting a work reduction without proving a fixed speed percentage.
All samples and both summary statistics stay visible; no unfavorable pair was removed.

The user initially shortlisted this cut and Jest mock state, then selected their
[exact 1 + 3 combination](combined-06-jest-tsconfig-62e5.md). It is integrated after
[100% changed-branch coverage and one review](selected-13-review.md). These first-cut
measurements remain local source/SDK evidence, not Linux/Windows performance proof.
A follow-up source change needs its own build, correctness and timing record.
