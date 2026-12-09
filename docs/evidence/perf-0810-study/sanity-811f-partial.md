# Partial version sanity — frozen 811f runtime

Three of ten requested cohorts are complete: 24 of 80 measured full-suite runs, plus
the two full unmeasured payroll warmups. Every completed run matches its frozen source,
per-file cases/statuses/counts. This is not a final five-repository or experiment verdict.
The [JSON receipt](sanity-811f-partial.json) retains all 24 wall/CPU/RSS samples and raw paths.

A is verified published 0.8.9 (`50db8716…`). B is plain 0.8.10 (`fdbedcb1…`), runtime-equivalent
to release commit `76ded63bfa1a4917d175366621fbc6365947b832`, with reviewed DOM `811f2d01`.
Four workers; exact ABBABAAB order per cohort. Positive deltas below mean B is slower.

| Workload / cohort | Median A wall | Median B wall | B wall change | B CPU change |
| --- | ---: | ---: | ---: | ---: |
| payroll-app / runner-cold | 90.81s | 94.24s | +3.77% | +3.31% |
| payroll-app / warm | 92.35s | 102.62s | +11.12% | +9.83% |
| ui-design-components / runner-cold | 94.13s | 97.22s | +3.29% | +2.15% |

Payroll has 39,396 passes + 1 existing skip per run; UI has 7,551 passes with no skips.
All completed blocks are valid. No result or unfavorable sample was removed.

## Noise and cache limits

The first cold A samples are 135.26s (payroll) and 128.09s (UI); later A values are near 90–95s.
Cold means favor B while cold medians favor A: payroll means 101.73s vs 96.78s; UI means
101.79s vs 98.87s. That sign change makes a firm cold regression claim premature. The
reported median metric is unchanged; the means expose variation, not a replacement winner.
Payroll warm mean and median both favor A, but this remains one balanced block.

Runner-cold means a fresh transform/bytecode cache and duration-history TMPDIR for every
run. Sixteen cold cache/TMP pairs are distinct and populated with the expected per-build
cache directories. Published0.8.9 and current source both honor TURBO_CACHE_DIR for code
caches. Installed dependencies stay fixed; the OS page cache was not flushed. This does
not measure npm installation or a fresh VM/filesystem cache. Desktop load is retained
in per-run metadata; heavy local jobs were coordinated off the measured blocks.

## Planned pause and remaining work

Timing paused only after all eight UI cold runs completed. No native run was stopped.
The driver exits on its intentional STOP before UI warmup; this is a scheduling hold,
not a failed correctness block. Upstream is validating coverage tests/comments only,
with no runtime change. Keep completed blocks unchanged; resume UI warm, then the
remaining three repositories cold and warm after upstream releases the CPU window.

The five proposed experiments still follow the version comparison. Test all five
branches first, then time them against unchanged B. Require 100% changed-production-branch
coverage only for candidates selected to merge, before review/fix and merge.
