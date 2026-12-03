# flux-apis Jest comparison — December 1, 2026

Both runners passed the same complete 1,659-file / 39,090-test backend suite with four
workers. The fixed local v0.8.8 tarball had first passed all five consumer suites.
Native legacy-addon support was explicitly enabled for libxmljs2. Both runners used
Node 26.11.0, silent logging, the same source/config, and an unchanged warmed cache.
Jest was 30.5.2. CPU time is waited child-process user plus system CPU, not host utilization.

The user shortened the planned 16 runs while run five was active. The five complete
runs below were kept; no running test was interrupted and run six never started.
The complete first ABBA block is the primary comparison. The fifth Jest run is
supplemental; pooling all five has unequal sample counts.

| Run | Runner | Wall seconds | CPU seconds |
| --- | --- | ---: | ---: |
| 1 | turbo-test | 91.07 | 414.24 |
| 2 | jest | 232.63 | 1430.48 |
| 3 | jest | 194.47 | 1306.79 |
| 4 | turbo-test | 146.67 | 552.36 |
| 5 | jest | 178.30 | 1115.67 |

First balanced ABBA means: turbo-test 118.87s wall / 483.30s CPU; Jest 213.55s wall /
1,368.63s CPU. That is 44.34% less elapsed time and 64.69% less CPU for turbo-test.
Both forward and reverse pairs favored turbo-test. Pooling all five, explicitly
unbalanced, gives 41.10% less wall and 62.37% less CPU.

These are loaded-host sanity results. Other Node tests, Next/VM activity and desktop
work were present; load and timings varied substantially. They do not establish an
isolated peak speedup or attribute an improvement to a particular change. The earlier
123.43-second Jest check was an untimed reference and is not mixed into these results.

Raw reports, exact per-file/status inventories, commands and host snapshots remain in
`/private/tmp/tt-five-repo-acceptance/jest-benchmark`. The portable
[receipt](evidence/review-2026-12-01/flux-apis-jest-five-runs.json) retains all five
measurements and artifact identities. The accepted source has a helper-only extraction
for the unchanged complexity limit after the frozen consumer binary was built; its
behavioral fixes match the benchmark artifact. No additional performance work is queued.
