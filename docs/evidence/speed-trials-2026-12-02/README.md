# Two rejected speed trials — 2026-12-02

Frozen TurboTest `d1205fea` / TurboDOM `dfce660f`, matching V8 158 SDK,
Rust stable 1.99, release defaults and four workers. No dependency or V8 policy
changes. Each trial was independent; no combined candidate was tested or merged.

| Trial | Screen wall | Screen CPU | Decision |
| --- | ---: | ---: | --- |
| Skip source-cache eviction vector when under cap | +1.49% | +1.57% | Reject |
| Memoize bounded CJS literal export-name scans | -2.29% | -2.18% | Failed confirmation |

CJS reverse BAAB confirmation measured **+1.85% wall / +1.64% CPU**; paired wall
changes were -0.53% and +4.25%. The initial gain did not repeat. Both changes remain
in private experiment worktrees, outside the release. No payroll performance claim.

Three cold correctness warmups, then four ABBA measurements per trial and one
prespecified four-run reverse confirmation: 12 measured runs total. All 15 full
suite invocations passed the same 485 files / 7,526 tests with identical inventories.
Native units passed 810/812 tests; import parity passed 93 tests in each of 24
Node/DOM, isolated/shared and graph/module-loader configurations. Strict Clippy and
format checks passed. Fresh sealed runner hashes are in the receipt.

The saved profile suggested module loading and allocation costs; it did not prove
these particular helpers dominated. We required at least 2% wall or CPU gain,
favorable pairs in both orders, no more than 2% regression in the other metric,
and no more than 10% peak-RSS growth, then independent confirmation before merging.
No extra blocks were added to seek a favorable result.

Desktop/browser/VM activity was present and retained in the receipt. No measured
run triggered the foreign-compute or clock-discontinuity guard. Do not treat this
as an isolated causal measurement or a speed claim for the release.

[Machine-readable results and all run metrics](results.json). Raw logs, patches,
sealed binaries and the frozen harness remain at `/private/tmp/tt-speed-dec02`.
The original UI consumer package was restored. No experiment process remains.
