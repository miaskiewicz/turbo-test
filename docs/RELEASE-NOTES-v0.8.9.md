# v0.8.9 release notes

Historical notes for 0.8.9. Validation and temporary pin descriptions below concern that
release's preparation, not the current branch. See [0.8.10 release notes](RELEASE-NOTES-v0.8.10.md).

turbo-test 0.8.9 bumps the DOM environment to turbo-dom 0.8.9 and adds Node-only
HTTPS clients, descriptor-backed filesystem streams, decorator-under-coverage fixes
and a Vitest unhandled-error opt-out. Validated against the four Flux DOM apps and the
flux-apis backend in that release's validation. Current release gates are documented in
[building](BUILDING.md#gates-and-ci); historical results do not replace them.

## turbo-dom 0.8.9 (DOM environment)

The turbo-dom crate family is bumped `=0.8.8` → `=0.8.9` (`turbo-dom`,
`turbo-dom-browser-env`, `turbo-dom-raster`, transitively `turbo-dom-layout`);
`turbo-dom-v8` stays `~158.0.0` and `scripts/check-single-v8.sh` stays green. The
0.8.9 DOM environment adds drag-op ownership and a branded `DragEvent`,
target-derived mouse offset/layer coordinates, trusted text-control editing with
canonical keyboard caret/selection defaults, sequential keyboard focus navigation,
and a layout shape-cache storing `Arc<[ShapedGlyph]>` to avoid per-hit clones. The
final 0.8.9 family also adds keyboard delete-content editing, a typing/insert caret
restore that no longer fires a spurious `select` event, element property-source
tagging, host listener introspection, and npm packaging/perf fixes
(turbo-dom miaskiewicz/turbo-dom#568, #601–#612).

During 0.8.9 preparation, that branch resolved the family through a
`[patch.crates-io]` pinned to the local RC worktree, pending registry migration.
Its recorded validation used the four Flux DOM apps
(payroll-app, standalone-chat-app, website-global, ui-design-components) and the
flux-apis backend jest suite with no test or perf regression.

## Streams and ZIP pipelines

Readable async-iterator cleanup avoids a second destroy. Zlib computes native bytes
and delivers output/callbacks asynchronously; destruction suppresses later output
while preserving write/end callback errors. Regressions cover invalid compressed
input, cancellation and repeated cleanup, including Jest/Vitest and Node/DOM controls.
Filesystem streams now use real descriptors with at most 64 KiB per I/O turn.
They support default read/write, append, inclusive read ranges, supplied descriptors,
encoding and close/error lifecycle. An explicit `end: Infinity` reads through EOF,
matching Node, while invalid finite ranges still throw. Unknown options fail explicitly. The existing
Unix descriptor backend is required; this is not Windows filesystem-stream acceptance.

Track [#474](https://github.com/miaskiewicz/turbo-test/issues/474).

## Decorators under coverage

Coverage keeps TypeScript decorator metadata and native dependency module identity.
Worker and one-shot transforms retain original source maps; namespace rewrites map
back to original UTF-16 offsets. Regressions check untouched branches and methods,
not just successful DI construction. Inline class/member and spaced parameter
decorators are detected from syntax; at-signs in comments or strings do not enable
metadata transforms. Ordinary transforms do not enable coverage maps.
Native ESM decorator coverage uses the exact compiled script's layout, with no
CommonJS wrapper offset. Coverage records are keyed by V8 script identity; loader
namespace/mock edits and injected globals map back through their UTF-16 offsets.
Both compiler paths keep untaken branches and unused methods at zero, including
warm/cold cache orders. This resolves [#479](https://github.com/miaskiewicz/turbo-test/issues/479).

Track [#475](https://github.com/miaskiewicz/turbo-test/issues/475).

## Query cancellation

A dropped query promise can reject when cancelled. Node reports this too. Catch or
observe the promise before cancellation, then assert the expected cancellation type
and properties. Do not blanket-catch unexpected errors or suppress errors by name.
The runner retains genuine unhandled-rejection failures across Jest and Vitest.
For Vitest suites that intentionally allow run-level errors, use
`test: { dangerouslyIgnoreUnhandledErrors: true }` or
`--dangerouslyIgnoreUnhandledErrors`. Diagnostics remain visible. Explicit
`--dangerouslyIgnoreUnhandledErrors=false` or
`--no-dangerouslyIgnoreUnhandledErrors` overrides config. The default exit is 1,
as verified against Vitest 3.2.4; this does not suppress failed assertions, hooks,
module loads, coverage gates or Jest task failures. See [#478](https://github.com/miaskiewicz/turbo-test/issues/478).

Track [#476](https://github.com/miaskiewicz/turbo-test/issues/476).

## HTTPS clients

[Node-only HTTPS](NODE-HTTPS.md) supports local TLS-backed download pipelines using
`node:https.request` and `get`. Tests use a local Node TLS server and a test CA,
including the real public Mongo download class with a small synthetic archive and
MD5 file. This is not a full Mongo installation or a live-network acceptance test.
Track [#477](https://github.com/miaskiewicz/turbo-test/issues/477).
