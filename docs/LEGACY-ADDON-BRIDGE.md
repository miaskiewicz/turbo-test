# Legacy native addon bridge

Experimental opt-in support for selected packages with NAN/V8 addons, implemented on
the historical `release/0.8.8` branch and retained in 0.8.10. The bridge runs the package and its wrapper code in a compatible Node
process; it is not an in-process C++ ABI shim. Most backend tests do not need it, and
cross-process calls add overhead. Current [object](LEGACY-ADDON-OBJECTS.md) and
[async/lifetime](LEGACY-ADDON-ASYNC.md) contracts define the bounded supported surface.
The development milestones below are historical acceptance steps, not outstanding work.

## Boundary and decisions

- Keep the existing in-process Node-API host. Do not export guessed V8 or Node C++ symbols
  or pass V8 handles between runtimes. A Node child process loads the legacy addon with its
  own compatible Node/V8 ABI; an addon still needs a binary built for that Node version.
- Keep the bridge explicitly opt-in. Selection must never turn a broken Node-API
  addon, a missing library, or arbitrary native load error into a silent different execution
  path. Only explicitly selected packages use the bridge; selected load errors never silently fall back.
- Preserve the existing addon error until an end-to-end path is proven. A child process is
  crash isolation, not a security sandbox: it runs addon code with the user's permissions.
- Run the actual package and its JavaScript wrappers, not an XML mock. Package-level selection keeps
  the package’s wrapper JavaScript with its addon in Node, instead of intercepting raw
  `.node` loads or passing V8 handles between runtimes.
- Define the supported value and invocation subset in tests and documentation. Unsupported
  cross-process values and operations must produce actionable errors, never fake results.

## Package selection and portable transport (#470)

Enable `TURBO_LEGACY_ADDON_BRIDGE=1` and set `TURBO_LEGACY_ADDON_PACKAGES` to a
comma-separated list, such as `libxmljs2,@example/native`. A package root includes its exported
subpaths; selecting one subpath does not select sibling packages. Relative paths, absolute
paths, scope-only names and asset query variants are not package selectors. Existing mocks
win. A selected package load error is surfaced without retrying inside the runner.

CommonJS `require` and static/dynamic ESM imports keep their respective package export
conditions. ESM loading supports top-level await and live named export updates, including
Node-side timer mutations. It does not manufacture a default export for named-only ESM.
A new ESM import from inside a synchronously blocked Node callback reports
`ERR_BRIDGE_REENTRANT_IMPORT` instead of deadlocking.

Unix uses separate inherited descriptors; Windows uses a fresh loopback TCP endpoint and
random startup token. Protocol frames never use addon stdout/stderr. Authentication, frames,
requests and startup have bounded sizes/deadlines; errors close and reap the worker. Worker
source is embedded in the binary, then written into a private temporary directory and removed
after child exit, avoiding Windows command-line limits. This is process crash isolation, not
a sandbox against addon code running with the same user's permissions.

The V8-independent production-transport harness is
`cargo test --manifest-path tests/legacy-addon-platform/Cargo.toml --locked -- --test-threads=1`.
The Windows workflow also builds the actual runner against the verified V8 SDK and exercises a
genuine NAN addon. Native Windows acceptance passed at `91a2098`: one-V8 release build, genuine NAN
oracle 7/7 and actual consumer 4/4. See the [revision-specific receipt](evidence/legacy-addon-expansion/README.md);
the later `f518ac1` follow-up also passed async Node/DOM 8/8 each, reuse 2/2
and portable Windows controls 13/13, alongside its own native build and NAN fixture.

With `isolate: false`, the worker and remote references survive between files like cached Node
modules. Per-file timer resets resume bridge polling rather than destroying those references.
Users must clean up long-lived listeners and remote state; ordinary fresh isolates own separate
workers whose teardown invalidates their references.

## Completed development milestones (historical)

These descriptions record the contract at each step. The current async/object guides
supersede early-stage limitations below.

- [x] **1. Worker protocol foundation.** Implement and test a small Node-side request loop
  independently of turbo-test integration. Define framing, request IDs, serialization,
  error responses, and separation of protocol traffic from addon output. Exercise malformed
  requests, thrown errors, multiple requests and clean shutdown. The worker must not imply
  that any addon can already be loaded through turbo-test.
  - Acceptance: deterministic offline tests pass; failure cases cannot corrupt subsequent
    messages; protocol and unsupported inputs are explicit; no public behavior changes.
  - Prototype: `src/legacy_addon_worker.cjs` uses newline-delimited JSON over separate file
    descriptors, bounded frames and references, and explicit reference release. Run
    `node --test tests/legacy_addon_worker.test.cjs`. That first stage was worker-only; the current runner embeds and integrates it.
- [x] **2. Transport and lifecycle.** Integrate an opt-in per-isolate worker with the native
  runner, packaging its source with the standalone binary. Bound messages and waits, detect
  EOF, child crash and startup failure, and reap children on normal completion, errors and
  isolate teardown. Keep protocol traffic separate from guest/addon output.
  - Acceptance: tests use a local Node executable and a deterministic fixture; verify startup,
    request/response, timeouts, missing Node, crash, malformed responses, cleanup, and two
    concurrent isolates. No leaked processes or cross-test state; default behavior unchanged.
  - The experimental transport is enabled with `TURBO_LEGACY_ADDON_BRIDGE=1`.
    It embeds the worker in the binary, uses the discovered Node executable, and exposes an
    internal JSON request hook. Each isolate owns its worker and a 10-second request
    deadline; child output goes to stderr. Run `cargo test --lib legacy_addon_transport::tests`
    and `cargo test --test legacy_addon_bridge` for transport and runner tests.
- [x] **3. Synchronous object bridge.** Support a deliberately small set of primitives,
  arrays, plain objects, binary data, remote object references, properties, method calls,
  constructors and errors, as demanded by the real consumer. Define identity, ownership,
  release and limits. Reject unsupported callbacks, cycles, promises or reentrancy explicitly
  until independently designed and tested; do not silently serialize away information.
  - Acceptance: Node-oracled fixture tests verify result values, `this`, identity, exception
    details, constructors, binary bytes, reference release, and unsupported cases. Check
    multiple workers and failure during a call. Test real-world object/prototype behavior
    before declaring the subset usable.
  - The flag exposes the internal `__ttLegacyAddonBridge` with `load(absolutePath)`,
    `snapshot(remoteValue)`, `release(remoteValue)` and `cancel(remotePromise)`. References retain identity while live;
    release is explicit and the worker has a 4096-reference limit. Worker termination invalidates
    all references. Constructors, property reads/writes/deletes, calls and remote `instanceof`
    are supported. Structured arguments are copied; binary arguments become Node Buffers.
  - The expanded implementation supports callbacks and Promises with bounded synchronous
    reentry. Node timers stay real under guest fake timers; per-isolate delivery resumes after
    reused-file timer reset. Cancellation rejects one Promise observer, not arbitrary native
    work. Worker failure retires old references before a fresh session can start. Constructor
    callbacks and reentrant first-time ESM imports remain unsupported. Expanded Node/DOM acceptance passes 9/9 each, with cross-file reuse 2/2;
    see the revision-specific receipt for native Windows evidence and follow-up scope.
    See [async/lifetime rules](LEGACY-ADDON-ASYNC.md) and the separate
    [object/reflection contract](LEGACY-ADDON-OBJECTS.md) for supported graphs and limits.
- [ ] **4. Real libxmljs2 vertical slice.** Select and load the actual installed addon/package
  without mocking it, including its wrapper and dependencies. Support the operations used by
  the #391 consumer: XML parsing, XPath access, valid and invalid XSD validation, and error
  handling. Verify the exact Node binary/addon ABI pairing and reproduce failures cleanly when
  they do not match. Expand the bridge only for demonstrated needs.
  - Acceptance: identical offline XML/XSD fixtures and assertions pass under Node and turbo-test;
    malformed XML, invalid schemas and validation failures are real failures, not fabricated
    results. Run the unchanged certifier suite from #391 when its checkout is available and
    report its exact revision and results. Other addons remain unsupported unless tested.
  - Progress: Unix opt-in selects exact CommonJS package names via `TURBO_LEGACY_ADDON_BRIDGE=1`
    and `TURBO_LEGACY_ADDON_PACKAGES=libxmljs2` (comma-separated). Mock selection takes priority;
    selected package failures do not fall back. The actual libxmljs2 0.37.0 parsed XML and
    performed valid/invalid XSD checks through `createRequire` in a local smoke test. An isolated
    copy of flux-apis revision `df32d3a7934a89befcb8372e4545d39de7b145b3`, using the local
    private dependency set, passed its unchanged certifier suite 19/19 under both Node/Jest and
    turbo-test; bridge-off turbo-test passed 6 and failed 13 at the addon boundary. This is not
    the frozen issue revision, and ABI mismatch and package-level release checks remain open.
- [ ] **5. Product hardening and release readiness.** Document configuration, supported
  versions and operations, behavior in backend/frontend and Vitest/Jest modes, lifecycle,
  performance, failure messages, and limitations. Decide whether opt-in is sufficient for
  the release. Add deterministic regression fixtures and packaging/CI coverage on supported
  platforms; run the Rust, JS, formatting, complexity, single-V8 and coverage gates.
  - Acceptance: clean packaged install finds the worker and a compatible Node, tests cover
    absent/incompatible Node and addon, worker crashes and repeated/parallel suites, and
    the documented consumer passes without local-only files. Measure overhead and record the
    result; avoid performance or general native-addon compatibility claims beyond evidence.

## Out of scope for the first delivery

General NAN/V8 C++ ABI compatibility, arbitrary addons, constructor callbacks, copying arbitrary
native/class instances, cancellation of arbitrary native side effects, browser-only APIs, and
security isolation remain outside the bridge contract. Callback/EventEmitter use must fit the
bounded async and reference rules above; supported examples do not establish universal addon
compatibility. Further expansion needs Node-oracled behavior and lifetime/reentrancy tests.
