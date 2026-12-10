# Jest + TS config: UI DOM portion

This is the exact combination of execution-order cuts 1 and 3, with no Buffer, bytecode,
source-LRU or extra runtime change. Both optimized binaries use the frozen reviewed
DOM `62e5ae81` and SDK. The unchanged stock 0.8.10 binary is A; this combination is B.
See [source, samples and metrics](combined-06-dom-62e5.json) and
[both-environment correctness](combined-correctness-20261210.json).

The full UI own-source suite runs in native DOM mode (`jsdom` CLI alias), with Vitest
semantics and four workers. All 16 measured runs and both full warmups passed 7,551 tests
with no skips, failed cases, missing files, source drift or current case-vector differences.
Each cache mode uses exact `ABBABAAB` order and its own independent cache policy.

Negative changes below mean less time/resource use by B.

| Metric | Cold | Warm |
| --- | ---: | ---: |
| Median wall | +0.97% | -8.79% |
| Mean wall | +1.35% | -8.65% |
| Median CPU | +0.68% | -8.44% |
| Mean CPU | +1.85% | -7.94% |
| Median maximum RSS | -0.73% | -2.19% |
| Median recorded retired instructions | -0.01% | -0.31% |

Cold wall pairs split two/two and its point result is near neutral. Warm wall/CPU favor B
in three of four neighboring pairs, with consistent favorable mean and median summaries.
Recorded instructions change much less than CPU time; this receipt does not identify a
causal mechanism or guarantee a fixed speed percentage on other hosts or workloads.

The later [complete both-environment result](combined-06-jest-tsconfig-62e5.md) now includes
Flux Node/Jest timing. The user later [rejected the separate 1 + 3 + 5 trial](combined-07-dom-62e5.md). This DOM-only
receipt remains a portion of that record, not an additive prediction for the triple or a
production merge receipt. All earlier invalid/partial attempts remain retained separately.
