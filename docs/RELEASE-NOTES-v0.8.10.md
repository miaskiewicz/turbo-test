# v0.8.10 release notes

Version 0.8.10 expands Node/Jest and Vitest compatibility, adds targeted byte fast paths,
and reduces Jest mock-state construction and repeated leaf TS config parsing work.
It uses published DOM-family 0.8.10 registry crates, verified by archive/API checksums
and producer VCS revision `934b67ef`, with the unchanged verified V8 158 SDK.
Git patches and generated DOM overrides are excluded from the release graph.

## Jest, Node and Vitest fixes

The release adds Unix-domain stream sockets and HTTP `socketPath`, supported crypto
algorithm discovery, `stream/consumers` and Console module entry points. JSON loading,
VM/native dynamic imports and Agent defaults/keepAlive have paired regressions. Jest
global setup/teardown failures return a failing exit. Incomplete static mapper expressions
emit warnings; arbitrary computed configuration is not executed.

The Vitest 5.1.2 work addresses the original 26 audit families, including asynchronous
assertion ownership, hard polling deadlines, mock class/graph behavior, fixture lifetimes,
around hooks, global setup and provided context. Benchmarks use embedded Tinybench 6.2.3. The identical pinned module ships in the Rust
crate, and its bytes are part of build-cache identity.
Task-bound local expect state and fixture-scan caching have separate regressions.
These are bounded contracts, not complete Jest, Vitest or Node compatibility. See
[Node/Jest scope](JEST-AND-NODE.md), [Vitest fix receipt](VITEST-5.1.2-FIXES.md) and
[benchmark/type guidance](CLI.md).

## Selected performance changes

Only direct Jest mock-state construction and the bounded positive leaf TS config cache
were selected from the five independent trials. Buffer copy, bytecode memoization and
source-LRU changes, including the triple combination, are excluded from this release.
The config cache retains metadata validation, inherited-config fallback and recent/changed
input handling. The Jest path keeps its framework-specific state contract.

The [exact selected combination](evidence/perf-0810-study/combined-06-jest-tsconfig-62e5.md)
completed 32 measured runs plus four full warmups on frozen 62e5 binaries. Median wall
change versus stock 0.8.10 was +0.97% UI DOM cold, -8.79% UI DOM warm, -5.38% Flux Node/Jest
cold and -9.08% Flux warm. Every run passed its exact current case vector. All samples,
means, pair variation and source/SDK identities are retained; these local point estimates
are not fixed gains for other hosts, workloads or a later producer pin.

The earlier published-0.8.9 comparison and diagnostic profiles retain their original
811f/a2e source labels. They do not measure the integrated registry graph. No
experimental result is substituted for final registry-graph validation.

## Validation evidence and release requirements

The earlier selected-change receipt has [20/20 Rust and 2/2 JavaScript changed branch outcomes](evidence/perf-0810-study/selected-13-changed-branches.json),
one adversarial review/fix round and 865 targeted native checks. The later
[registry-source receipt](evidence/perf-0810-study/registry-final-changed-branches.json)
covers 20/20 Rust and 4/4 JavaScript changed branch outcomes, with 886 passing targeted
native checks and no branch exclusions. It records exact source hashes and retains an
LLVM data-mismatch warning. Strict all-targets Clippy and Rust/JS complexity checks pass
for that measured source. These scoped checks do not establish whole-project Linux
coverage or every platform's acceptance.

The preceding ordinary 62e5 control passed all five consumer suites: 92,050 passed,
zero failed and six existing skips. Both experimental combination binaries separately
passed full UI DOM and Flux Node/Jest correctness. These receipts do not assert that a
final registry graph has passed all five suites. The earlier Vitest
receipt's legacy DOM decoder failure remains visible at its own producer revision.
The migrated full Rust suite also exposed a FileReader decoding failure: its runner
fallback looked up the mutable global TextDecoder after DOM setup replaced the full
host decoder with a UTF-8-only constructor. A paired red regression reproduced this;
capturing the initial host decoder now passes the paired registry regression and all
19 matcher checks. The preceding full reviewed-graph run recorded 1,729 passes and that
one FileReader failure; this scoped fix is separate from whole-suite acceptance. Producer
window.TextDecoder legacy encodings remain deferred to
[turbo-dom #659, v0.9.0](https://github.com/miaskiewicz/turbo-dom/issues/659); this is not
a claim of full DOM codec support.

A clean exported-source npm run records 225 passing checks (173 primary and 52 bridge),
zero failures and two existing platform skips. The earlier run that discovered duplicate
saved fixtures is retained as invalid. Package and focused codec checks do not replace
whole-suite or CI gates.

Release verification must use the final registry graph, explicit verified V8 158 SDK
inputs and a source-specific target. Require consumer, whole-suite, normalized-package,
npm10/npm11 and four-platform checks on that graph.
Linux whole-project Rust coverage remains at the unchanged 99.75% floor; the selected
100% changed-branch result does not replace it. One-V8, lint, formatting and complexity
gates remain required. See [release procedure](../RELEASING.md) and
[building](BUILDING.md#gates-and-ci) for exact checks. Final PR checks and the tagged
workflow/registry assets provide release acceptance and publication evidence; these notes
do not replace those receipts.
