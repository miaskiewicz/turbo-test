# Version sanity — published 0.8.9 versus frozen 0.8.10

All ten requested cohorts are complete: 80 measured full-suite runs and ten full warmups.
Every run passed its frozen per-file source, case/status/count and report checks. No sample
was removed. This is a version comparison, not acceptance of an experimental branch.

A is published 0.8.9 (`50db8716…` binary SHA). B is ordinary 0.8.10 (`fdbedcb1…` binary SHA),
runtime-equivalent to release source `76ded63bfa1a4917d175366621fbc6365947b832`, with DOM
`811f2d01d0ccbc0ff5c7ef2119f4df9ae5b99f6f`. Neither short binary SHA is a Git commit.
Four workers and exact `A B B A B A A B` order apply to every cohort. Each warm cohort
has a separate full unmeasured A and B warmup. The [JSON receipt](sanity-811f-final.json)
retains all 80 wall/CPU/RSS samples, means, medians and durable raw-run paths.

Positive change below means B is slower or uses more CPU.

| Repository / cohort | Median A wall | Median B wall | B wall change | B CPU change |
| --- | ---: | ---: | ---: | ---: |
| payroll-app / cold | 90.815s | 94.240s | +3.77% | +3.31% |
| payroll-app / warm | 92.350s | 102.615s | +11.12% | +9.83% |
| ui-design-components / cold | 94.130s | 97.225s | +3.29% | +2.15% |
| ui-design-components / warm | 31.960s | 39.750s | +24.37% | +22.54% |
| website-global / cold | 5.395s | 5.040s | -6.58% | +2.42% |
| website-global / warm | 3.150s | 3.375s | +7.14% | +7.43% |
| standalone-chat-app / cold | 1.735s | 1.905s | +9.80% | +11.11% |
| standalone-chat-app / warm | 1.580s | 1.880s | +18.99% | +19.05% |
| flux-apis / cold | 109.760s | 128.230s | +16.83% | +11.16% |
| flux-apis / warm | 114.995s | 105.845s | -7.96% | +2.04% |

## Correctness and measurement limits

One complete sweep of the five workloads has 92,050 passes, zero failures and six
existing skips. Every measured invocation matches its repository’s
[validated inventory](README.md#workloads-and-correctness).
Runner-cold creates a new transform/bytecode cache and short duration-history TMPDIR for
every run. Installed dependencies stay fixed; the OS page cache is not flushed. This
does not measure npm installation or a fresh VM/filesystem cache.

The first cold A samples are unusually large: payroll 135.26s and UI 128.09s, against later
A values near 90–95s. Their cold means favor B while medians favor A. API also varies
strongly: its warm wall median favors B while CPU rises. All values remain in the receipt.
Warm B is slower in all four DOM repositories, including 15 of their 16 neighboring A/B
pairs. That repeated pattern deserves investigation; this single block does not identify
a causal function or rule out host scheduling, build provenance and measurement effects.

Own and upstream heavy builds/profiles were coordinated away from timing. The scheduled
coverage pause occurred after UI cold, without stopping a native run. Blocks resumed after
upstream drained and the observed OS scan finished. The host was still not idle: the
[pre-block interval snapshots](sanity-811f-host-checkpoints.json) include unrelated VM, Node,
Docker and MongoDB work. Immediately before resume, the two-second sample records VM
99.41%, Node 68.22% and MongoDB 29.24% on a one-core scale. These are checkpoint samples,
not continuous monitoring or proof those loads persisted through every run. Per-run host
load and lifetime-average process snapshots are retained; they cannot establish causal
attribution or exact concurrent CPU occupancy throughout each invocation.

## Follow-up and source boundaries

Existing profiles are B-only and tied to the earlier a2e source graph. They show hot paths,
not an A-to-B delta. The producer source audit found extra computed-style namespace work,
setup allocation and GC/style candidates; none is yet a measured explanation for this table.
The runner rAF change advances logical deadlines from zero to a frame interval. Its normal
DOM driver jumps the virtual clock; it does not sleep 16 ms for every frame. Changed callback
and polling sequences can still alter work. Node/Jest workloads do not use that DOM adapter.

Keep this control frozen. Implement and behavior-test all five independent proposals,
including complete five-consumer correctness, before experimental application timing.
Each trial compares against this unchanged ordinary B with the same cold/warm protocol.
Require 100% changed-production-branch coverage only for candidates selected to merge,
before their review/fix rounds and merge. New upstream runtime fixes get fresh provenance
and validation; they never relabel these completed measurements.
