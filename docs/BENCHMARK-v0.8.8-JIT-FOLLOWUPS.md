# Background JIT follow-up screens

Frozen control: TurboTest `02038f8`, turbo-dom `9e34ed08`. macOS ARM64, four workers, same compiler/SDK and source inventory. These short screens are not general speed guarantees.

Each candidate ran one cold correctness warmup and four warm ABBA measurements; warmups excluded. A common control warmup preceded the first screen. Actual native executable wrapped identically by `/usr/bin/time -lp`; wall includes launcher and wrapper, CPU includes child processes, RSS is macOS reported native-command peak. Full UI inventory: 7,526 passed in every run.

| Candidate | Wall | Child CPU | Native peak RSS | Status |
|---|---:|---:|---:|---|
| Young-generation initial floor 32→64 MB (ceiling 128 unchanged) | -5.14% | -4.85% | +27.74% | Rejected for default: memory exceeded prespecified 25% limit |
| Regular cumulative TurboFan inline budget 920→460 | -8.01% | -8.15% | +1.79% | Accepted after payroll guard; short-screen qualification applies |

Both pair orders improved wall/CPU in these screens, but controls drifted (inline screen 26.61→28.13 seconds); do not present the mean as a proven stable gain. Inline cold warmup 120.28 seconds, versus GC cold warmup 78.11 seconds; distinct new caches and host activity make that an uncontrolled cold comparison. A read-only process check during inline warm measurements found Chrome background activity, no competing compiler/test except this runner.

Raw rows, summaries, logs, binary hashes and exact patches: `/private/tmp/tt-release-bench/two-experiments/`. Only the regular inlining-budget change was accepted; heap candidates remain isolated. User requested a 48 MB midpoint follow-up; its average wall/CPU improvement did not survive both pair orders, so it remains unmerged.

## Midpoint and payroll acceptance

The 48 MB midpoint averaged -3.20% wall/-3.07% CPU/+10.57% RSS. Pair orders were -6.99%/+1.01% wall and -6.51%/+0.70% CPU: fails the prespecified both-orders consistency check. It is not a release default.

Inline 460 payroll averaged 63.790 seconds versus 64.977 control (-1.83% wall), 309.879 versus 305.857 child CPU seconds (+1.31%), and -2.95% RSS. Both candidate runs and both controls passed 38,466 tests with 1 skip; identical inventory. Payroll pairs moved in opposite directions (+0.52%/-4.08% wall, +7.26%/-4.02% CPU), so call payroll approximately flat, not a proven improvement. It met the prespecified mean 2% regression guard. Keep only the inline budget change; no heap or combined flags.

Before the midpoint/payroll block, host preflight showed Docker/VM and Node background activity; the coordinated TurboTest/TurboDOM build lanes were held. This is a bounded local screen with contention and drift qualifications, not an isolated universal speed claim.

Machine-readable rows, summaries, exact candidate patches and binary hashes are preserved in [evidence/jit-followups](./evidence/jit-followups/). Warmups are labeled and excluded from summaries. Heap patches are rejected experiments, not merged implementation.

Validation: flag regression RED/GREEN; background-JIT snapshot round trip, Fast API semantics,
and isolate/weak-handle teardown controls passed. Strict Clippy, formatting and changed Rust
complexity checks passed. The isolated candidate checkout passed all 95 Node regressions.
The main checkout's broad Node run was invalidated by nested worktree fixture discovery:
its absolute `names.test.ts` filter also selected four copies in `.worktrees/` (15 tests
instead of 3). Those old worktrees were retained; the isolated rerun avoids that layout.
