# Rejected Jest + TS config + Buffer combination

The user dropped Buffer (execution cut 5) and chose only cuts 1 + 3 for the release
candidate, subject to changed-branch coverage and one review/fix round.
The [complete DOM samples](combined-07-dom-62e5.json) remain retained.

A is stock 0.8.10; B combines Jest mock state, TS leaf-config cache and Buffer copy,
with the same reviewed producer `62e5ae81`, SDK and four workers. Each DOM block used
`ABBABAAB`; warm has one unmeasured full warmup per side. All measured DOM runs pass
7,551 tests with the exact frozen source and case vectors.

| DOM block | Median wall change | Mean wall change | Median CPU change |
| --- | ---: | ---: | ---: |
| Cold | +7.42% | +12.44% | +5.52% |
| Warm | +27.81% | +24.03% | +23.51% |

Positive values mean B used more time. These are observed local results, not proof
that Buffer alone caused the difference: instruction changes are small and separate
cohorts had different host/run variation. No unfavorable sample was removed.

The Node cold prefix completed `A B B A`, all passing 42,311 tests, before the user's
stop took effect between runs. Node warm never started. That prefix is incomplete;
there is no full Node timing result for this triple. No native run was killed.
Raw results remain under `.local-work/app-perf-0810/comparisons/` with study label
`combo-two-envs-62e5-20261210-v2-07-combined-jest-tsconfig-buffer`.

See the [selected 1 + 3 full result](combined-06-jest-tsconfig-62e5.md) and
[both-build correctness](combined-correctness-20261210.json). No triple merge is planned.
