# Historical 0.8.10 performance study

This completed study is source-bound. It is not a plan for new work or a speed
claim for the 0.8.11 candidate. Only direct Jest mock-state construction and the
bounded TS leaf-config cache were selected. Bytecode reuse, source-LRU and buffer
copy trials were not selected.

## Results and decisions

| Evidence | Scope |
| --- | --- |
| [Selected combination](combined-06-jest-tsconfig-62e5.md) | UI DOM and Flux Node/Jest cold/warm blocks on frozen 62e5 controls. |
| [Review and changed coverage](selected-13-review.md) | Accepted changes, behavior guards and the bounded review round. |
| [Registry prepublish receipt](prepublish-local.json), [final changed branches](registry-final-changed-branches.json) | Exact later registry graph/checks; not proof of remote CI or publication. |
| [Five consumer correctness](selected13-registry-consumers.json) | Frozen inventories and recorded source; later changes do not relabel these runs. |
| [Original version comparison](sanity-811f-final.md) | Complete 80-run result on the older 811f graph, kept separate from 62e5. |
| [UI stock comparison](stock-ui-warm-62e5.md) | Near-neutral variable warm-only control block. |

## Independent trials

| Trial | Decision/evidence |
| --- | --- |
| Bytecode memo | [Rejected](experimental-01-bytecode-memo-62e5.md). |
| Jest mock-state construction | [Measured trial](experimental-02-jest-state-62e5.md); selected with TS cache. |
| Leaf TS config cache | [Measured trial](experimental-03-tsconfig-leaf-62e5.md); selected with Jest state. |
| Buffer copy | [Unselected trial](experimental-04-buffer-copy-62e5.md). |
| Source LRU | [Unselected trial](experimental-05-source-lru-62e5.md). |

Retained diagnostics include [five app profiles](five-a2e-diagnostic.md),
[native controls](five-a2e-native-controls.md), [build-source guards](build-source-guard.md),
[frame reviews](frame-reviews.md) and [timing guards](timing-guards.md). Rejected and
unfavorable measurements stay in the underlying JSON/log receipts. An old partial
checkpoint remains in `sanity-811f-partial.json`; the completed report supersedes
its progress narrative.

## Input refresh and proposal provenance

The 62e5 website input refresh followed changed asset/seed bytes without a Git HEAD
change. A separate 2,715-file snapshot passed the old complete case vector under
published 0.8.9 before the new control ran. The source/case binding remains in
[the 62e5 correctness receipt](correctness-dom62e5-final.json); the raw
`website-source-refresh.json` stays with the persistent work below. This refresh
must not relabel the older 811f timings.

The original five source-backed micro proposals remain in
[their JSON receipt](astra-five-proposals.json), tied to the provisional a2e
binary. Those micros were proposals, not accepted application gains. The completed
trial/decision reports above supersede the old planning instructions. Registry
prepublish checks remain in [their phase-labelled JSON](prepublish-local.json).

## Method and raw evidence

Cold and warm blocks used separate exact ABBABAAB orderings, with independent
cache/TMPDIR policy and complete per-file correctness checks. Diagnostic builds
never entered timing. Source/binary/SDK identities and all unfavorable samples
remain attached to their own receipts. Do not mix the 811f/a2e/62e5/registry phases.

Raw task files and drivers are under
`/Users/grzegorz/github-flux/turbo-test/.local-work/app-perf-0810`; retained consumer
profiles are under `/Users/grzegorz/.local/share/turbo-test/app-perf-0810`.
For new work use [the current profiling workflow](../../PERFORMANCE-PROFILING.md)
and [tooling receipt](../perf-tooling-0810/README.md), not this historical study.
