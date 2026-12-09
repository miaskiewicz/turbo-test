# Fresh 62e5 correctness and website input refresh

All five complete suites pass: **92,050 passed, zero failed, six existing skips**. See
[the compact receipt](correctness-dom62e5-final.json). Build and one-V8 checks pass with
unchanged V8 158 SDK hashes. No speed claim follows from these correctness invocations.

DOM now pins `62e5ae8171ee1f5ce785bd2d2e4b61ff50947ef3`. Its two reviewed work reductions
avoid default key-order copies and reuse a captured-native namespace within one cascade.
The ordinary runner binary is `3a96f5142dccc19b70763fdbbd41c8b3e36716579db24207ec8e727f4564a804`.
The earlier [80-run version comparison](sanity-811f-final.md) still measures DOM811f;
it is never relabeled as this new graph.

## Why website has a new source fingerprint

The fresh run passed payroll and UI, then stopped before launching website because its
tracked input fingerprint differed from the frozen study. Live website asset/seed bytes
had changed while Git HEAD stayed `5b43f00f095e2f9f4cbcbe252035a8c20f9d1c15`.
The first stopped attempt and complete earlier reports remain retained. No consumer source
was reverted, edited or excluded to make this check pass.

A separate persistent snapshot freezes all 2,715 current tracked and nonignored untracked
file bytes. Every copied file matches the live source at capture; the original unchanged
node_modules install is linked into that snapshot. Its own local Git index freezes the
copied input list, so later live edits cannot change the measured workload. The raw
`website-source-refresh.json` records every file hash, source/snapshot commit and location.

Published0.8.9 first passed all 2,007 cases plus five existing skips on this snapshot, with
the complete old per-file case/status vector unchanged. Only then did ordinary62e5 run
and match it. Chat785 and API42,311 then passed unchanged frozen source/case checks.
Fresh proof retains payroll39,396 plus one existing skip and UI7,551 from the same62e5 build.

The private driver now accepts an explicit reviewed frozen-reference path. A declared
source-refresh preflight binds the new snapshot hash to the old complete expected cases;
normal timing still requires a fully green frozen reference. Twelve driver guard tests
pass, including rejection of source drift before native launch and rejection of an ungreen
selected reference. Old references and old harness source remain unchanged. The retained
old driver SHA matches the original timing metadata exactly.

## Independent trials

All five local draft branches have behavior fixtures. The new Jest/Vitest/Buffer fixtures
pass real Jest30.5.2, Vitest5.1.2 and Node, and the unchanged ordinary811f control.
The first Vitest reference attempt lacked `globals:true`; its zero-test failure is retained,
then the unchanged fixture passes with the intended globals enabled. Five pure source-bound
bytecode/generation tests pass. Rust complexity passes in all five drafts, and full JS
complexity passes in the two JS drafts. These are not full native trial gates or app wins.

Each independent draft will use this new ordinary release pin on both experimental A/B
sides. Full native trial checks and all five consumer suites precede experimental app timing.
Require 100% changed-production-branch coverage only for experiments selected to merge,
before review/fix rounds and merge. All old controls, source drafts and unfavorable samples
stay retained. No PR, tag or publication is made here.
