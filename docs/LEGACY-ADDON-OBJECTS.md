# Legacy bridge object/reference contract

The bridge is opt-in. The shared `legacy_addon_values.cjs`,
`legacy_addon_reflection.cjs` and `legacy_addon_owners.cjs` factories are embedded in
both endpoints; the standalone binary must not load these files from a checkout.

## Copied arguments and snapshots

A whole argument list uses one graph envelope. Aliases and cycles inside that
list are preserved, including `fn(item, item)`. Ordinary objects, null prototypes,
sparse arrays, custom ordinary prototype chains, property attributes and binary
bytes are supported. Accessors are described without invoking their getters;
function values use the callback protocol. Class/native instances are not copied:
use references returned by the worker. Binary arguments are copied as Node Buffers.
Copies are not shared memory and do not promise retained identity across separate
calls. Deep snapshots copy the graph while retaining function/Promise/reference
hooks as explicitly supplied by the endpoint.

## Remote objects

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

## Local receivers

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

## Limits and failure behavior

Copied graphs allow at most 256 objects, 10,000 fields/roots, depth 64 and 10,000
array length; binary data is limited to 700,000 bytes. Unique symbols have stable
owner IDs and a 4,096-symbol bound per side, with distinct identities for same-text
symbols. Global and well-known symbols retain their registry identities. Session
reset does not alias old unique symbols with fresh worker IDs.

Local owner references have a 4,096 bound, in addition to the worker's remote
reference and frame/request limits. Unsupported operations and invalid graph
records fail rather than flattening cycles, invoking getters during copy, dropping
property attributes, or changing identity silently.

## Validation

`node --test tests/legacy_addon_values.test.cjs tests/legacy_addon_reflection.test.cjs`
checks the pure wire and reflection contracts. Set `TT_LEGACY_REAL_ADDON` to an
installed libxmljs2 directory and `TT_LEGACY_NATIVE_FIXTURE` to the compiled NAN
fixture to include real native-object probes. Actual worker/guest transport and
isolated-runner checks remain separate integration gates; these helper tests alone
do not establish Windows, asynchronous transport or general native-addon parity.
