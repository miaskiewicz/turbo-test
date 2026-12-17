# Legacy native addon bridge

Experimental opt-in support for selected NAN/V8 addons. The package and wrapper
run in a compatible Node child, not through an in-process C++ ABI shim. Calls add
process overhead; most backend suites and Node-API addons do not need this bridge.
This guide holds setup, object/reference, callback and lifecycle contracts together.

## Boundary and decisions

The existing Node-API host stays in-process. Legacy addons instead need a Node child
with the matching Node/V8 addon ABI; V8 handles never cross processes. Only selected
packages use that child. Missing libraries and selected load errors remain errors.
The child runs with the user's permissions: it isolates crashes, not security.
Unsupported values and operations fail rather than returning fabricated results.

## Package selection and portable transport (#470)

Enable `TURBO_LEGACY_ADDON_BRIDGE=1` and set `TURBO_LEGACY_ADDON_PACKAGES` to a
comma-separated list, such as `libxmljs2,@example/native`. A package root includes its exported
subpaths; selecting one subpath does not select sibling packages. Relative paths, absolute
paths, scope-only names and asset query variants are not package selectors. Existing mocks
win. A selected package load error is surfaced without retrying inside the runner.

CommonJS `require` and static/dynamic ESM imports keep their respective package export
conditions. ESM loading supports top-level await and live named export updates, including
Node-side timer mutations. It does not manufacture a default export for named-only ESM.

Unix uses separate inherited descriptors; Windows uses a fresh loopback TCP endpoint and
random startup token. Protocol frames never use addon stdout/stderr. Authentication, frames,
requests and startup have bounded sizes/deadlines; errors close and reap the worker. Worker
source is embedded in the binary, then written into a private temporary directory and removed
after child exit, avoiding Windows command-line limits.

The V8-independent production-transport harness is
`cargo test --manifest-path tests/legacy-addon-platform/Cargo.toml --locked -- --test-threads=1`.
The Windows workflow also builds the actual runner against the verified V8 SDK and exercises a
genuine NAN addon. Native Windows acceptance passed at `91a2098`: one-V8 release build, genuine NAN
oracle 7/7 and actual consumer 4/4. See the [revision-specific receipt](evidence/legacy-addon-expansion/README.md);
the later `f518ac1` follow-up also passed async Node/DOM 8/8 each, reuse 2/2
and portable Windows controls 13/13, alongside its own native build and NAN fixture.

## Internal bridge handles

The opt-in internal `globalThis.__ttLegacyAddonBridge` exposes `load(absolutePath)`,
`snapshot(remoteValue)`, `release(remoteValue)` and `cancel(remotePromise)`. Prefer
package selection for test suites. Live references retain identity; release is
explicit and worker disposal invalidates them.

## Objects and references

The bridge is opt-in. The shared `legacy_addon_values.cjs`,
`legacy_addon_reflection.cjs` and `legacy_addon_owners.cjs` factories are embedded in
both endpoints; the standalone binary must not load these files from a checkout.

### Copied arguments and snapshots

A whole argument list uses one graph envelope. Aliases and cycles inside that
list are preserved, including `fn(item, item)`. Ordinary objects, null prototypes,
sparse arrays, custom ordinary prototype chains, property attributes and binary
bytes are supported. Accessors are described without invoking their getters;
function values use the callback protocol. Class/native instances are not copied:
use references returned by the worker. Binary arguments are copied as Node Buffers.
Copies are not shared memory and do not promise retained identity across separate
calls. Deep snapshots copy the graph while retaining function/Promise/reference
hooks as explicitly supplied by the endpoint.

### Remote objects

Node-owned objects remain references. Enumeration, descriptors, ordinary
prototype inspection/mutation, extensibility, calls and construction use bounded
reflection requests. A shadow target mirrors non-configurable descriptors and
non-extensible state so JavaScript Proxy invariants are preserved. Constructibility
is metadata: arrows/async functions cannot masquerade as constructors or new targets.
Cross-realm subclass construction is explicitly unsupported.

Locked descriptors with object/function values require identity-preserving
references. Without owner-reference support, these operations fail **before**
mutating the worker. Custom local prototype assignment has the same requirement.
Known intrinsic prototypes/constructors and captured generic Array methods and
Function call/apply/bind methods are normalized to their receiving realm. Mutating
an intrinsic prototype is not a shared-global operation across processes.

### Local receivers

Ordinary local object/array receiver graphs are registered before arguments are
encoded. The worker receives synchronous owner-side reflection proxies. Thus
`fn.call(item, item)` preserves `this === item`, nested aliases and mutation of the
original receiver, including retained references. An ordinary custom prototype can
retain an own `constructor: Object` data property. Constructor accessors and other
constructor overrides remain unsupported; checking them never invokes their getters. Getter-created ordinary objects
are registered on return rather than silently copied. Native/class local receiver
graphs are rejected; native brands cannot be fabricated across V8 heaps.

Owner references require explicit release. Release must invalidate the worker's
cached proxy as well as remove the guest callback. Worker/session failure clears
all caches and permanently invalidates old proxies; callback IDs must never be
reused while stale wrappers survive. `clear({releaseCallbacks:false})` supports a
failure path that clears callback state locally without trying a failed RPC again.

### Limits and failure behavior

Copied graphs allow at most 256 objects, 10,000 fields/roots, depth 64 and 10,000
array length; binary data is limited to 700,000 bytes. Unique symbols have stable
owner IDs and a 4,096-symbol bound per side, with distinct identities for same-text
symbols. Global and well-known symbols retain their registry identities. Session
reset does not alias old unique symbols with fresh worker IDs.

Local owner references have a 4,096 bound, in addition to the worker's remote
reference and frame/request limits. Unsupported operations and invalid graph
records fail rather than flattening cycles, invoking getters during copy, dropping
property attributes, or changing identity silently.

### Validation

`node --test tests/legacy_addon_values.test.cjs tests/legacy_addon_reflection.test.cjs`
checks the pure wire and reflection contracts. Set `TT_LEGACY_REAL_ADDON` to an
installed libxmljs2 directory and `TT_LEGACY_NATIVE_FIXTURE` to the compiled NAN
fixture to include real native-object probes. Actual worker/guest transport and
isolated-runner checks remain separate integration gates; these helper tests alone
do not establish Windows, asynchronous transport or general native-addon parity.

## Callbacks, promises and lifetime

Node functions may call guest callbacks synchronously or later from the Node event
loop. Synchronous callback return values and thrown Errors return to the original
Node caller, including bounded nested calls back into the same selected module.
A callback can return a guest Promise without blocking Node: its fulfillment or
rejection is delivered later. Node Promise results are real guest Promises that
can be awaited. Native addon operations still execute in Node, so their timers and
I/O use real time even when the test enables fake timers.

The host never holds a Rust transport borrow across a guest callback. A dedicated
Node I/O worker owns the wire while the Node main thread handles nested requests
inside a synchronous callback wait. Request/callback depth is capped at 32;
reference maps are bounded at 4,096 and frames at 1 MiB. A stuck operation reaches
the transport deadline and disposes that worker. Error name, message, code and
stack are transported; guest Error objects are reconstructed in the receiving
runtime, using the native Error brand across realms. Non-Error thrown and rejected
values travel through the value codec instead of being wrapped in an Error.
Genuine foreign-realm and altered-prototype Promises returned through owner getters
retain Promise semantics; ordinary thenables are not reclassified by a prototype check.
Constructor callbacks are not supported.

`globalThis.__ttLegacyAddonBridge.cancel(promise)` rejects observation of a pending
remote Promise with `AbortError` / `ERR_BRIDGE_CANCELLED`. It does not generally
cancel the underlying native operation: side effects can continue until worker
teardown. Other pending Promises remain independent. Explicit `release(value)`
invalidates a retained reference. Releasing a pending remote Promise rejects its observer
with `ERR_BRIDGE_RELEASED` and stops polling for it; it does not cancel native side effects.
Callers should release listeners/callbacks they
no longer need. `__ttLegacyAddonReset()` rejects pending work and closes the worker.
An isolate's disposal also closes its worker. References from a failed or disposed
worker remain invalid when a fresh module is loaded.

With `--no-isolate`, cached module exports and the worker intentionally survive
between files. A resume hook restores the real poll service after framework timer
reset so previously retained callback and Promise references continue working.
The protocol does not serialize V8 handles or share objects across processes.

Selected ESM imports wait for the Node namespace before returning to the loader.
Export changes are reported to the synthetic module binding callback. Importing
an ESM module for the first time while Node is synchronously waiting on a guest
callback fails explicitly with `ERR_BRIDGE_REENTRANT_IMPORT`; the Node event loop
cannot finish that asynchronous import while the callback is blocked.

The raw worker protocol regressions are in
`tests/legacy_addon_async_worker.test.cjs`. The shared object/reflection contracts
are documented in [the object contract](#objects-and-references). Native fixture and actual runner
acceptance are separate from these Node-only protocol checks. The portable
`tests/legacy_addon_async_runner.cjs` accepts a local runner binary and Chai path;
`TT_ASYNC_ENV=jsdom` repeats in DOM mode, `TT_ASYNC_REUSE=1` exercises cross-file
reuse, and `TT_ASYNC_LIBXML=/absolute/path/to/libxmljs2` adds real SAX callback and
native reentry acceptance. These switches configure the acceptance driver, not the
public test runner.

## Unsupported operations

General NAN/V8 C++ ABI compatibility, arbitrary addons, constructor callbacks, copying arbitrary
native/class instances, cancellation of arbitrary native side effects, browser-only APIs, and
security isolation remain outside the bridge contract. Callback/EventEmitter use must fit the
bounded async and reference rules above; supported examples do not establish universal addon
compatibility. Further expansion needs Node-oracled behavior and lifetime/reentrancy tests.
