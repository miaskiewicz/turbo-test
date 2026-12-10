# Trial build-source correction

The first trial driver shared one Cargo target across different worktrees. That was unsafe:
Cargo reused a primary-package artifact. Three differently labeled trial executables had
the identical SHA `4e519cde…`, and bytecode/stamp unit filters selected zero tests. Existing
semantic tests passing did not prove that the intended optimization was compiled.
All v1 trial source-attribution receipts are excluded from acceptance and timing decisions.
Every raw run, failed wrapper, binary and source draft remains retained. No experiment was
merged or timed as an application performance claim.

[The source-build check](build-source-guard.json) runs the actual `build.rs` hashing algorithm
against each worktree and compares that tag with the cache directory emitted by the executed
binary. The plain62e5 control matches. The first Jest-state binary matches its source too,
but the purported LRU/config binaries emit that same Jest tag instead of their own tags.
The ordinary release's separate `3a96f514…` binary and [five-consumer proof](correctness-dom62e5-final.json)
remain valid; the control was not replaced.

The corrected private driver assigns one target to each source worktree. Dependency-cache
seeds have the primary package explicitly cleaned in both debug and release profiles before
reuse. An initial debug-only clean left a stale seeded release; the new source probe caught
it before that release reached consumer checks. That failed probe is retained too.
Native filters must select actual tests. Every newly frozen candidate must pass the expected
source build tag and exact compiled Jest/Buffer helper-source probes before any app check.
All five functional gates are being rerun with those guards; no trial acceptance is claimed here.

The reusable profiler received the matching default fix: `<source>/target`, a persistent
atomic source-owner claim, rejection of foreign/populated-unowned targets, and Cargo's working
directory set to the prepared source so its copied configuration is used. Its full
[42-check statement/branch receipt](../perf-tooling-0810/README.md) is 100%, with no exclusions
or lower floor. The old 39-check receipt is retained at its original source hashes.

Incidental correctness runs of the identical v1 bytes also show large variation: UI wall
108.19–143.33s and API77.01–130.66s. These were not balanced A/A blocks; cache/history and host
activity were uncontrolled for timing purposes. They demonstrate that large swings can occur
without a code change, not how much of the earlier0.8.9 comparison was noise. Proper balanced
experimental blocks and any necessary same-binary control follow verified functional gates.
