# v0.8.8 release notes

Historical notes for 0.8.8. The features and acceptance below retain their original scope;
they do not prove later source, producer pins or publication status. See [0.8.10 release notes](RELEASE-NOTES-v0.8.10.md).

## Jest compatibility

This release expands mock, module, lifecycle and asynchronous-error compatibility while
retaining separate Vitest semantics. CommonJS mocks and native ESM mocks use separate
registries. `jest.unstable_mockModule()` supports asynchronous factories and native module
namespaces. Teardown hooks keep Jest order and continue after failures. Fake user jobs
remain separate from real engine I/O. Unhandled rejections fail the run using each
framework's reporting contract. See [the compatibility guide](JEST-AND-NODE.md).

Jest discovery also honors selected-config `testRegex`, `testMatch`, `rootDir`,
`roots` and `testPathIgnorePatterns`. String escapes are decoded; invalid patterns
fail before setup. This prevents a forced e2e config from collecting unit tests.

An explicit `--config` governs global hooks, setup phases, aliases, runtime flags and
dependency export conditions together. Global callbacks receive worker counts and
Jest-style test-path selection methods. Setup and teardown can dynamically import ESM
helpers with top-level await and `import.meta.url`, sharing one module cache. Import
errors fail the run. See [the configuration/e2e receipt](evidence/jest-config-selection-v0.8.8.md)
and [callback scope](JEST-AND-NODE.md).

Collected Node-API object finalizers now run on a safe host turn instead of inside GC.
Queued finalizer errors are handled before the file report closes, including after a
synchronous last test. Teardown still finalizes each record once and cancels queued
callbacks before its environment is freed.

## Affected-test selection

`--changed [ref]` selects tests through transitive imports, configured aliases and setup
inputs. Without a ref it includes staged, unstaged and untracked changes; refs use a merge
base. Deleted inputs and configuration changes trigger conservative selection. Jest global
setup/teardown scripts and their static imports participate; a failing teardown keeps the
run eligible for the next incremental run. Runtime imports from global teardown are
recorded too, preserving the earliest observed input when setup and teardown share a module.
`--since-last-run` needs no Git: it records dependencies of tests actually executed and
reruns new, failed or changed-input tests. Only runs using this flag update its history;
filters, shards and bail do not mark unexecuted tests current. When both flags are present,
last-run history takes precedence. Actual package manifests, symlink identities and tested
missing resolver candidates are recorded, including resolution-cache hits. Retargeted links,
changed package entry mappings and newly higher-priority modules therefore remain eligible.
Older incomplete records stay eligible until a complete test-file run writes the current
metadata schema. Dynamic dependencies and snapshots are recorded; arbitrary filesystem reads
still require imports or registered watch dependencies to participate.

Vite's installed plugin pipeline collects `this.addWatchFile()` dependencies. If collection
is unavailable or incomplete, selection falls back conservatively and warns rather than
silently trusting incomplete history. This selection helper can execute normal Vite plugin
hooks; test execution stays native. See [CLI details](../README.md#cli).

## Node, mock and document compatibility

Callback-form `crypto.generateKeyPair` and `crypto.pbkdf2` expose the same supported
algorithms and work limits. Successful callbacks run asynchronously through real jobs,
including under fake timers; `util.promisify(generateKeyPair)` returns both keys.
Computation still uses the synchronous native backend, rather than a Node worker pool.

Node readable/HTTP streams support async iteration, queued reads, cancellation and
error propagation. Object-mode `undefined` values are preserved. Complete HTTP
messages wait for readable `end` before `close`, avoiding false premature-close
errors for slow consumers.

Node hashes and HMAC also support MD5. `randomUUID()` now uses native OS entropy,
avoiding repeated IDs during large database-backed suites. Node Request copying
preserves POST bodies through SDK URL rewrites and undefined fetch init overrides.

Native PBKDF2 supports MD5, SHA-1 and SHA-256 in Node sync/callback APIs; WebCrypto supports SHA-1/SHA-256
raw-key import plus `deriveBits` (#471). This covers PostgreSQL SCRAM's SHA-256 path.
Nonempty outputs retain the 1 MiB output and 1,000,000 digest block-round bounds;
WebCrypto zero-bit output requires no native work. Key usage, extractability, byte
views and numeric/error controls follow the tested Node cases. `deriveKey` and other
derivation hashes remain unsupported. See [the crypto limits](JEST-AND-NODE.md).

- JSON task locations remain in the original source after mock prepasses, for JavaScript
  and TypeScript with either native transforms or esbuild. Temporary script names no longer
  change the actual entry module’s wrapper offset.

- Loopback HTTP `fetch`, large streamed bodies, `Response.arrayBuffer()` and JSON responses
  preserving explicit content type. General remote HTTP/HTTPS remains outside this transport.
- `spawnSync`/`execFileSync`/`execSync`, ignored stdio, asynchronous shell `exec` and its
  promisified form; the native backend environment is required for backend capabilities.
- Callable `Readable`, `Writable` and `Duplex` constructors support legacy `.call` /
  `.apply` subclasses (including Mongoose QueryCursor), calls without `new`, and modern
  `class extends` while retaining prototype and constructor identity.
- P-256 EC curve aliases, special-URL empty-host validation, numeric IPv4 normalization and
  common hierarchical database URLs through legacy `url.parse`.
- Worker-local `process.chdir`, recursive `fs.cpSync` including symlinks, `fs.globSync` and
  OS-backed `fs.watch` with nonblocking event draining. Copies reject source aliases and
  create missing destination parents. Hidden glob subtrees are pruned before callbacks and
  descent unless explicitly matched; watcher option shapes are checked before opening and
  abort listeners are released on close. Advanced options remain limited: see
  [compatibility boundaries](../README.md#compatibility-notes).
- Explicit `.cjs`/`.cts` Vitest entries retain `require` and CommonJS wrapper bindings even
  without local `node_modules` or esbuild; native ES-module top-level await remains supported.
- Top-level await in dynamic imports, correct test-relative imports in hoisted async mock
  factories, and mocked namespace exports retaining Vitest's object shape.
- Node VM contexts in mixed Node/DOM suites, including cross-context Promise intrinsic
  operations with separate globals, plus native `document.open/write/writeln/close`
  for created HTML and iframe documents. Upstream stream restrictions still apply, including
  unsupported script/template/custom-element cases.

## V8 and DOM integration

The release resolves published turbo-dom/layout/browser-env/raster 0.8.8,
turbo-dom-tiny-skia 0.11.4 and turbo-dom-v8 158.0.0. Temporary Git/path patches
are removed. All six locked registry checksums match the verified producer receipt,
and the single-V8 guard passes. Synthetic CommonJS evaluation follows V8 15.8's
Promise contract; DOM Fast API paths remain integrated.

This source migration is separate from final runner acceptance. Current local
checks reuse the verified matching SDK; clean package/platform CI remains required.
Older receipts on `9e34ed08`, `dfce660f` or `402e2eb4` retain their actual graph;
they do not establish registry-graph acceptance or a universal Fast API speedup.
See [building](BUILDING.md).

## Experimental opt-in DOM painting

`@miaskiewicz/turbo-test/raster` exposes `captureDOM(document, { css, viewport })` returning
PNG bytes. Standard builds include support: enable it with
`TURBO_DOM_RASTER=1 npx turbo-test`. Without that flag, normal runs do no capture, layout,
decoding or painting. Importing the helper is inert. Custom minimal Cargo builds can omit
the dependency with `--no-default-features`. Local macOS ARM64 measurements show about
4.22 MiB extra binary size (about 1.93 MiB gzip); other platforms may differ.

This first milestone freezes a restricted static light-DOM fixture synchronously, then paints
on the same worker in a microtask. It uses explicit CSS, bundled fonts and scale 1; imported
CSS is still stubbed. Popover elements (open or closed) and `:popover-open` CSS are
rejected along with other unsupported live state/resources. It does not provide a
browser screenshot, general CSS fidelity or automatic image-golden matching. The native paint
entry enforces the same static markup/resource and node/depth limits when called directly. See
[the capture contract](DOM-RASTER.md) and [before/click/after React evidence](evidence/dom-raster/README.md).

## Experimental legacy native-addon compatibility

The release includes an optional bridge for legacy NAN addons. A separate Node
process supplies the Node/V8 addon environment, avoiding unsafe V8 C++ symbol shims. Calls
across that process boundary add overhead and can slow tests that use the bridge heavily.
The bridge is off by default, and most backend tests and Node-API addons do not need it.

Opt in with
`TURBO_LEGACY_ADDON_BRIDGE=1 TURBO_LEGACY_ADDON_PACKAGES=libxmljs2` (or a comma-separated list
of package selectors). A root selector includes exported subpaths. CommonJS `require` and static
or dynamic ESM imports use their respective export conditions; live named ESM values update
after calls and Node timers. Existing mocks win, private exports remain inaccessible, and
selected load failures do not fall back to runner execution. A synchronous Node callback cannot
start a reentrant ESM import; that operation reports `ERR_BRIDGE_REENTRANT_IMPORT`.

Unix uses dedicated descriptors and Windows uses an authenticated loopback connection, never
addon stdout for protocol messages. Native Windows release-build and genuine NAN consumer acceptance passed; the receipt
records the exact tested source and separate latest-source follow-up.
The embedded worker uses a short private source-file path, avoiding Windows command-line size
limits. Workers are reaped before their source files are removed.

The selected package runs in Node, so it needs a compatible
Node executable and addon binary. The implemented async surface covers synchronous callback
return/throw, later callbacks, Node Promise results, guest Promise callback returns, and
bounded reentry into selected Node functions. Native Error details are reconstructed in the
receiving realm; other thrown/rejected values use the value codec. Node timers remain real
when the test enables fake timers. `cancel(promise)` rejects that observer without claiming
to cancel native work or its side effects. Worker failure/disposal invalidates references;
`--no-isolate` retains the worker and resumes pending delivery after per-file timer reset.
Ordinary receiver prototypes may explicitly retain the Object constructor; constructor getters
are not invoked and native/class local receivers remain outside the supported surface.
Constructor callbacks and first-time ESM imports inside synchronous callbacks remain explicit
limits. See
[async/lifetime details](LEGACY-ADDON-ASYNC.md) and [object scope](LEGACY-ADDON-OBJECTS.md).

An unchanged CFDI certifier suite passed 19/19 against an isolated local consumer checkout with
the bridge enabled; without it, 6 passed and 13 failed on the legacy addon boundary. See
[the project checklist](LEGACY-ADDON-BRIDGE.md) for the verified scope and remaining work.

## Background compilation with spare cores

These historical measurements retain the recorded `9e34ed08` graph. They have not been
rerun for the `402e2eb4` candidate and are not performance claims for that new graph.

Runs on hosts with at least 8 logical CPUs and at most half as many test workers can compile
optimized JavaScript in the background. GC stays on the test worker. A full four-worker UI
ABBA comparison measured 11.96% less elapsed time (27.26s to 24.00s) with 15.51% more CPU time;
all 7,526 tests passed with matching inventories. Full-core worker pools and small hosts keep
the previous policy. This trades spare CPU capacity for latency and does not promise a gain
on every suite. `TURBO_BACKGROUND_JIT=0` disables it on shared hosts; `=1` forces it.

The four-worker payroll block measured 6.92% less elapsed time (68.68s to 63.92s), with 17.17%
more CPU time and 38,466 passes/one expected skip throughout. Normal desktop activity and a brief
profile parse from another lane qualify the short payroll timing block.

### Lower CPU cost with bounded compilation

Background compilation now limits Maglev and TurboFan concurrency to one thread each and the
concurrent recompilation queue to two jobs. A second four-run UI ABBA comparison against the
initial faster background-JIT build used 3.63% less CPU time and finished 2.58% sooner. Both pair
orders favored the candidate. Payroll elapsed time was unchanged; its small mean CPU reduction
was not consistent across pair orders and is treated as flat. All test inventories matched.
These results are separate comparisons; their percentages should not be added to the initial
speedup. The existing spare-core policy, opt-out, foreground GC and heap settings remain.

Background JIT also uses a regular cumulative TurboFan inline budget of 460 (small-function
inlining unchanged). The bounded UI screen improved wall/CPU; payroll was approximately flat
with opposite pair directions. See [follow-up evidence](BENCHMARK-v0.8.8-JIT-FOLLOWUPS.md).
The 32 MB initial young-generation floor remains unchanged; neither tested larger floor was accepted.

## Adversarial review regressions

Changed-test selection now treats quoted-prefix computed imports conservatively and includes
forced custom config files plus static transitive config imports in global change checks.
Glob exclusions prune matching directories; synchronous copy filters reject actual Promises
before destination mutation while retaining Node's ordinary truthy/falsy return semantics.
The restricted raster path refuses live DOM structures that HTML reparsing would repair,
rather than silently changing the image. Regression cases accompany these fixes.

The later Jest review adds cached native-ESM reset/isolation controls and keeps unused
dependency mock factories inert when a real module is already linked. Jest assertion
counts include teardown assertions; Vitest keeps its own counting boundary. Promisify
now tolerates callback `call` properties and replacement of public `Reflect.apply`.

## Final backend unit check

The published dependency graph at runner `0144653` (after the watch pacing fix)
passed all **39,090** flux-apis unit tests in **1,659** files, with no failures or skips.
The file set exactly matches Jest selection. This was a local four-worker correctness
run, not a benchmark. App `.env` was not loaded; MongoDB used the cached 8.2.6 test binary.
The earlier `f7e0a6f` run also passed. See the [latest receipt](evidence/flux-unit-registry-v0.8.8.json).
Four previously failing e2e files also passed all 223 tests. Full e2e acceptance was
deferred by the user; a parallel transaction-context failure is tracked in
[#472](https://github.com/miaskiewicz/turbo-test/issues/472). Both isolated transaction
controls passed 3/3, so its root cause remains unconfirmed.

## Release CI follow-ups

Filesystem watchers now pace timer turns against OS time in Node and DOM modes.
A host-filesystem timestamp regression failed on the old binary (a 150 ms deadline
advanced in about 1 ms), passed in real Node, and passes after the fix in Jest/Vitest
and Node/DOM combinations. Closed watchers leave ordinary accelerated timers unchanged.
The CPU-usage test retains its 20,000-microsecond assertion but performs a bounded CPU
workload instead of assuming wall-clock spinning consumes CPU on a busy CI host.

Linux x64 release builds compile the same pinned V8 158 source against Ubuntu 22.04
headers with explicit Clang/libclang setup. The original published x64 SDK's newer
C23 libc references are avoided without aliases or a higher GLIBC floor. Existing
DOM crates and release assets stay unchanged; no additional turbo-dom publication
is required. Source identity, actual build/test execution and the final ELF guard
remain mandatory.

Verified SDK paths are now kept in the native linker search after Rust cache restore.
The setup checks archive and binding hashes, preserves coverage compiler flags, and
uses fresh cache keys. npm fetch retries also tolerate brief registry disconnects.
The source-build setup prepares and checks the pinned generated crate before compiling
V8, so the final native-source check has its required archive and generated files.

The HTTP transport delivers pending write acknowledgements before peer EOF removes
the socket. This fixes a real-Node client closing after it received the response body
while the server still finalizes its Writable. Real-socket regressions cover both that
race and incoming-message progress during writes. Production bridge startup tests now
use the same 10-second budget as the app; short timeout/cleanup controls stay unchanged.

Linux x64 CI keeps only the hash-verified SDK archive, binding and provenance after
its source build, then reclaims that job's disposable source/build trees. Linux test
binaries retain full debug information with compressed debug sections. Unused hosted
SDKs are removed before the build; the complete tests and GLIBC 2.35 guard stay enabled.

Async-addon test teardown now closes its owned protocol streams and waits for child
closure, so a late callback reply cannot write into a worker the test already killed.
Live protocol errors still fail tests. Platform build jobs have an explicit 120-minute
limit; coverage remains at 120 minutes and its existing floor stays unchanged.

CI now reuses a manifest-keyed, hash-verified Linux baseline SDK before attempting a
cold source build. Runner builds, tests, coverage and ABI/package checks stay mandatory.
Three independent SDK builds reproduced the exact archive, binding and GN args. The
build-local bindgen executable digest varies with embedded temporary paths; all other
toolchain receipt fields remain checked and the unmodified receipt is retained.
Release PRs include macOS directly so a second full workflow is not needed.
