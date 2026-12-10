# Exact Jest + TS config combination

Both environments are complete: 32 measured runs and four full unmeasured warmups, all
passing. Each UI native-DOM run passes 7,551 tests; each Flux Node/Jest run passes 42,311.
No failed cases, new skips, missing files, source drift or exact current case-vector changes.
Four workers; separate cold/warm caches; exact `ABBABAAB` order for every block.
See the [all-sample source/SDK receipt](combined-06-jest-tsconfig-62e5.json) and
[independent both-environment correctness](combined-correctness-20261210.json).

A is unchanged stock 0.8.10. B combines only execution-order cuts 1 (Jest mock state)
and 3 (leaf TS config cache), from the same frozen release base, producer `62e5ae81` and SDK.
No Buffer, bytecode, source-LRU or extra runtime change is included.

Negative changes below mean less time/resource use by B.

| Block | Median wall | Mean wall | Median CPU | Mean CPU |
| --- | ---: | ---: | ---: | ---: |
| UI DOM cold | +0.97% | +1.35% | +0.68% | +1.85% |
| UI DOM warm | -8.79% | -8.65% | -8.44% | -7.94% |
| Flux Node cold | -5.38% | -11.19% | -7.36% | -12.27% |
| Flux Node warm | -9.08% | -13.59% | -7.65% | -11.48% |

UI cold is near neutral and its pairs split two/two. UI warm favors B in three of four
neighboring wall/CPU pairs. Flux cold favors B in three/four; Flux warm favors B in all
four wall/CPU pairs. Keep all samples and both statistics: the slower first Node stock
runs noticeably affect means, so neither the early 24% cold-pair result nor any prefix
stands in for these full blocks.

Node median maximum RSS falls 32.05% cold and 43.09% warm; every neighboring pair is
lower. Recorded Node retired instructions fall 10.04% cold and 9.62% warm, also lower
in every pair. UI instruction changes are much smaller. These counters and one local
host study do not identify every timing cause or establish fixed gains on Linux, Windows
or other workloads. RSS is an external process peak, not summed host/process-tree RAM.

The December 10 stock reference keeps full current titles. Its reviewed midnight refresh
changes no assertion or clock and adds no date normalization to actual comparisons.
The first overlapping-cleanup timing attempt remains invalid and separate; only the
clean v2 study contributes here.

The user later rejected the [1 + 3 + 5 trial](combined-07-dom-62e5.md) and selected
only 1 + 3 for the release candidate. The selected code is integrated on `release/0.8.10`
after [100% changed-production-branch coverage and one completed review/fix round](selected-13-review.md).
Final registry, integrated consumer, package and platform checks remain separate gates.
